use crate::model::BatchJobInstance;
use crate::model::*;
use anyhow::Result;
use sqlx::PgPool;

/// Struct responsible for holding a pooled connection to the PostgresSQL database
/// hoisting the Spring Batch DB.
///
/// # Fields
/// - `pool`: A `PgPool` instance that represents the connection pool to the PostgresSQL database.
///
/// # Example
/// ```rust
/// use beholder_lib::SpringBatchReader;
/// use sqlx::PgPool;
///
/// #[tokio::main]
/// async fn main() -> Result<(), sqlx::Error> {
///     let batch_reader = SpringBatchReader::new("postgres://user:password@localhost/db_name");
///
///     // Use `batch_reader` for batch processing activities.
///     Ok(())
/// }
/// ```
pub struct SpringBatchReader {
    pool: PgPool,
}

impl SpringBatchReader {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = PgPool::connect(database_url).await?;
        Ok(SpringBatchReader { pool })
    }

    pub async fn health_check(&self) -> Result<()> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }

    // Job Instance Read Operations
    pub async fn get_job_instance(&self, job_instance_id: i64) -> Result<Option<BatchJobInstance>> {
        let job_instance = sqlx::query_as!(
            BatchJobInstance,
            "SELECT job_instance_id, version, job_name, job_key FROM spring_batch.batch_job_instance WHERE job_instance_id = $1",
            job_instance_id
        )
            .fetch_optional(&self.pool)
            .await?;

        Ok(job_instance)
    }

    pub async fn get_all_job_instances(&self) -> Result<Vec<BatchJobInstance>> {
        let job_instances = sqlx::query_as!(
            BatchJobInstance,
            "SELECT job_instance_id, version, job_name, job_key FROM spring_batch.batch_job_instance ORDER BY job_instance_id DESC"
        )
            .fetch_all(&self.pool)
            .await?;

        Ok(job_instances)
    }

    pub async fn get_job_instances_by_name(&self, job_name: &str) -> Result<Vec<BatchJobInstance>> {
        let job_instances = sqlx::query_as!(
            BatchJobInstance,
            "SELECT job_instance_id, version, job_name, job_key FROM spring_batch.batch_job_instance WHERE job_name = $1 ORDER BY job_instance_id DESC",
            job_name
        )
            .fetch_all(&self.pool)
            .await?;

        Ok(job_instances)
    }

    pub async fn search_job_instances_by_name_pattern(
        &self,
        pattern: &str,
    ) -> Result<Vec<BatchJobInstance>> {
        let search_pattern = format!("%{pattern}%");
        let job_instances = sqlx::query_as!(
            BatchJobInstance,
            "SELECT job_instance_id, version, job_name, job_key FROM spring_batch.batch_job_instance WHERE job_name ILIKE $1 ORDER BY job_name, job_instance_id DESC",
            search_pattern
        )
            .fetch_all(&self.pool)
            .await?;

        Ok(job_instances)
    }

    // Job Execution Read Operations
    pub async fn get_job_execution(
        &self,
        job_execution_id: i64,
    ) -> Result<Option<BatchJobExecution>> {
        let job_execution = sqlx::query_as!(
            BatchJobExecution,
            "SELECT job_execution_id, version, job_instance_id, create_time, start_time, end_time, status, exit_code, exit_message, last_updated FROM spring_batch.batch_job_execution WHERE job_execution_id = $1",
            job_execution_id
        )
            .fetch_optional(&self.pool)
            .await?;

        Ok(job_execution)
    }

    pub async fn get_job_executions_by_instance(
        &self,
        job_instance_id: i64,
    ) -> Result<Vec<BatchJobExecution>> {
        let job_executions = sqlx::query_as!(
            BatchJobExecution,
            "SELECT job_execution_id, version, job_instance_id, create_time, start_time, end_time, status, exit_code, exit_message, last_updated FROM spring_batch.batch_job_execution WHERE job_instance_id = $1 ORDER BY job_execution_id DESC",
            job_instance_id
        )
            .fetch_all(&self.pool)
            .await?;

        Ok(job_executions)
    }

    pub async fn get_job_executions_by_status(
        &self,
        status: &str,
    ) -> Result<Vec<BatchJobExecution>> {
        let job_executions = sqlx::query_as!(
            BatchJobExecution,
            "SELECT job_execution_id, version, job_instance_id, create_time, start_time, end_time, status, exit_code, exit_message, last_updated FROM spring_batch.batch_job_execution WHERE status = $1 ORDER BY create_time DESC",
            status
        )
            .fetch_all(&self.pool)
            .await?;

        Ok(job_executions)
    }

    pub async fn get_latest_job_executions(&self, limit: i64) -> Result<Vec<BatchJobExecution>> {
        let job_executions = sqlx::query_as!(
            BatchJobExecution,
            "SELECT job_execution_id, version, job_instance_id, create_time, start_time, end_time, status, exit_code, exit_message, last_updated FROM spring_batch.batch_job_execution ORDER BY create_time DESC LIMIT $1",
            limit
        )
            .fetch_all(&self.pool)
            .await?;

        Ok(job_executions)
    }

    pub async fn get_running_job_executions(&self) -> Result<Vec<BatchJobExecution>> {
        let job_executions = sqlx::query_as!(
            BatchJobExecution,
            "SELECT job_execution_id, version, job_instance_id, create_time, start_time, end_time, status, exit_code, exit_message, last_updated FROM spring_batch.batch_job_execution WHERE status IN ('STARTED', 'STARTING') ORDER BY create_time DESC"
        )
            .fetch_all(&self.pool)
            .await?;

        Ok(job_executions)
    }

    pub async fn get_failed_job_executions(
        &self,
        limit: Option<i64>,
    ) -> Result<Vec<BatchJobExecution>> {
        let limit = limit.unwrap_or(50);
        let job_executions = sqlx::query_as!(
            BatchJobExecution,
            "SELECT job_execution_id, version, job_instance_id, create_time, start_time, end_time, status, exit_code, exit_message, last_updated FROM spring_batch.batch_job_execution WHERE status = 'FAILED' ORDER BY create_time DESC LIMIT $1",
            limit
        )
            .fetch_all(&self.pool)
            .await?;

        Ok(job_executions)
    }

    // Job Execution Parameters
    pub async fn get_job_execution_params(
        &self,
        job_execution_id: i64,
    ) -> Result<Vec<BatchJobExecutionParams>> {
        let params = sqlx::query_as!(
            BatchJobExecutionParams,
            "SELECT job_execution_id, parameter_name, parameter_type, parameter_value, identifying FROM spring_batch.batch_job_execution_params WHERE job_execution_id = $1 ORDER BY parameter_name",
            job_execution_id
        )
            .fetch_all(&self.pool)
            .await?;

        Ok(params)
    }

    // Step Execution Read Operations
    pub async fn get_step_execution(
        &self,
        step_execution_id: i64,
    ) -> Result<Option<BatchStepExecution>> {
        let step_execution = sqlx::query_as!(
            BatchStepExecution,
            "SELECT step_execution_id, version, step_name, job_execution_id, create_time, start_time, end_time, status, commit_count, read_count, filter_count, write_count, read_skip_count, write_skip_count, process_skip_count, rollback_count, exit_code, exit_message, last_updated FROM spring_batch.batch_step_execution WHERE step_execution_id = $1",
            step_execution_id
        )
            .fetch_optional(&self.pool)
            .await?;

        Ok(step_execution)
    }

    pub async fn get_step_executions_by_job(
        &self,
        job_execution_id: i64,
    ) -> Result<Vec<BatchStepExecution>> {
        let step_executions = sqlx::query_as!(
            BatchStepExecution,
            "SELECT step_execution_id, version, step_name, job_execution_id, create_time, start_time, end_time, status, commit_count, read_count, filter_count, write_count, read_skip_count, write_skip_count, process_skip_count, rollback_count, exit_code, exit_message, last_updated FROM spring_batch.batch_step_execution WHERE job_execution_id = $1 ORDER BY step_execution_id",
            job_execution_id
        )
            .fetch_all(&self.pool)
            .await?;

        Ok(step_executions)
    }

    pub async fn get_failed_step_executions(
        &self,
        limit: Option<i64>,
    ) -> Result<Vec<BatchStepExecution>> {
        let limit = limit.unwrap_or(50);
        let step_executions = sqlx::query_as!(
            BatchStepExecution,
            "SELECT step_execution_id, version, step_name, job_execution_id, create_time, start_time, end_time, status, commit_count, read_count, filter_count, write_count, read_skip_count, write_skip_count, process_skip_count, rollback_count, exit_code, exit_message, last_updated FROM spring_batch.batch_step_execution WHERE status = 'FAILED' ORDER BY create_time DESC LIMIT $1",
            limit
        )
            .fetch_all(&self.pool)
            .await?;

        Ok(step_executions)
    }

    // Context Read Operations
    pub async fn get_job_execution_context(
        &self,
        job_execution_id: i64,
    ) -> Result<Option<BatchJobExecutionContext>> {
        let context = sqlx::query_as!(
            BatchJobExecutionContext,
            "SELECT job_execution_id, short_context, serialized_context FROM spring_batch.batch_job_execution_context WHERE job_execution_id = $1",
            job_execution_id
        )
            .fetch_optional(&self.pool)
            .await?;

        Ok(context)
    }

    pub async fn get_step_execution_context(
        &self,
        step_execution_id: i64,
    ) -> Result<Option<BatchStepExecutionContext>> {
        let context = sqlx::query_as!(
            BatchStepExecutionContext,
            "SELECT step_execution_id, short_context, serialized_context FROM spring_batch.batch_step_execution_context WHERE step_execution_id = $1",
            step_execution_id
        )
            .fetch_optional(&self.pool)
            .await?;

        Ok(context)
    }

    // Summary and Analytics Operations
    pub async fn get_job_execution_summary(
        &self,
        job_execution_id: i64,
    ) -> Result<Option<JobExecutionSummary>> {
        let summary = sqlx::query!(
            r#"
            SELECT 
                je.job_execution_id,
                je.job_instance_id,
                ji.job_name,
                je.status,
                je.create_time,
                je.start_time,
                je.end_time,
                EXTRACT(EPOCH FROM (je.end_time - je.start_time))::bigint as duration_seconds,
                je.exit_code
            FROM spring_batch.batch_job_execution je
            JOIN spring_batch.batch_job_instance ji ON je.job_instance_id = ji.job_instance_id
            WHERE je.job_execution_id = $1
            "#,
            job_execution_id
        )
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = summary {
            Ok(Some(JobExecutionSummary {
                job_execution_id: row.job_execution_id,
                job_instance_id: row.job_instance_id,
                job_name: row.job_name,
                status: row.status,
                create_time: row.create_time,
                start_time: row.start_time,
                end_time: row.end_time,
                duration_seconds: row.duration_seconds,
                exit_code: row.exit_code,
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn get_job_instance_summaries(
        &self,
        limit: Option<i64>,
    ) -> Result<Vec<JobInstanceSummary>> {
        let limit = limit.unwrap_or(100);
        let summaries = sqlx::query!(
            r#"
            SELECT 
                ji.job_instance_id,
                ji.job_name,
                ji.job_key,
                COUNT(je.job_execution_id) as total_executions,
                (SELECT status FROM spring_batch.batch_job_execution 
                 WHERE job_instance_id = ji.job_instance_id 
                 ORDER BY create_time DESC LIMIT 1) as last_execution_status,
                (SELECT create_time FROM spring_batch.batch_job_execution 
                 WHERE job_instance_id = ji.job_instance_id 
                 ORDER BY create_time DESC LIMIT 1) as last_execution_time
            FROM spring_batch.batch_job_instance ji
            LEFT JOIN spring_batch.batch_job_execution je ON ji.job_instance_id = je.job_instance_id
            GROUP BY ji.job_instance_id, ji.job_name, ji.job_key
            ORDER BY ji.job_instance_id DESC
            LIMIT $1
            "#,
            limit
        )
        .fetch_all(&self.pool)
        .await?;

        let result = summaries
            .into_iter()
            .map(|row| JobInstanceSummary {
                job_instance_id: row.job_instance_id,
                job_name: row.job_name,
                job_key: row.job_key,
                total_executions: row.total_executions.unwrap_or(0),
                last_execution_status: row.last_execution_status,
                last_execution_time: row.last_execution_time,
            })
            .collect();

        Ok(result)
    }

    pub async fn get_job_statistics_by_name(&self, job_name: &str) -> Result<serde_json::Value> {
        let stats = sqlx::query!(
            r#"
        SELECT 
            COUNT(*) as total_executions,
            COUNT(CASE WHEN je.status = 'COMPLETED' THEN 1 END) as completed_count,
            COUNT(CASE WHEN je.status = 'FAILED' THEN 1 END) as failed_count,
            COUNT(CASE WHEN je.status IN ('STARTED', 'STARTING') THEN 1 END) as running_count,
            AVG(EXTRACT(EPOCH FROM (je.end_time - je.start_time))) as avg_duration_seconds,
            MIN(je.create_time) as first_execution,
            MAX(je.create_time) as last_execution
        FROM spring_batch.batch_job_execution je
        JOIN spring_batch.batch_job_instance ji ON je.job_instance_id = ji.job_instance_id
        WHERE ji.job_name = $1
        "#,
            job_name
        )
        .fetch_one(&self.pool)
        .await?;

        // Convert BigDecimal to f64 for JSON serialisation
        let avg_duration = stats
            .avg_duration_seconds
            .map(|bd| bd.to_string().parse::<f64>().unwrap_or(0.0));

        Ok(serde_json::json!({
            "job_name": job_name,
            "total_executions": stats.total_executions.unwrap_or(0),
            "completed_count": stats.completed_count.unwrap_or(0),
            "failed_count": stats.failed_count.unwrap_or(0),
            "running_count": stats.running_count.unwrap_or(0),
            "avg_duration_seconds": avg_duration,
            "first_execution": stats.first_execution,
            "last_execution": stats.last_execution
        }))
    }

    // List all unique job names
    pub async fn get_all_job_names(&self) -> Result<Vec<String>> {
        let job_names = sqlx::query!(
            "SELECT DISTINCT job_name FROM spring_batch.batch_job_instance ORDER BY job_name"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(job_names.into_iter().map(|row| row.job_name).collect())
    }
}
