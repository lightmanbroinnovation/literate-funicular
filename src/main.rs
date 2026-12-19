use serde::{Serialize,Deserialize};
use axum::{
    extract::{Path, Query},
    Router,
    routing::get
};
use std::collections::HashMap;
use tokio::task::id;

#[tokio::main]
async fn main() {

    println!("Hello, world!");

    // Create app with routes
    let app = Router::new().route("/", get(root)).route("/{id}",get(get_task));

    // Bind this server to a localhost IP with appropriate port
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();

    //Serve the a[[
    axum::serve(listener,app).await.unwrap();
}

async fn root()-> &'static str {
    "Server has started"
}

async fn get_task(Path(id): Path<u32>) -> String {
    format!("Welcome {}!", id)
}
