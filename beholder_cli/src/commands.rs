use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    author,
    version,
    about,
    long_about = "Spring Batch Database read and monitoring Operations"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Job Instance Operations
    #[command(subcommand)]
    JobInstance(JobInstanceCommands),

    /// Job Execution Operations
    #[command(subcommand)]
    JobExecution(JobExecutionCommands),

    /// Step Execution Operations
    #[command(subcommand)]
    StepExecution(StepExecutionCommands),

    /// Monitoring Operations
    #[command(subcommand)]
    Monitor(MonitorCommands),

    /// Check database connection health
    DbConnectionHealth,
}

#[derive(Subcommand)]
pub enum JobInstanceCommands {
    /// Get a job instance by ID
    Get {
        /// Job instance ID
        id: i64,
    },
    /// List all job instances
    List,
    /// Get job instances by name
    ByName {
        /// Job name
        name: String,
    },
}

#[derive(Subcommand)]
pub enum JobExecutionCommands {
    /// Get job execution by ID
    Get {
        /// Job execution ID
        id: i64,
    },
    /// Get job executions by instance ID
    ByInstance {
        /// Job instance ID
        instance_id: i64,
    },
    /// Get job executions by status
    ByStatus {
        /// Job execution status
        status: String,
    },
    /// Get job execution parameters
    Params {
        /// Job execution ID
        id: i64,
    },
}

#[derive(Subcommand)]
pub enum StepExecutionCommands {
    /// Get step executions by job execution ID
    ByJob {
        /// Job execution ID
        job_execution_id: i64,
    },
}

#[derive(Subcommand)]
pub enum MonitorCommands {
    /// Get latest job executions
    Latest {
        /// Number of executions to retrieve
        #[arg(short, long, default_value = "10")]
        limit: i64,
    },
    /// Get currently running jobs
    Running,
}

impl JobInstanceCommands {
    pub fn get_id(&self) -> Option<i64> {
        match self {
            JobInstanceCommands::Get { id } => Some(*id),
            _ => None,
        }
    }

    pub fn get_name(&self) -> Option<&String> {
        match self {
            JobInstanceCommands::ByName { name } => Some(name),
            _ => None,
        }
    }
}

impl JobExecutionCommands {
    pub fn get_id(&self) -> Option<i64> {
        match self {
            JobExecutionCommands::Get { id } | JobExecutionCommands::Params { id } => Some(*id),
            _ => None,
        }
    }

    pub fn get_instance_id(&self) -> Option<i64> {
        match self {
            JobExecutionCommands::ByInstance { instance_id } => Some(*instance_id),
            _ => None,
        }
    }

    pub fn get_status(&self) -> Option<&String> {
        match self {
            JobExecutionCommands::ByStatus { status } => Some(status),
            _ => None,
        }
    }
}

impl StepExecutionCommands {
    pub fn get_job_execution_id(&self) -> Option<i64> {
        let StepExecutionCommands::ByJob { job_execution_id } = self;
        Some(*job_execution_id)
    }
}

impl MonitorCommands {
    pub fn get_limit(&self) -> Option<i64> {
        match self {
            MonitorCommands::Latest { limit } => Some(*limit),
            _ => None,
        }
    }
}
