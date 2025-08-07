#![allow(dead_code)]

mod commands;

use anyhow::Result;
use beholder_lib::SpringBatchReader;
use beholder_lib::repository;
use clap::Parser;
use commands::{
    Cli, Commands, JobExecutionCommands, JobInstanceCommands, MonitorCommands,
    StepExecutionCommands,
};
use dotenv::dotenv;
use std::env;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set in a '.env' file");

    let db = repository::SpringBatchReader::new(&database_url).await?;

    let cli = Cli::parse();

    match cli.command {
        Commands::DbConnectionHealth => match db.health_check().await {
            Ok(()) => println!("✅ Database connection is healthy!"),
            Err(e) => eprintln!("❌ Database connection failed: {e}"),
        },
        Commands::JobInstance(cmd) => {
            handle_job_instance_command(&db, cmd).await?;
        }
        Commands::JobExecution(cmd) => {
            handle_job_execution_command(&db, cmd).await?;
        }
        Commands::StepExecution(cmd) => {
            handle_step_execution_command(&db, cmd).await?;
        }
        Commands::Monitor(cmd) => {
            handle_monitor_command(&db, cmd).await?;
        }
    }

    Ok(())
}

async fn handle_job_instance_command(
    db: &SpringBatchReader,
    cmd: JobInstanceCommands,
) -> Result<()> {
    match cmd {
        JobInstanceCommands::Get { .. } => {
            if let Some(id) = cmd.get_id() {
                match db.get_job_instance(id).await {
                    Ok(Some(instance)) => {
                        println!("✅ Job instance found:");
                        println!("{}", serde_json::to_string_pretty(&instance)?);
                    }
                    Ok(None) => println!("❌ Job instance not found"),
                    Err(e) => eprintln!("❌ Error fetching job instance: {e}"),
                }
            }
        }
        JobInstanceCommands::List => match db.get_all_job_instances().await {
            Ok(instances) => {
                if instances.is_empty() {
                    println!("📝 No job instances found");
                } else {
                    println!("✅ Found {} job instance(s):", instances.len());
                    for instance in instances {
                        println!("{}", serde_json::to_string_pretty(&instance)?);
                        println!("---");
                    }
                }
            }
            Err(e) => eprintln!("❌ Error fetching job instances: {e}"),
        },
        JobInstanceCommands::ByName { .. } => {
            if let Some(name) = cmd.get_name() {
                match db.get_job_instances_by_name(name).await {
                    Ok(instances) => {
                        if instances.is_empty() {
                            println!("📝 No job instances found for job: {name}");
                        } else {
                            println!(
                                "✅ Found {} job instance(s) for '{}':",
                                instances.len(),
                                name
                            );
                            for instance in instances {
                                println!("{}", serde_json::to_string_pretty(&instance)?);
                                println!("---");
                            }
                        }
                    }
                    Err(e) => eprintln!("❌ Error fetching job instances: {e}"),
                }
            }
        }
    }
    Ok(())
}

async fn handle_job_execution_command(
    db: &SpringBatchReader,
    cmd: JobExecutionCommands,
) -> Result<()> {
    match cmd {
        JobExecutionCommands::Get { .. } => {
            if let Some(id) = cmd.get_id() {
                match db.get_job_execution(id).await {
                    Ok(Some(execution)) => {
                        println!("✅ Job execution found:");
                        println!("{}", serde_json::to_string_pretty(&execution)?);
                    }
                    Ok(None) => println!("❌ Job execution not found"),
                    Err(e) => eprintln!("❌ Error fetching job execution: {e}"),
                }
            }
        }
        JobExecutionCommands::ByInstance { .. } => {
            if let Some(instance_id) = cmd.get_instance_id() {
                match db.get_job_executions_by_instance(instance_id).await {
                    Ok(executions) => {
                        if executions.is_empty() {
                            println!("📝 No job executions found for instance: {instance_id}");
                        } else {
                            println!(
                                "✅ Found {} job execution(s) for instance {}:",
                                executions.len(),
                                instance_id
                            );
                            for execution in executions {
                                println!("{}", serde_json::to_string_pretty(&execution)?);
                                println!("---");
                            }
                        }
                    }
                    Err(e) => eprintln!("❌ Error fetching job executions: {e}"),
                }
            }
        }

        JobExecutionCommands::ByStatus { status } => {
            match db.get_job_executions_by_status(&status).await {
                Ok(executions) => {
                    if executions.is_empty() {
                        println!("📝 No job executions found with status: {status}");
                    } else {
                        println!(
                            "✅ Found {} job execution(s) with status '{}':",
                            executions.len(),
                            status
                        );
                        for execution in executions {
                            println!("{}", serde_json::to_string_pretty(&execution)?);
                            println!("---");
                        }
                    }
                }
                Err(e) => eprintln!("❌ Error fetching job executions by status: {e}"),
            }
        }
        JobExecutionCommands::Params { .. } => {
            if let Some(id) = cmd.get_id() {
                match db.get_job_execution_params(id).await {
                    Ok(params) => {
                        if params.is_empty() {
                            println!("📝 No parameters found for job execution: {id}");
                        } else {
                            println!(
                                "✅ Found {} parameter(s) for job execution {}:",
                                params.len(),
                                id
                            );
                            for param in params {
                                println!("{}", serde_json::to_string_pretty(&param)?);
                                println!("---");
                            }
                        }
                    }
                    Err(e) => eprintln!("❌ Error fetching job execution parameters: {e}"),
                }
            }
        }
    }
    Ok(())
}

async fn handle_step_execution_command(
    db: &SpringBatchReader,
    cmd: StepExecutionCommands,
) -> Result<()> {
    match cmd {
        StepExecutionCommands::ByJob { .. } => {
            if let Some(job_execution_id) = cmd.get_job_execution_id() {
                match db.get_step_executions_by_job(job_execution_id).await {
                    Ok(executions) => {
                        if executions.is_empty() {
                            println!(
                                "📝 No step executions found for job execution: {job_execution_id}"
                            );
                        } else {
                            println!(
                                "✅ Found {} step execution(s) for job execution {job_execution_id}:",
                                executions.len()
                            );
                            for execution in executions {
                                println!("{}", serde_json::to_string_pretty(&execution)?);
                                println!("---");
                            }
                        }
                    }
                    Err(e) => eprintln!("❌ Error fetching step executions: {e}"),
                }
            }
        }
    }
    Ok(())
}

async fn handle_monitor_command(db: &SpringBatchReader, cmd: MonitorCommands) -> Result<()> {
    match cmd {
        MonitorCommands::Latest { .. } => {
            if let Some(limit) = cmd.get_limit() {
                match db.get_latest_job_executions(limit).await {
                    Ok(executions) => {
                        if executions.is_empty() {
                            println!("📝 No job executions found");
                        } else {
                            println!("✅ Latest {} job execution(s):", executions.len());
                            for execution in executions {
                                println!("{}", serde_json::to_string_pretty(&execution)?);
                                println!("---");
                            }
                        }
                    }
                    Err(e) => eprintln!("❌ Error fetching latest job executions: {e}"),
                }
            }
        }
        MonitorCommands::Running => match db.get_running_job_executions().await {
            Ok(executions) => {
                if executions.is_empty() {
                    println!("📝 No running job executions found");
                } else {
                    println!("✅ Found {} running job execution(s):", executions.len());
                    for execution in executions {
                        println!("{}", serde_json::to_string_pretty(&execution)?);
                        println!("---");
                    }
                }
            }
            Err(e) => eprintln!("❌ Error fetching running job executions: {e}"),
        },
    }
    Ok(())
}
