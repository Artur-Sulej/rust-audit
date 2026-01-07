# AuditVault Service

A centralized audit logging microservice implemented in Rust. It provides persistent storage for immutable audit events, allowing upstream services to ingest logs via gRPC and administrators to query them via HTTP.

## Architecture

The service implements a **Hexagonal Architecture** (Ports & Adapters) to isolate the domain logic from external interfaces.

### Components

1.  **Ingestion Layer (gRPC)**: Accepts high-throughput streams of audit events from other microservices. Buffers events internally to handle backpressure.
2.  **Storage Layer (PostgreSQL)**: Stores events in a partitioned time-series schema.
    - **Partitioning**: logical tables are split by month (e.g., `audit_events_2024_01`) to support efficient retention policies (dropping old partitions) and shorter index scans.
    - **Data Structure**: Uses exact columns for indexing (`actor_id`, `resource_id`) and a JSONB `metadata` column for flexible payload storage.
3.  **Query Layer (HTTP/REST)**: Provides read-only access to audit logs with filtering and pagination.

### Stack

-   **Runtime**: [Tokio](https://tokio.rs/) (Multi-threaded async runtime)
-   **API**: [Axum](https://github.com/tokio-rs/axum) (HTTP) & [Tonic](https://github.com/hyperium/tonic) (gRPC)
-   **Database**: [Sqlx](https://github.com/launchbadge/sqlx) (Async, compile-time checked queries)
-   **Observability**: [Tracing](https://github.com/tokio-rs/tracing) (Structured logging)

## Data Model

### Audit Event
The core entity represents a single immutable action.

| Field | Type | Description |
|-------|------|-------------|
| `id` | UUID | Unique identifier for the event. |
| `correlation_id` | UUID | Trace ID for cross-service request tracking. |
| `actor_id` | String | ID of the user/service performing the action. |
| `resource_id` | String | ID of the entity being modified. |
| `action` | String | The operation performed (e.g., `USER_CREATED`). |
| `metadata` | JSONB | Snapshot of state changes (diffs). |
| `created_at` | Timestamp | UTC timestamp of the event. Used for partitioning. |

## Development

### Prerequisites

-   Rust 1.75+
-   Docker & Docker Compose

### Fast Start

1.  **Start Database**:
    ```bash
    docker-compose up -d
    ```

2.  **Run Migrations**:
    ```bash
    # Requires sqlx-cli: cargo install sqlx-cli
    sqlx migrate run
    ```

3.  **Run Service**:
    ```bash
    cargo run --bin audit-service
    ```

### Configuration

Configuration is handled via environment variables (12-factor app).

| Variable | Default | Description |
|----------|---------|-------------|
| `DATABASE_URL` | `postgres://...` | Connection string for PostgreSQL. |
| `RUST_LOG` | `audit_service=debug` | Log level for the application. |
| `AUDIT__APPLICATION__PORT` | `3000` | HTTP port for the API. |

## Project Structure

```
├── audit-service/          # Main crate
│   ├── src/
│   │   ├── adapters/       # DB (Sqlx) and API (Axum/Tonic) implementations
│   │   ├── domain/         # Pure Rust types and logic
│   │   └── config/         # Configuration loading
│   └── migrations/         # SQL schema changes
├── Cargo.toml              # Workspace definitions
└── docker-compose.yml      # Local dev infrastructure
```
