mod transactions;
mod auth;

use reqwest;
use axum;
use sqlx::{postgres::PgPoolOptions, PgPool};
use dotenvy::dotenv;
use std::env;

#[derive(Clone)]
struct AppState {
    db: PgPool,
    pub http_client: reqwest::Client,
    pub supabase_url: String,
    pub supabase_publishable_key: String,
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
    let state = AppState { 
        db: pool,
        http_client: reqwest::Client::new(),
        supabase_url: env::var("SUPABASE_URL")
            .expect("SUPABASE_URL must be set"),
        supabase_publishable_key: env::var("SUPABASE_PUBLISHABLE_KEY")
            .expect("SUPABASE_PUBLISHABLE_KEY must be set"),
    };
    
    let app = axum::Router::new()
        .nest("/transaction", transactions::router())
        .route_layer(
            axum::middleware::from_fn_with_state(
                state.clone(),
                auth::middleware,
            )
        )
        .route("/", axum::routing::get(|| async {"Hello this is penny backend."}))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:3000"
    ).await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
