mod transactions;

use axum::{
    routing::get,
    Router
};
use sqlx::{postgres::PgPoolOptions, PgPool};
use dotenvy::dotenv;
use std::env;


#[derive(Clone)]
struct AppState {
    db: PgPool
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");

    // Initialize database pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .unwrap();

    println!("Database initialized.");
    
    // Initialize App State
    let state = AppState { db: pool };
    
    let app = Router::new()
        .route("/", get(health))
        .nest("/transactions", transactions::router())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:3000"
    ).await.unwrap();

    axum::serve(listener, app).await.unwrap();
}

async fn health() -> &'static str {
    "Hello this is penny backend."
}