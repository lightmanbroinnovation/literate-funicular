use std::time::Instant;
use axum::{Error, Json};
use chrono::DateTime;
use serde::de::Unexpected::Option;
use crate::error::AppError;
use crate::Task::dto::{CreateTaskDto, CreateTaskResponse};
use crate::Task::task::Task;

pub async fn create_task(Json(req):Json<CreateTaskDto>) -> Result<Json<CreateTaskResponse>,AppError> {

    if req.title.trim().is_empty() {
        return Err(AppError::BadRequest("Empty title".to_string()))
    }
    let task = Task {
        title: req.title,
        completed: req.completed,
        note:req.note,
        date: req.date.unwrap().to_string(),
    };

    let response = CreateTaskResponse {
        message: "Task created successfully".to_string(),
        task
    };

    Ok(Json(response))
}

pub async fn get_task() -> Result< Json<CreateTaskResponse>,AppError> {

    let task = Task {
        title: "Sample task".to_string(),
        completed: false,
        note:None,
        date: "12-22-2026:18:29:10:00".to_string(),
    };

    let response = CreateTaskResponse {
        message: "Task created successfully".to_string(),
        task
    };
    
    Ok(Json(response))
}