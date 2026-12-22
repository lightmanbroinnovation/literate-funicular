use axum::{
    Router,
           routing::{post,get,patch}
};
use crate::Task::service::{create_task, get_task};

pub fn router() -> Router {
    Router::new().route("/task", post(create_task)).route("/tasks", get(get_task))
}
