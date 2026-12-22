use axum::{Error, Json};
use crate::Task::Dto::{CreateTaskDto, CreateTaskResponse};
use crate::Task::Task::Task;

pub async fn create_task(Json(req):Json<CreateTaskDto>) -> Json<CreateTaskResponse> {
    let task = Task {
        title: req.title,
        completed: req.completed,
        note:None,
        date: req.date.unwrap().to_string(),
    };

    let response = CreateTaskResponse {
        message: "Task created successfully".to_string(),
        task
    };

    Json(response)
}