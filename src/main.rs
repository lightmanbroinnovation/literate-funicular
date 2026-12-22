pub mod Task;
pub mod error;

use ::std::env;
use axum::{
    Router,
    extract::{Path, Query},
    routing::get,
};

use tracing_subscriber::{layer::SubscriberExt,util::SubscriberInitExt};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use tokio::task::id;
use crate::Task::route::router;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    println!("Hello, world!");
    // Initiate logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(std::env::var("RUST_LOG")
                                                     .unwrap_or_else(|_| "info, server is running=debug".into()),))
        .with(tracing_subscriber::fmt::layer()).init();
    let port = env::var("PORT")
        .unwrap_or_else(|_| "5000".to_string())
        .parse::<u16>()
        .unwrap_or(5000);

    // Create app with routes
    let app = Router::new()
        .route("/", get(root))
        .nest("/api", Task::route::router());

    let address = SocketAddr::from(([127, 0, 0, 1], port));
    // Bind this server to a localhost IP with appropriate port
    let listener = tokio::net::TcpListener::bind(address).await.unwrap();

    //Serve the all
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Server has started"
}

async fn get_task(Path(id): Path<u32>) -> String {
    format!("Welcome {}!", id)
}
