mod models;
use models::{
    CreateTransactionsRequest,
    GetTransactionsRequest, 
    GetTransactionsResponse, 
    Transaction
};
use axum::{
    Extension,
    extract::{State, Path},
    Router, 
    routing::get, 
    http::{StatusCode}, 
    Json
};
use uuid::Uuid;
use crate::auth::AuthUser;
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_transactions).post(create_transaction))
        .route("/{id}", get(get_transaction))
}

pub async fn get_transaction(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<Transaction>, StatusCode> {

    let transaction = sqlx::query_as::<_, Transaction>(
        "SELECT * FROM transaction
         WHERE id = $1 AND user_id = $2"
    )
    .bind(id)
    .bind(user.id)
    .fetch_one(&state.db)
    .await
    .map_err(|err| {
        eprintln!("Failed to fetch transaction: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(transaction))
}
// TODO: Month for budget 
#[axum::debug_handler]
pub async fn get_transactions(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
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
    .bind(user.id)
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

pub async fn create_transaction(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Json(payload): Json<CreateTransactionsRequest>,
) -> Result<Json<Transaction>, StatusCode> {
    let transaction = sqlx::query_as::<_, Transaction>(
        "INSERT INTO transaction (
            user_id,
            name,
            amount_cents,
            type,
            category,
            source,
            occured_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, COALESCE($7, now()))
        RETURNING *"
    )
    .bind(user.id)
    .bind(payload.name)
    .bind(payload.amount_cents)
    .bind(payload.r#type)
    .bind(payload.category)
    .bind(payload.source)
    .bind(payload.occurred_at)
    .fetch_one(&state.db)
    .await
    .map_err(|err| {
        eprintln!("Failed to insert into transactions: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(transaction))
}