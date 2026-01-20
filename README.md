# 🏠 Property Backend

Backend service for managing real estate listings and tracking their price history over time.

## ✨ Features
- Property creation and management
- Price history via immutable snapshots
- REST API built with Axum
- PostgreSQL + SeaORM
- Modular architecture (entities, input models, repositories)

---

## 🧱 High-level Architecture

```mermaid
flowchart LR
    API[HTTP API / Axum]
    IN[Input Models]
    REPO[Repositories]
    ENT[Entities - SeaORM]
    DB[(PostgreSQL)]

    API --> IN
    IN --> REPO
    REPO --> ENT
    ENT --> DB

```

## Running Locally

Set .env file:

- DB_URL=postgres://user:password@localhost:5432/property_tracker
- SKIP_MIGRATIONS=false
- APP_HOST=0.0.0.0
- APP_PORT=8080


## Run migrations:

cargo run -p migration -- up


## Start backend server:

cargo run


Server will listen on APP_HOST:APP_PORT.

## 📡 API Endpoints

### Property

| Method | Endpoint | Description |
|------|---------|-------------|
| POST | `/api/property` | Create a new property listing with initial price snapshot |
| GET | `/api/property/{id}` | Get property details by ID |


### System

| Method | Endpoint | Description |
|------|---------|-------------|
| GET | `/` | Root endpoint |
| GET | `/_health` | Health check |

## API documentation available at `/swagger-ui`