use actix_web::{web, App, HttpServer, HttpResponse, Result};
use deadpool_postgres::{Config, Pool, Runtime};
use serde::{Deserialize, Serialize};
use std::env;
use chrono::Utc;

#[derive(Serialize, Deserialize)]
struct HealthResponse {
    status: String,
    postgres: String,
    redis: String,
    timestamp: String,
}

struct AppState {
    pg_pool: Pool,
    redis_client: redis::Client,
}

async fn root() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "service": "notification-service",
        "status": "running"
    })))
}

async fn health(data: web::Data<AppState>) -> Result<HttpResponse> {
    let mut health = HealthResponse {
        status: "healthy".to_string(),
        postgres: "disconnected".to_string(),
        redis: "disconnected".to_string(),
        timestamp: Utc::now().to_rfc3339(),
    };

    // Check PostgreSQL connection
    match data.pg_pool.get().await {
        Ok(client) => {
            match client.query_one("SELECT 1", &[]).await {
                Ok(_) => {
                    health.postgres = "connected".to_string();
                }
                Err(_) => {
                    health.status = "unhealthy".to_string();
                    health.postgres = "disconnected".to_string();
                }
            }
        }
        Err(_) => {
            health.status = "unhealthy".to_string();
            health.postgres = "disconnected".to_string();
        }
    }

    // Check Redis connection
    match data.redis_client.get_async_connection().await {
        Ok(mut conn) => {
            match redis::cmd("PING").query_async::<_, String>(&mut conn).await {
                Ok(_) => {
                    health.redis = "connected".to_string();
                }
                Err(_) => {
                    health.status = "unhealthy".to_string();
                    health.redis = "disconnected".to_string();
                }
            }
        }
        Err(_) => {
            health.status = "unhealthy".to_string();
            health.redis = "disconnected".to_string();
        }
    }

    // If either service is disconnected, mark as unhealthy
    if health.postgres == "disconnected" || health.redis == "disconnected" {
        health.status = "unhealthy".to_string();
    }

    let status_code = if health.status == "healthy" {
        actix_web::http::StatusCode::OK
    } else {
        actix_web::http::StatusCode::SERVICE_UNAVAILABLE
    };

    Ok(HttpResponse::build(status_code).json(health))
}

fn get_env(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();

    // PostgreSQL configuration
    let pg_config = Config {
        host: Some(get_env("POSTGRES_HOST", "localhost")),
        port: Some(get_env("POSTGRES_PORT", "5432").parse().unwrap_or(5432)),
        user: Some(get_env("POSTGRES_USER", "postgres")),
        password: Some(get_env("POSTGRES_PASSWORD", "123456")),
        dbname: Some(get_env("POSTGRES_DB", "postgres")),
        ..Default::default()
    };

    let pg_pool = pg_config
        .create_pool(Some(Runtime::Tokio1), tokio_postgres::NoTls)
        .expect("Failed to create PostgreSQL pool");

    // Redis configuration
    let redis_host = get_env("REDIS_HOST", "localhost");
    let redis_port = get_env("REDIS_PORT", "6379");
    let redis_url = format!("redis://{}:{}", redis_host, redis_port);
    
    let redis_client = redis::Client::open(redis_url.as_str())
        .expect("Failed to create Redis client");

    let app_state = web::Data::new(AppState {
        pg_pool,
        redis_client,
    });

    let port = get_env("PORT", "3004").parse().unwrap_or(3004);

    println!("Notification service listening on port {}", port);

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .route("/", web::get().to(root))
            .route("/health", web::get().to(health))
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}
