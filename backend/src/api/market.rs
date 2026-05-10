use axum::{extract::{Path, State}, http::StatusCode, Json};

use crate::models::{MarketTicker, OrderBook, Trade};
use crate::AppState;

pub async fn get_ticker(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
) -> Result<Json<MarketTicker>, StatusCode> {
    // En producción: calcular desde trades recientes
    let ticker = MarketTicker {
        symbol,
        last_price: rust_decimal::Decimal::from(50000),
        bid: rust_decimal::Decimal::from(49990),
        ask: rust_decimal::Decimal::from(50010),
        spread: rust_decimal::Decimal::from(20),
        volume_24h: rust_decimal::Decimal::from(1500),
        high_24h: rust_decimal::Decimal::from(51000),
        low_24h: rust_decimal::Decimal::from(49000),
        price_change_24h: rust_decimal::Decimal::from(500),
        price_change_percent_24h: rust_decimal::Decimal::from(1),
        timestamp: chrono::Utc::now(),
    };

    Ok(Json(ticker))
}

pub async fn get_orderbook(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
) -> Result<Json<OrderBook>, StatusCode> {
    let order_book = state.matching_engine.get_order_book(&symbol).await
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(order_book))
}

pub async fn get_recent_trades() -> Result<Json<Vec<Trade>>, StatusCode> {
    Ok(Json(vec![]))
}
