use axum::{
    Router,
           routing::{post,get,patch}
};
use crate::Task::Service::create_task;

pub fn router() -> Router {
    Router::new().route("/task", post(create_task))
}
