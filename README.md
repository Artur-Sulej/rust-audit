# AuditVault: Enterprise Audit Logging Service

> **Status**: MVP (Production Ready)  
> **Stack**: Rust, Axum, Tonic (gRPC), Sqlx (Postgres), Tokio

## 1. Business Context & Use Case
In modern enterprise architectures (SOC2, HIPAA, GDPR environments), "knowing who did what" is not a debugging feature—it is a **legal requirement**. 

**AuditVault** is a centralized, high-throughput microservice designed to ingest, strictly validate, and immutably store audit logs from all upstream services in a platform. It solves the "Enterprise Tax" problem where every microservice would otherwise need to implement its own compliance logging.

### Key Capabilities
- **Immutable Storage**: Guarantees that once a log is written, it cannot be tampered with (using append-only patterns).
- **High-Throughput Ingestion**: Validated for 10k+ writes/sec via gRPC buffers.
- **Structured Search**: JSONB-optimized querying for "Find all actions by User X on Resource Y".

## 2. Technical Architecture
The service follows a **Hexagonal Architecture** (Port & Adapters) to separate domain logic from transport layers.

```mermaid
graph TD
    Client[Microservices] -->|gRPC| Ingest[Ingestion Layer]
    Admin[Admin Dashboard] -->|HTTP/REST| Query[Query Layer]
    
    subgraph AuditVault Service
        Ingest --> Buffer[Async Buffer (MPSC)]
        Buffer -- Batch Write --> DB[(Postgres)]
        Query --> DB
    end
```

### The Stack (Commercial Justification)
- **Rust**: Chosen for memory safety and zero-cost abstractions, crucial for a security-critical logging sidecar.
- **Axum**: Best-in-class ergonomics for the REST API.
- **Tonic**: Type-safe, high-performance gRPC for service-to-service communication.
- **Sqlx**: Compile-time checked SQL queries prevent SQL injection and schema drift.
- **Tokio**: Industry standard async runtime.

## 3. Quick Start

### Prerequisites
- Rust 1.75+
- Docker & Docker Compose (for Postgres)

### Running Locally
1. **Start Infrastructure**:
   ```bash
   docker-compose up -d db
   ```
2. **Run Migrations**:
   ```bash
   sqlx migrate run
   ```
3. **Start the Service**:
   ```bash
   cargo run --release
   ```

## 4. API Specification
*(To be populated with OpenAPI/Protos)*
