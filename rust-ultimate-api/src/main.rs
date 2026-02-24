use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

// 1. The Model
#[derive(Serialize, Deserialize, Clone)]
struct User {
    id: u64,
    username: String,
}

// 2. The Database Type
type Db = Arc<Mutex<Vec<User>>>;

#[tokio::main]
async fn main() {
    let shared_db = Arc::new(Mutex::new(Vec::new()));

    let app = Router::new()
        .route("/users", get(get_users))
        .route("/users", post(create_user))
        .route("/users/:id", axum::routing::delete(delete_user))
        .route("/users/:id", axum::routing::put(update_user))
        .with_state(shared_db);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("🚀 Ultimate API running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

// --- HANDLERS ---

// GET: List all users
async fn get_users(State(db): State<Db>) -> Json<Vec<User>> {
    let users = db.lock().unwrap();
    Json(users.clone())
}

// POST: Create a user (with a check for duplicate IDs)
async fn create_user(
    State(db): State<Db>, 
    Json(payload): Json<User>
) -> Result<(StatusCode, Json<User>), StatusCode> {
    let mut users = db.lock().unwrap();

    // Check if ID already exists
    if users.iter().any(|u| u.id == payload.id) {
        return Err(StatusCode::CONFLICT); // 409 Conflict
    }

    users.push(payload.clone());
    Ok((StatusCode::CREATED, Json(payload))) // 201 Created
}

// Handler to update a user's name
async fn update_user(
    Path(id): Path<u64>, 
    State(db): State<Db>, 
    Json(payload): Json<UpdateUserPayload> // We'll define this struct next
) -> StatusCode {
    let mut users = db.lock().unwrap();

    if let Some(user) = users.iter_mut().find(|u| u.id == id) {
        user.username = payload.username;
        StatusCode::OK // 200 OK
    } else {
        StatusCode::NOT_FOUND // 404 Not Found
    }
}

// A simple struct for the update request (we only want to change the name)
#[derive(Deserialize)]
struct UpdateUserPayload {
    username: String,
}

// DELETE: Remove a user (with proper 404 handling)
async fn delete_user(
    Path(id): Path<u64>, 
    State(db): State<Db>
) -> StatusCode {
    let mut users = db.lock().unwrap();

    if let Some(pos) = users.iter().position(|u| u.id == id) {
        users.remove(pos);
        StatusCode::NO_CONTENT // 204 Success, nothing to return
    } else {
        StatusCode::NOT_FOUND // 404 Not Found
    }
}