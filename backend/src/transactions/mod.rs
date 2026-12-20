mod handlers;

use axum::{Router, routing::get};
use handlers::{get_transactions, create_transaction};

pub fn router() -> Router {
    Router::new()
        .route("/", get(get_transactions).post(create_transaction))
}