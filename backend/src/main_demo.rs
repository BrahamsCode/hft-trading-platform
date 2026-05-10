// VERSIÓN DEMO - Sin PostgreSQL, solo matching engine en memoria

mod matching_engine;
mod models;

use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use uuid::Uuid;

use crate::matching_engine::MatchingEngine;
use crate::models::*;

#[derive(Clone)]
struct AppState {
    matching_engine: MatchingEngine,
}

#[tokio::main]
async fn main() {
    println!("🚀 HFT Trading Platform - DEMO MODE");
    println!("===================================\n");
    println!("✅ Matching Engine inicializado");
    println!("✅ WebSocket disponible (simulado)");
    println!("⚠️  Modo DEMO: Sin persistencia (solo memoria)\n");

    let matching_engine = MatchingEngine::new();
    let state = AppState { matching_engine };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/orders", post(create_order))
        .route("/api/market/orderbook/:symbol", get(get_orderbook))
        .route("/demo", get(demo_trades))
        .layer(cors)
        .with_state(state);

    println!("🌐 Servidor escuchando en http://127.0.0.1:8080");
    println!("📊 Prueba: http://127.0.0.1:8080/health");
    println!("🎯 Demo:   http://127.0.0.1:8080/demo\n");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> &'static str {
    "OK - HFT Trading Platform (Demo Mode)"
}

async fn create_order(
    State(state): State<AppState>,
    Json(payload): Json<CreateOrderRequest>,
) -> Result<Json<Order>, StatusCode> {
    let order = Order {
        id: Uuid::new_v4(),
        user_id: Uuid::new_v4(),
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

    let trades = state
        .matching_engine
        .process_order(order.clone())
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    println!("\n✅ Orden procesada:");
    println!("   ID: {}", order.id);
    println!("   Symbol: {}", order.symbol);
    println!("   Side: {:?}", order.side);
    println!("   Price: {}", order.price);
    println!("   Quantity: {}", order.quantity);
    println!("   Trades generados: {}", trades.len());

    for (i, trade) in trades.iter().enumerate() {
        println!("\n   Trade #{}:", i + 1);
        println!("     Precio: {}", trade.price);
        println!("     Cantidad: {}", trade.quantity);
    }

    Ok(Json(order))
}

async fn get_orderbook(
    State(state): State<AppState>,
    axum::extract::Path(symbol): axum::extract::Path<String>,
) -> Result<Json<OrderBook>, StatusCode> {
    let order_book = state
        .matching_engine
        .get_order_book(&symbol)
        .await
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(order_book))
}

async fn demo_trades(State(state): State<AppState>) -> Json<serde_json::Value> {
    use rust_decimal::Decimal;

    println!("\n🎯 Ejecutando demo de trading...\n");

    // Crear órdenes de compra
    let buy1 = Order {
        id: Uuid::new_v4(),
        user_id: Uuid::new_v4(),
        symbol: "BTC/USD".to_string(),
        side: OrderSide::Buy,
        order_type: OrderType::Limit,
        price: Decimal::new(50000, 0),
        quantity: Decimal::new(10, 1), // 1.0
        filled_quantity: Decimal::ZERO,
        remaining_quantity: Decimal::new(10, 1),
        status: OrderStatus::Pending,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    let buy2 = Order {
        id: Uuid::new_v4(),
        user_id: Uuid::new_v4(),
        symbol: "BTC/USD".to_string(),
        side: OrderSide::Buy,
        order_type: OrderType::Limit,
        price: Decimal::new(49900, 0),
        quantity: Decimal::new(8, 1), // 0.8
        filled_quantity: Decimal::ZERO,
        remaining_quantity: Decimal::new(8, 1),
        status: OrderStatus::Pending,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    // Crear órdenes de venta
    let sell1 = Order {
        id: Uuid::new_v4(),
        user_id: Uuid::new_v4(),
        symbol: "BTC/USD".to_string(),
        side: OrderSide::Sell,
        order_type: OrderType::Limit,
        price: Decimal::new(50100, 0),
        quantity: Decimal::new(5, 1), // 0.5
        filled_quantity: Decimal::ZERO,
        remaining_quantity: Decimal::new(5, 1),
        status: OrderStatus::Pending,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    let sell2 = Order {
        id: Uuid::new_v4(),
        user_id: Uuid::new_v4(),
        symbol: "BTC/USD".to_string(),
        side: OrderSide::Sell,
        order_type: OrderType::Limit,
        price: Decimal::new(50150, 0),
        quantity: Decimal::new(3, 1), // 0.3
        filled_quantity: Decimal::ZERO,
        remaining_quantity: Decimal::new(3, 1),
        status: OrderStatus::Pending,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    // Procesar órdenes
    println!("📝 Agregando órdenes al order book...\n");
    state.matching_engine.process_order(buy1).await.ok();
    state.matching_engine.process_order(buy2).await.ok();
    state.matching_engine.process_order(sell1).await.ok();
    state.matching_engine.process_order(sell2).await.ok();

    // Order de mercado que ejecuta trades
    println!("💥 Ejecutando orden de MERCADO (1.5 BTC)...\n");

    let market_buy = Order {
        id: Uuid::new_v4(),
        user_id: Uuid::new_v4(),
        symbol: "BTC/USD".to_string(),
        side: OrderSide::Buy,
        order_type: OrderType::Market,
        price: Decimal::ZERO,
        quantity: Decimal::new(15, 1), // 1.5
        filled_quantity: Decimal::ZERO,
        remaining_quantity: Decimal::new(15, 1),
        status: OrderStatus::Pending,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    let trades = state.matching_engine.process_order(market_buy).await.ok();

    let order_book = state
        .matching_engine
        .get_order_book("BTC/USD")
        .await
        .unwrap();

    Json(serde_json::json!({
        "message": "Demo ejecutado exitosamente",
        "trades_executed": trades.as_ref().map(|t| t.len()).unwrap_or(0),
        "order_book": order_book,
        "info": "Revisa la consola del servidor para ver los detalles"
    }))
}
