use axum::{http::StatusCode, Json};

use crate::models::{Balance, Trade};

pub async fn get_balance() -> Result<Json<Vec<Balance>>, StatusCode> {
    Ok(Json(vec![]))
}

pub async fn get_trades() -> Result<Json<Vec<Trade>>, StatusCode> {
    Ok(Json(vec![]))
}
