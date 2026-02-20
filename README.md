# HORUS Backend — Bitcoin Intelligence Core

A high-performance Rust ecosystem for real-time Bitcoin network analysis. This backend provides indexing services and a unified API for the HORUS ONCHAIN ecosystem.

## Project Structure

The project is structured as a Rust Workspace:

- **`horus-core`**: Shared library containing database models, schema definitions, and connection utilities.
- **`horus-api`**: An Axum-based web server providing REST endpoints and WebSocket streams for real-time data flow.
- **`horus-indexer`**: A dedicated worker that synchronizes with a Bitcoin node via RPC, parses blocks, and records whale movements (> 50 BTC) into the database.

## Prerequisites

- **Rust**: [Install Rust](https://www.rust-lang.org/tools/install)
- **PostgreSQL**: Used for persistent storage of blocks and transactions.
- **Redis**: Used for high-speed Pub/Sub messaging to enable real-time UI updates.
- **Bitcoin Node**: An accessible `bitcoind` instance with RPC enabled.

## Getting Started

### 1. Configuration

Copy the example environment file and fill in your credentials:

```bash
cp .env.example .env
```

Key variables:
- `DATABASE_URL`: Your PostgreSQL connection string.
- `REDIS_URL`: Your Redis connection string.
- `BITCOIN_RPC_URL`: The URL of your Bitcoin node RPC.
- `BITCOIN_RPC_USER` / `BITCOIN_RPC_PASS`: Credentials for the node.

### 2. Database Setup

Run the migrations found in the `migrations/` folder against your PostgreSQL database to create the necessary tables.

### 3. Running the Backend

You can run each component independently using Cargo:

**Start the Indexer (Blockchain Syncing):**
```bash
cargo run -p horus-indexer
```

**Start the API Server (REST & WebSockets):**
```bash
cargo run -p horus-api
```

## API Endpoints

- `GET /health`: Basic health check for API and DB connectivity.
- `GET /v1/stats`: Returns current network health and indexed height.
- `GET /v1/whales`: Returns the 50 most recent high-value transactions.
- `WS /ws/pulse`: WebSocket endpoint for the real-time "Network Pulse" stream.

## License

Proprietary — HORUS ONCHAIN Analytical Engine.
