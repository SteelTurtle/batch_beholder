# Batch Beholder

A **read-only** Rust application for querying and monitoring Spring Batch database instances. This tool provides
comprehensive access to Spring Batch execution data through two interfaces: a command-line tool for scripting and
automation, and an interactive terminal application for exploratory analysis.

## Features

- 🔍 **Read-Only Access** - Safe database querying with no risk of data modification
- 🚀 **High Performance** - Built with SQLx and async Rust for fast database operations
- 📊 **Comprehensive Querying** - Access all Spring Batch entities (jobs, steps, parameters, contexts)
- 📈 **Analytics & Monitoring** - Track job performance, failures, and execution statistics
- 🎯 **Flexible Search** - Pattern matching and filtering capabilities
- 💻 **Dual Interface** - Choose between CLI commands for automation or interactive TUI for exploration
- ⚡ **Connection Pooling** - Efficient database connection management

## Application Modes

### CLI Mode (Command-Line Interface)

Suitable for scripting, automation, CI/CD pipelines, and programmatic access. Provides structured JSON output that can
be easily parsed by other tools.

### TUI Mode (Terminal User Interface)

Interactive terminal application with a rich user interface for exploratory data analysis, real-time monitoring, and
ad-hoc queries. Features navigation menus, data tables, and visual feedback.

## Prerequisites

- Rust 1.88.0 or later
- PostgresSQL database with Spring Batch schema. If your SpringBatch implementation is based on a different Database
  Server, you will need to modify the code to match your database drivers, schema, and SQL queries.
- Database credentials with read access to the `spring_batch` schema

## Installation

1. Clone the repository:


1. Clone the repository:

```bash
    git clone <repository-url>
    cd spring-batch-reader
```

2. Build the project

```bash
   cargo build --release
```

3. Set up your environment variables in the root of the repository, for example:

```bash
    cp .env.example .env
    # Edit .env with your database credentials
```

## Configuration

Create a file in the project root with your database connection details: `.env`
(Notice that the below example assumes you are using PostgresSQL running on localhost:5432, and that your Spring Batch
schema is named `spring_batch`. See the local deployment setup in the `deploy` folder for more details).

```properties
    DATABASE_URL=postgresql://user:password@localhost:5432/spring_batch
```

### CLI Mode

Use CLI mode for scripting, automation, and when you need structured output for further processing.

### Health Check

Verify database connectivity:

```bash
    cargo run -- db-connection-health
```

### Job Instance Operations (Examples)

```bash
    cargo run -- job-instance list
    
    # Get a specific job instance by ID
    cargo run -- job-instance get 1

    # Find job instances by exact job name
    cargo run -- job-instance by-name "my-batch-job"
    
    # Search job instances by name pattern
    cargo run -- job-instance search "batch"
    
    # Get job instance summaries with execution counts
    cargo run -- job-instance summary --limit 5
```

### Job Execution Operations

```bash
    # Get a specific job execution by ID
    cargo run -- job-execution get 1
    
    # Get all executions for a job instance
    cargo run -- job-execution by-instance 1
    
    # Filter executions by status
    cargo run -- job-execution by-status "FAILED"
    cargo run -- job-execution by-status "COMPLETED"
    
    # Get latest job executions
    cargo run -- job-execution latest --limit 5
    
    # Get recent failed executions
    cargo run -- job-execution failed --limit 10
    
    # View job execution parameters
    cargo run -- job-execution params 1
    
    # Get detailed execution summary with duration
    cargo run -- job-execution summary 1
```

### Step Execution Operations

```bash
    # Get step execution by ID
    cargo run -- step-execution get 1
    
    # Get all step executions for a job execution
    cargo run -- step-execution by-job 1
    
    # Get recent failed step executions
    cargo run -- step-execution failed --limit 5
```

### Context Operations

```bash
    # Get job execution context
    cargo run -- context job 1
    
    # Get step execution context
    cargo run -- context step 1
```

## Monitoring and Analytics

```bash
    # Get currently running jobs
    cargo run -- monitor running
    
    # Get comprehensive statistics for a job
    cargo run -- monitor stats "my-batch-job"
    
    # List all unique job names in the database
    cargo run -- monitor job-names
```

## Output Format

All query results are returned as pretty-printed JSON:

```json
{
  "job_execution_id": 1,
  "job_instance_id": 1,
  "job_name": "my-batch-job",
  "status": "COMPLETED",
  "create_time": "2024-01-15T10:30:00Z",
  "start_time": "2024-01-15T10:30:05Z",
  "end_time": "2024-01-15T10:35:00Z",
  "duration_seconds": 295,
  "exit_code": "COMPLETED"
}
```

## Common Use Cases

### 1. Monitoring Job Health

```bash
    # Check for currently running jobs
    cargo run -- monitor running
    
    # Look for recent failures
    cargo run -- job-execution failed --limit 20
```

### 2. Performance Analysis

```bash
    # Get statistics for a specific job
    cargo run -- monitor stats "data-processing-job"

    # Check execution history for a job instance
    cargo run -- job-execution by-instance 5
```

## Debugging Failed Jobs

```bash
    # Find failed executions
    cargo run -- job-execution by-status "FAILED"
    
    # Get detailed information about a failed execution
    cargo run -- job-execution summary 123
    
    # Check step-level failures
    cargo run -- step-execution by-job 123
```

### 4. Historical Analysis

```bash
    # Get recent execution history
    cargo run -- job-execution latest --limit 50

    # Search for jobs by pattern
    cargo run -- job-instance search "import"
```

### TUI Mode (Terminal User Interface)

Launch the interactive terminal application for exploratory analysis and real-time monitoring:

```bash
    cargo run -- tui
```

#### TUI Features

- **Interactive Navigation** - Use arrow keys and keyboard shortcuts to navigate
- **Real-time Data** - Live updates of job statuses and execution data
- **Tabbed Interface** - Switch between different data views (jobs, executions, steps)
- **Search and Filter** - Interactive filtering and search capabilities
- **Contextual Actions** - Drill down into specific executions, view details, and more
- **Visual Indicators** - Color-coded status indicators for quick assessment

#### TUI Controls

- `↑/↓` - Navigate lists and tables
- `Tab` - Switch between different sections
- `Enter` - Select item or execute action
- `q` - Quit application
- `/` - Search/filter (context-dependent)
- `r` - Refresh data

### TUI Mode Output

The terminal interface presents data in formatted tables, charts, and interactive displays optimized for human
consumption.

## Database Schema Compatibility

This tool is designed to work with the standard Spring Batch database schema, specifically:

- `spring_batch.batch_job_instance`
- `spring_batch.batch_job_execution`
- `spring_batch.batch_job_execution_params`
- `spring_batch.batch_step_execution`
- `spring_batch.batch_job_execution_context`
- `spring_batch.batch_step_execution_context`

## Error Handling

The tool provides clear error messages for common issues:

- **Connection failures**: Database connectivity problems
- **Permission errors**: Insufficient database access rights
- **Invalid IDs**: Non-existent job or step execution IDs
- **Query errors**: SQL execution issues

## Performance Considerations

- **Connection Pooling**: Uses SQLx connection pooling for efficient database access
- **Indexed Queries**: All queries are optimized to use database indexes
- **Result Limiting**: Most list operations include sensible default limits
- **Read-Only**: No transaction overhead or lock contention
