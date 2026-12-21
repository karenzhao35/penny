use crate::AppState;
use crate::env;
use axum::{
    middleware::{Next},
    response::Response,
    extract::{State, Request},
    http::{StatusCode, header}
};
use uuid::Uuid;
use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct AuthUser {
    pub id: Uuid,
}

pub async fn middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Extract the access token
    let token = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?;
    
    let user = verify_token(&state, token).await?;

    // Attach verified user to this request
    request.extensions_mut().insert(user);

    // Continue to the handler
    Ok(next.run(request).await)
}



pub async fn verify_token(
    state: &AppState,
    token: &str,
) -> Result<AuthUser, StatusCode> {
    // Send request to Supabase

    let supabase_url = env::var("SUPABASE_URL")
        .expect("SUPABASE_URL must be set");
    let supabase_publishable_key = env::var("SUPABASE_PUBLISHABLE_KEY")
        .expect("SUPABASE_PUBLISHABLE_KEY must be set");
    
    let response = state.http_client
        .get(format!("{}/auth/v1/user", supabase_url))
        .header("apikey", supabase_publishable_key)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    match response.status().as_u16() {
        401 | 403 => return Err(StatusCode::UNAUTHORIZED),
        200 => (),
        _ => return Err(StatusCode::BAD_GATEWAY),
    }

    let user = response
        .json::<AuthUser>()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    Ok(user)
}