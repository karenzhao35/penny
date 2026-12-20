mod models;
use models::Transaction;
use axum::{extract::State,Router, routing::get};
use sqlx::types::Json;
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_transactions).post(create_transaction))
}

pub async fn get_transactions(State(state): State<AppState>) -> Json<GetTransactionsResponse> {
    let transactions = vec![
        Transaction {
            id: 1,
            name: String::from("Groceries"),
            amount_cents: 2500,
        }
    ];

    Json(transactions)
}

pub async fn create_transaction() -> &'static str {
    "Create a transaction"
}