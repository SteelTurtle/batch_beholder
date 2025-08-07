use chrono::NaiveDateTime;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

mod naive_datetime_serde {
    use super::*;

    pub fn serialize<S>(dt: &NaiveDateTime, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&dt.format("%Y-%m-%d %H:%M:%S").to_string())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<NaiveDateTime, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        NaiveDateTime::parse_from_str(&s, "%Y-%m-%d %H:%M:%S").map_err(serde::de::Error::custom)
    }
}

mod naive_datetime_option_serde {
    use super::*;

    pub fn serialize<S>(opt: &Option<NaiveDateTime>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match opt {
            Some(dt) => serializer.serialize_some(&dt.format("%Y-%m-%d %H:%M:%S").to_string()),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<NaiveDateTime>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let opt = Option::<String>::deserialize(deserializer)?;
        match opt {
            Some(s) => NaiveDateTime::parse_from_str(&s, "%Y-%m-%d %H:%M:%S")
                .map(Some)
                .map_err(serde::de::Error::custom),
            None => Ok(None),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct BatchJobInstance {
    pub job_instance_id: i64,
    pub version: Option<i64>,
    pub job_name: String,
    pub job_key: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct BatchJobExecution {
    pub job_execution_id: i64,
    pub version: Option<i64>,
    pub job_instance_id: i64,
    #[serde(with = "naive_datetime_serde")]
    pub create_time: NaiveDateTime,
    #[serde(with = "naive_datetime_option_serde")]
    pub start_time: Option<NaiveDateTime>,
    #[serde(with = "naive_datetime_option_serde")]
    pub end_time: Option<NaiveDateTime>,
    pub status: Option<String>,
    pub exit_code: Option<String>,
    pub exit_message: Option<String>,
    #[serde(with = "naive_datetime_option_serde")]
    pub last_updated: Option<NaiveDateTime>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct BatchJobExecutionParams {
    pub job_execution_id: i64,
    pub parameter_name: String,
    pub parameter_type: String,
    pub parameter_value: Option<String>,
    pub identifying: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct BatchStepExecution {
    pub step_execution_id: i64,
    pub version: i64,
    pub step_name: String,
    pub job_execution_id: i64,
    #[serde(with = "naive_datetime_serde")]
    pub create_time: NaiveDateTime,
    #[serde(with = "naive_datetime_option_serde")]
    pub start_time: Option<NaiveDateTime>,
    #[serde(with = "naive_datetime_option_serde")]
    pub end_time: Option<NaiveDateTime>,
    pub status: Option<String>,
    pub commit_count: Option<i64>,
    pub read_count: Option<i64>,
    pub filter_count: Option<i64>,
    pub write_count: Option<i64>,
    pub read_skip_count: Option<i64>,
    pub write_skip_count: Option<i64>,
    pub process_skip_count: Option<i64>,
    pub rollback_count: Option<i64>,
    pub exit_code: Option<String>,
    pub exit_message: Option<String>,
    pub last_updated: Option<NaiveDateTime>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct BatchStepExecutionContext {
    pub step_execution_id: i64,
    pub short_context: String,
    pub serialized_context: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct BatchJobExecutionContext {
    pub job_execution_id: i64,
    pub short_context: String,
    pub serialized_context: Option<String>,
}

// Summary views for better reporting
#[derive(Debug, Serialize, Deserialize)]
pub struct JobExecutionSummary {
    pub job_execution_id: i64,
    pub job_instance_id: i64,
    pub job_name: String,
    pub status: Option<String>,
    #[serde(with = "naive_datetime_serde")]
    pub create_time: NaiveDateTime,
    #[serde(with = "naive_datetime_option_serde")]
    pub start_time: Option<NaiveDateTime>,
    #[serde(with = "naive_datetime_option_serde")]
    pub end_time: Option<NaiveDateTime>,
    pub duration_seconds: Option<i64>,
    pub exit_code: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JobInstanceSummary {
    pub job_instance_id: i64,
    pub job_name: String,
    pub job_key: String,
    pub total_executions: i64,
    pub last_execution_status: Option<String>,
    #[serde(with = "naive_datetime_option_serde")]
    pub last_execution_time: Option<NaiveDateTime>,
}
