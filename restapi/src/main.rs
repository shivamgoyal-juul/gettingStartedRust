use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

// This struct represents the data we want to send/receive as JSON
#[derive(Serialize, Deserialize)]
struct User {
    id: u64,
    username: String,
}

#[tokio::main]
async fn main() {
    // 1. Define your "Routes" (The paths people can visit)
    let app = Router::new()
        .route("/", get(root))
        .route("/users", post(create_user));

    // 2. Specify the address
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Server running at http://{}", addr);

    // 3. Start the server
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// Handler for GET /
async fn root() -> &'static str {
    "Hello, welcome to my Rust API!"
}

// Handler for POST /users (Accepts JSON, returns JSON)
async fn create_user(Json(payload): Json<User>) -> Json<User> {
    println!("Creating user: {}", payload.username);
    // In a real app, you'd save to a database here
    Json(payload)
}