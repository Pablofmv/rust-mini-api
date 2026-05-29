use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json,
    Router,
};

use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tracing::{error, info};

#[derive(Clone, Debug, Serialize)]
struct User {
    id: u64,
    username: String,
}

#[derive(Deserialize)]
struct CreateUserRequest {
    username: String,
}

type Db = Arc<Mutex<Vec<User>>>;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let db: Db = Arc::new(Mutex::new(Vec::new()));

    let app = Router::new()
    .route("/health", get(health))
    .route("/users", post(create_user).get(get_users))
    .route("/users/{id}", get(get_user))
    .with_state(db);

    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();

    println!("Server running on 127.0.0.1:3000");

    axum::serve(listener,app).await.unwrap();
}

async fn health() -> &'static str {
    "OK"
}

async fn create_user(State(db): State<Db>, Json(req): Json<CreateUserRequest>,) -> Result<Json<User>, StatusCode> {

    let mut users = db.lock().map_err(|e| {
        error!(
            error = ?e,
            "failed to lock db in create_user"
        );

        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let id = users.len() as u64 + 1;

    let user = User {
        id,
        username: req.username,
    };

    info!(
        user_id = user.id,
        username = %user.username,
        "creating user"
    );

    users.push(user.clone());

    Ok(Json(user))

}

async fn get_user(State(db): State<Db>, Path(id): Path<u64>) -> Result<Json<User>, StatusCode> {
    let users = db.lock()
        .map_err(|e| {
            error!(
                error = ?e,
                user_id = id,
                "failed to lock dv in get_user"
            );

            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let user = users.iter().find(|user| user.id == id).cloned();

    match user {
        Some(user) => {

            info!(
                user_id = id,
                "user not found"
            );

            Ok(Json(user))
        }

        None => {
            error!(
                user_id = id,
                "user not found"
            );

            Err(StatusCode::NOT_FOUND)
        }
    }
}

async fn get_users(
    State(db): State<Db>,
) -> Json<Vec<User>> {

    let users = db.lock().unwrap();

    Json(users.clone())
}