# User Service

A microservice built with Node.js and Express.js that provides user management functionality.

## Prerequisites

- Node.js (v14 or higher)
- PostgreSQL (running and accessible)
- Redis (running and accessible)

## Installation

1. Install dependencies:
```bash
npm install
```

2. Copy the environment variables template:
```bash
cp .env.example .env
```

3. Update `.env` with your PostgreSQL and Redis connection details if needed.

## Running the Service

```bash
npm start
```

The service will start on port 3001 by default.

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
  "service": "user-service",
  "status": "running"
}
```

