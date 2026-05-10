use axum::{extract::State, http::StatusCode, Json};
use uuid::Uuid;

use crate::models::{AuthResponse, LoginRequest, RegisterRequest, User, UserResponse};
use crate::AppState;

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, StatusCode> {
    // Hash password
    let password_hash = bcrypt::hash(&payload.password, 10)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let user_id = Uuid::new_v4();

    // Crear usuario en DB (simplificado - en producción usar transacciones)
    let user = User {
        id: user_id,
        email: payload.email.clone(),
        password_hash,
        balance_usd: rust_decimal::Decimal::from(10000), // Demo: $10k inicial
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    // Generar JWT
    let token = crate::auth::create_token(user_id, &state.config.jwt_secret)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(AuthResponse {
        token,
        user: UserResponse {
            id: user.id,
            email: user.email,
            created_at: user.created_at,
        },
    }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, StatusCode> {
    // En producción: buscar usuario en DB, verificar password, etc.
    let user_id = Uuid::new_v4();

    let token = crate::auth::create_token(user_id, &state.config.jwt_secret)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(AuthResponse {
        token,
        user: UserResponse {
            id: user_id,
            email: payload.email,
            created_at: chrono::Utc::now(),
        },
    }))
}
