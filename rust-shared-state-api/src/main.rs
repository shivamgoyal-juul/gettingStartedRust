use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

// The Data Model
#[derive(Serialize, Deserialize, Clone)]
struct User {
    id: u64,
    username: String,
}

// Our Shared Database Type
type Db = Arc<Mutex<Vec<User>>>;

#[tokio::main]
async fn main() {
    // Initialize our list of users
    let shared_db = Arc::new(Mutex::new(Vec::new()));

    let app = Router::new()
        .route("/users", get(get_users))
        .route("/users", post(create_user))
        .with_state(shared_db);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("🚀 Server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

// Handler to list all users
async fn get_users(State(db): State<Db>) -> Json<Vec<User>> {
    let users = db.lock().unwrap();
    Json(users.clone())
}

// Handler to add a new user
async fn create_user(State(db): State<Db>, Json(payload): Json<User>) -> Json<User> {
    let mut users = db.lock().unwrap();
    users.push(payload.clone());
    Json(payload)
}