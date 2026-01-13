# Heterogeneous Microservices Demo

A demonstration of a heterogeneous microservices architecture using four different technology stacks: Node.js Express, Python FastAPI, Go Gin, and Rust Actix-web. Each microservice includes a health check endpoint that verifies connectivity to both PostgreSQL and Redis.

## Architecture

This project consists of four independent microservices:

- **user-service** - Node.js Express microservice (Port 3001)
- **order-service** - Python FastAPI microservice (Port 3002)
- **payment-service** - Go Gin microservice (Port 3003)
- **notification-service** - Rust Actix-web microservice (Port 3004)

Each service is self-contained in its own directory and can be run independently.

## Prerequisites

Before running the services, ensure you have:

- **PostgreSQL** - Database server running and accessible
- **Redis** - Cache server running and accessible
- **Node.js** (v14+) - For user-service
- **Python** (3.8+) - For order-service
- **Go** (1.21+) - For payment-service
- **Rust** (1.70+) - For notification-service

## Quick Start

### 1. Start PostgreSQL and Redis

Make sure PostgreSQL and Redis are running on your system:

```bash
# PostgreSQL (example)
sudo systemctl start postgresql

# Redis (example)
sudo systemctl start redis
```

### 2. Set Up User Service (Node.js Express)

```bash
cd user-service
npm install
cp .env.example .env
# Edit .env if needed
npm start
```

Service will be available at: http://localhost:3001

### 3. Set Up Order Service (Python FastAPI)

```bash
cd order-service
python -m venv venv
source venv/bin/activate  # On Windows: venv\Scripts\activate
pip install -r requirements.txt
cp .env.example .env
# Edit .env if needed
uvicorn main:app --host 0.0.0.0 --port 3002
```

Service will be available at: http://localhost:3002

### 4. Set Up Payment Service (Go Gin)

```bash
cd payment-service
go mod download
cp .env.example .env
# Edit .env if needed
go run main.go
```

Service will be available at: http://localhost:3003

### 5. Set Up Notification Service (Rust Actix-web)

```bash
cd notification-service
cargo build
cp .env.example .env
# Edit .env if needed
cargo run
```

Service will be available at: http://localhost:3004

## Health Check Endpoints

Each service provides a `/health` endpoint that checks connectivity to PostgreSQL and Redis:

- **User Service**: http://localhost:3001/health
- **Order Service**: http://localhost:3002/health
- **Payment Service**: http://localhost:3003/health
- **Notification Service**: http://localhost:3004/health

### Health Check Response Format

```json
{
  "status": "healthy",
  "postgres": "connected",
  "redis": "connected",
  "timestamp": "2024-01-01T12:00:00.000Z"
}
```

The endpoint returns:
- `200 OK` when both services are connected
- `503 Service Unavailable` when either PostgreSQL or Redis is disconnected

## Environment Variables

All services use consistent environment variable names:

- `POSTGRES_HOST` (default: localhost)
- `POSTGRES_PORT` (default: 5432)
- `POSTGRES_USER` (default: postgres)
- `POSTGRES_PASSWORD` (default: postgres)
- `POSTGRES_DB` (default: postgres)
- `REDIS_HOST` (default: localhost)
- `REDIS_PORT` (default: 6379)

Each service directory contains a `.env.example` file that you can copy to `.env` and customize.

## Project Structure

```
viduli-ycdemo/
├── user-service/          # Node.js Express service
│   ├── package.json
│   ├── server.js
│   ├── .env.example
│   └── README.md
├── order-service/         # Python FastAPI service
│   ├── requirements.txt
│   ├── main.py
│   ├── .env.example
│   └── README.md
├── payment-service/       # Go Gin service
│   ├── go.mod
│   ├── main.go
│   ├── .env.example
│   └── README.md
├── notification-service/ # Rust Actix-web service
│   ├── Cargo.toml
│   ├── src/
│   │   └── main.rs
│   ├── .env.example
│   └── README.md
└── README.md             # This file
```

## Testing the Services

You can test each service's health endpoint using curl:

```bash
# User Service
curl http://localhost:3001/health

# Order Service
curl http://localhost:3002/health

# Payment Service
curl http://localhost:3003/health

# Notification Service
curl http://localhost:3004/health
```

## Notes

- Each service is independent and can be run separately
- Services do not communicate with each other in this demo
- The focus is on demonstrating heterogeneous technology stacks
- All services share the same PostgreSQL and Redis instances for simplicity


