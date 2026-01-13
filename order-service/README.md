# Order Service

A microservice built with Python and FastAPI that provides order management functionality.

## Prerequisites

- Python 3.8 or higher
- PostgreSQL (running and accessible)
- Redis (running and accessible)

## Installation

1. Create a virtual environment (recommended):
```bash
python -m venv venv
source venv/bin/activate  # On Windows: venv\Scripts\activate
```

2. Install dependencies:
```bash
pip install -r requirements.txt
```

3. Copy the environment variables template:
```bash
cp .env.example .env
```

4. Update `.env` with your PostgreSQL and Redis connection details if needed.

## Running the Service

```bash
uvicorn main:app --host 0.0.0.0 --port 3002
```

The service will start on port 3002 by default.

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
  "service": "order-service",
  "status": "running"
}
```

### GET /docs
FastAPI automatically generates interactive API documentation at this endpoint.

