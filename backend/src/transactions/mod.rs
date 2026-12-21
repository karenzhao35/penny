mod models;
use models::{GetTransactionsRequest, GetTransactionsResponse, Transaction};
use axum::{
    Extension,
    extract::State,
    Router, 
    routing::get, 
    http::StatusCode, 
    Json
};
use uuid::Uuid;
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_transactions).post(create_transaction))
}

// TODO: Month for budget 
#[axum::debug_handler]
pub async fn get_transactions(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Json(payload): Json<GetTransactionsRequest>,
) -> Result<Json<GetTransactionsResponse>, StatusCode> {

    let transactions = sqlx::query_as::<_, Transaction>(
        "SELECT * FROM transaction
         WHERE user_id = $1
           AND ($2::uuid IS NULL OR rule_id = $2)
           AND ($3::transaction_type IS NULL OR type = $3)
           AND ($4::transaction_category IS NULL OR category = $4)
           AND ($5::transaction_source IS NULL OR source = $5)
         ORDER BY occurred_at DESC"
    )
    .bind(user_id)
    .bind(payload.rule_id)
    .bind(payload.r#type)
    .bind(payload.category)
    .bind(payload.source)
    .fetch_all(&state.db)
    .await
    .map_err(|err| {
        eprintln!("Failed to fetch transactions: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(GetTransactionsResponse { transactions }))
}

pub async fn create_transaction() -> &'static str {
    "Create a transaction"
}