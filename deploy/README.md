# Development Database Setup

This directory contains the necessary files to set up a local PostgreSQL database for `batch_beholder` development and
testing.

## Quick Start

### 1. Start PostgreSQL Server

Use the provided `docker-compose.yaml` file to spin up a PostgreSQL server:

```bash
    docker-compose up -d
```

This will start a PostgreSQL instance accessible on `localhost:5432`.

### 2. Initialize the Spring Batch Schema

Run the provided SQL script to create the `spring_batch` database schema and tables:

```bash
# Using psql client
psql -h localhost -U postgres -d postgres -f spring-batch-db-schema-postgres.sql
```

Alternatively, you can use any PostgreSQL client to execute the script. `spring-batch-db-schema-postgres.sql`

## Why This Setup is Required

### For Development

- **SQLx Compile-Time Verification**: The `batch_beholder` project uses SQLx with compile-time query validation
- **A live database connection is required during compilation** - SQLx validates all SQL queries and table schemas at
  build time
- The PostgreSQL database must be running and accessible when building the project

### For Testing

- Provides a consistent database environment for testing the application's functionality
- Contains the complete Spring Batch schema required by the application

## Database Configuration

The setup creates:

- A schema with all required Spring Batch tables `spring_batch`
- A `user` role with password `password` and full privileges on the schema
- Necessary sequences for ID generation

## Stopping the Database

To stop the PostgreSQL container:

```bash
    docker-compose down
```

To stop and remove all data:

```bash
    docker-compose down -v
```