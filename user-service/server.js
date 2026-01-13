require('dotenv').config();

const express = require('express');
const { Pool } = require('pg');
const { createClient } = require('redis');

const app = express();
const PORT = process.env.PORT || 3001;

// PostgreSQL connection pool
const pgPool = new Pool({
  host: process.env.POSTGRES_HOST || 'localhost',
  port: process.env.POSTGRES_PORT || 5432,
  user: process.env.POSTGRES_USER || 'postgres',
  password: process.env.POSTGRES_PASSWORD || '123456',
  database: process.env.POSTGRES_DB || 'postgres',
});

// Redis client
const redisClient = createClient({
  socket: {
    host: process.env.REDIS_HOST || 'localhost',
    port: process.env.REDIS_PORT || 6379,
  },
});

// Connect to Redis
redisClient.on('error', (err) => console.error('Redis Client Error', err));
redisClient.connect().catch(console.error);

// Health check endpoint
app.get('/health', async (req, res) => {
  const health = {
    status: 'healthy',
    postgres: 'disconnected',
    redis: 'disconnected',
    timestamp: new Date().toISOString(),
  };

  // Check PostgreSQL connection
  try {
    const result = await pgPool.query('SELECT 1');
    if (result.rows.length > 0) {
      health.postgres = 'connected';
    }
  } catch (error) {
    health.status = 'unhealthy';
    health.postgres = 'disconnected';
  }

  // Check Redis connection
  try {
    await redisClient.ping();
    health.redis = 'connected';
  } catch (error) {
    health.status = 'unhealthy';
    health.redis = 'disconnected';
  }

  // If either service is disconnected, mark as unhealthy
  if (health.postgres === 'disconnected' || health.redis === 'disconnected') {
    health.status = 'unhealthy';
  }

  const statusCode = health.status === 'healthy' ? 200 : 503;
  res.status(statusCode).json(health);
});

// Root endpoint
app.get('/', (req, res) => {
  res.json({ service: 'user-service', status: 'running' });
});

app.listen(PORT, () => {
  console.log(`User service listening on port ${PORT}`);
});

