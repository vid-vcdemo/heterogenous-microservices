# Notification Service

A microservice built with Rust and Actix-web that provides notification functionality.

## Prerequisites

- Rust 1.70 or higher
- Cargo (Rust package manager)
- PostgreSQL (running and accessible)
- Redis (running and accessible)

## Installation

1. Ensure Rust and Cargo are installed. If not, install from [rustup.rs](https://rustup.rs/)

2. Copy the environment variables template:
```bash
cp .env.example .env
```

3. Update `.env` with your PostgreSQL and Redis connection details if needed.

## Building and Running

### Development Mode

```bash
cargo run
```

### Release Mode (optimized)

```bash
cargo build --release
./target/release/notification-service
```

The service will start on port 3004 by default.

## Endpoints

### GET /health
Health check endpoint that verifies connectivity to PostgreSQL and Redis.

**Response:**
```json
{
  "status": "healthy",
  "postgres": "connected",
  "redis": "connected",
  "timestamp": "2024-01-01T12:00:00.000Z"
}
```

### GET /
Service information endpoint.

**Response:**
```json
{
  "service": "notification-service",
  "status": "running"
}
```

