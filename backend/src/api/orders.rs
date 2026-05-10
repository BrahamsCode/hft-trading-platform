use axum::{extract::State, http::StatusCode, Json};
use uuid::Uuid;

use crate::models::{CreateOrderRequest, Order, OrderStatus};
use crate::AppState;

pub async fn create_order(
    State(state): State<AppState>,
    Json(payload): Json<CreateOrderRequest>,
) -> Result<Json<Order>, StatusCode> {
    let order = Order {
        id: Uuid::new_v4(),
        user_id: Uuid::new_v4(), // En producción: extraer del JWT
        symbol: payload.symbol,
        side: payload.side,
        order_type: payload.order_type,
        price: payload.price.unwrap_or_default(),
        quantity: payload.quantity,
        filled_quantity: rust_decimal::Decimal::ZERO,
        remaining_quantity: payload.quantity,
        status: OrderStatus::Pending,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    // Procesar en matching engine
    let _trades = state.matching_engine.process_order(order.clone()).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(order))
}

pub async fn get_user_orders() -> Result<Json<Vec<Order>>, StatusCode> {
    Ok(Json(vec![]))
}

pub async fn cancel_order() -> Result<StatusCode, StatusCode> {
    Ok(StatusCode::OK)
}
