package main

import (
	"database/sql"
	"fmt"
	"log"
	"net/http"
	"os"
	"time"

	"github.com/gin-gonic/gin"
	_ "github.com/lib/pq"
	"github.com/redis/go-redis/v9"
	"github.com/joho/godotenv"
)

var db *sql.DB
var rdb *redis.Client

type HealthResponse struct {
	Status    string `json:"status"`
	Postgres  string `json:"postgres"`
	Redis     string `json:"redis"`
	Timestamp string `json:"timestamp"`
}

func init() {
	// Load environment variables from .env file
	godotenv.Load()
}

func setupDatabase() {
	var err error
	host := getEnv("POSTGRES_HOST", "localhost")
	port := getEnv("POSTGRES_PORT", "5432")
	user := getEnv("POSTGRES_USER", "postgres")
	password := getEnv("POSTGRES_PASSWORD", "123456")
	dbname := getEnv("POSTGRES_DB", "postgres")

	psqlInfo := fmt.Sprintf("host=%s port=%s user=%s password=%s dbname=%s sslmode=disable",
		host, port, user, password, dbname)

	db, err = sql.Open("postgres", psqlInfo)
	if err != nil {
		log.Printf("Failed to open database connection: %v", err)
		return
	}

	// Test the connection
	if err = db.Ping(); err != nil {
		log.Printf("Failed to ping database: %v", err)
	}
}

func setupRedis() {
	host := getEnv("REDIS_HOST", "localhost")
	port := getEnv("REDIS_PORT", "6379")

	rdb = redis.NewClient(&redis.Options{
		Addr: fmt.Sprintf("%s:%s", host, port),
	})
}

func getEnv(key, defaultValue string) string {
	if value := os.Getenv(key); value != "" {
		return value
	}
	return defaultValue
}

func healthCheck(c *gin.Context) {
	health := HealthResponse{
		Status:    "healthy",
		Postgres:  "disconnected",
		Redis:     "disconnected",
		Timestamp: time.Now().UTC().Format(time.RFC3339),
	}

	// Check PostgreSQL connection
	if db != nil {
		if err := db.Ping(); err == nil {
			health.Postgres = "connected"
		} else {
			health.Status = "unhealthy"
			health.Postgres = "disconnected"
		}
	} else {
		health.Status = "unhealthy"
		health.Postgres = "disconnected"
	}

	// Check Redis connection
	if rdb != nil {
		ctx := c.Request.Context()
		if err := rdb.Ping(ctx).Err(); err == nil {
			health.Redis = "connected"
		} else {
			health.Status = "unhealthy"
			health.Redis = "disconnected"
		}
	} else {
		health.Status = "unhealthy"
		health.Redis = "disconnected"
	}

	// If either service is disconnected, mark as unhealthy
	if health.Postgres == "disconnected" || health.Redis == "disconnected" {
		health.Status = "unhealthy"
	}

	statusCode := http.StatusOK
	if health.Status == "unhealthy" {
		statusCode = http.StatusServiceUnavailable
	}

	c.JSON(statusCode, health)
}

func root(c *gin.Context) {
	c.JSON(http.StatusOK, gin.H{
		"service": "payment-service",
		"status":  "running",
	})
}

func main() {
	setupDatabase()
	setupRedis()

	router := gin.Default()

	router.GET("/", root)
	router.GET("/health", healthCheck)

	port := getEnv("PORT", "3003")
	log.Printf("Payment service listening on port %s", port)
	if err := router.Run(":" + port); err != nil {
		log.Fatal("Failed to start server:", err)
	}
}

