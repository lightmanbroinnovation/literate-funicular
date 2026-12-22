use std::time::Instant;
use serde::{Serialize, Deserialize};
use chrono::Utc;
use crate::Task::Task::Task;

#[derive(Debug,Serialize, Deserialize)]
pub struct CreateTaskDto {
    pub title: String,

    #[serde(default)]
    pub completed: bool,

    #[serde(default="current_date")]
    pub date: Option<String>,
}

pub fn current_date() -> Option<String> {
    Some(Utc::now().to_rfc3339())
}

#[derive(Debug,Serialize, Deserialize)]
pub struct CreateTaskResponse {
    pub message: String,
    pub task: Task,
}