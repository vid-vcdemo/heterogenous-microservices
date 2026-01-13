# Payment Service

A microservice built with Go and Gin that provides payment processing functionality.

## Prerequisites

- Go 1.21 or higher
- PostgreSQL (running and accessible)
- Redis (running and accessible)

## Installation

1. Install dependencies:
```bash
go mod download
```

2. Copy the environment variables template:
```bash
cp .env.example .env
```

3. Update `.env` with your PostgreSQL and Redis connection details if needed.

## Running the Service

```bash
go run main.go
```

The service will start on port 3003 by default.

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
  "service": "payment-service",
  "status": "running"
}
```


