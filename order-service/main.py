import os
from datetime import datetime
from typing import Dict
import asyncpg
import redis.asyncio as redis
from fastapi import FastAPI
from fastapi.responses import JSONResponse
from dotenv import load_dotenv

load_dotenv()

app = FastAPI(title="Order Service", version="1.0.0")

# PostgreSQL connection pool
pg_pool = None

# Redis client
redis_client = None


@app.on_event("startup")
async def startup_event():
    global pg_pool, redis_client
    
    # Initialize PostgreSQL connection pool
    pg_pool = await asyncpg.create_pool(
        host=os.getenv("POSTGRES_HOST", "localhost"),
        port=int(os.getenv("POSTGRES_PORT", "5432")),
        user=os.getenv("POSTGRES_USER", "postgres"),
        password=os.getenv("POSTGRES_PASSWORD", "123456"),
        database=os.getenv("POSTGRES_DB", "postgres"),
    )
    
    # Initialize Redis client
    redis_client = redis.Redis(
        host=os.getenv("REDIS_HOST", "localhost"),
        port=int(os.getenv("REDIS_PORT", "6379")),
        decode_responses=True,
    )


@app.on_event("shutdown")
async def shutdown_event():
    global pg_pool, redis_client
    
    if pg_pool:
        await pg_pool.close()
    if redis_client:
        await redis_client.close()


@app.get("/")
async def root() -> Dict[str, str]:
    return {"service": "order-service", "status": "running"}


@app.get("/health")
async def health() -> Dict[str, str]:
    health_status = {
        "status": "healthy",
        "postgres": "disconnected",
        "redis": "disconnected",
        "timestamp": datetime.utcnow().isoformat() + "Z",
    }
    
    # Check PostgreSQL connection
    try:
        async with pg_pool.acquire() as connection:
            await connection.fetchval("SELECT 1")
            health_status["postgres"] = "connected"
    except Exception:
        health_status["status"] = "unhealthy"
        health_status["postgres"] = "disconnected"
    
    # Check Redis connection
    try:
        await redis_client.ping()
        health_status["redis"] = "connected"
    except Exception:
        health_status["status"] = "unhealthy"
        health_status["redis"] = "disconnected"
    
    # If either service is disconnected, mark as unhealthy
    if health_status["postgres"] == "disconnected" or health_status["redis"] == "disconnected":
        health_status["status"] = "unhealthy"
    
    status_code = 200 if health_status["status"] == "healthy" else 503
    return JSONResponse(content=health_status, status_code=status_code)

