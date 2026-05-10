mod api;
mod auth;
mod config;
mod db;
mod matching_engine;
mod middleware;
mod models;
mod websocket;

use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber;

use crate::config::Config;
use crate::matching_engine::MatchingEngine;

/// Estado global de la aplicación
///
/// CONCEPTO AXUM:
/// Axum permite compartir estado entre handlers usando Arc (Atomic Reference Counting).
/// Esto permite acceso thread-safe sin copiar datos.
#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
    pub redis: redis::Client,
    pub matching_engine: MatchingEngine,
    pub config: Arc<Config>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Inicializar logging
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    tracing::info!("🚀 Iniciando HFT Trading Platform...");

    // Cargar configuración
    let config = Arc::new(Config::from_env()?);
    tracing::info!("✅ Configuración cargada");

    // Conectar a PostgreSQL
    let db = sqlx::postgres::PgPoolOptions::new()
        .max_connections(50)
        .connect(&config.database_url)
        .await?;
    tracing::info!("✅ Conectado a PostgreSQL");

    // Conectar a Redis
    let redis_client = redis::Client::open(config.redis_url.as_str())?;
    tracing::info!("✅ Conectado a Redis");

    // Inicializar matching engine
    let matching_engine = MatchingEngine::new();
    tracing::info!("✅ Matching engine inicializado");

    // Estado de la app
    let state = AppState {
        db,
        redis: redis_client,
        matching_engine,
        config: config.clone(),
    };

    // CORS - permitir frontend
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Rutas de la API
    let app = Router::new()
        // Health check
        .route("/health", get(health_check))

        // Auth
        .route("/api/auth/register", post(api::auth::register))
        .route("/api/auth/login", post(api::auth::login))

        // Trading
        .route("/api/orders", post(api::orders::create_order))
        .route("/api/orders", get(api::orders::get_user_orders))
        .route("/api/orders/:id/cancel", post(api::orders::cancel_order))

        // Market data
        .route("/api/market/ticker/:symbol", get(api::market::get_ticker))
        .route("/api/market/orderbook/:symbol", get(api::market::get_orderbook))
        .route("/api/market/trades/:symbol", get(api::market::get_recent_trades))

        // User
        .route("/api/user/balance", get(api::user::get_balance))
        .route("/api/user/trades", get(api::user::get_trades))

        // WebSocket
        .route("/ws", get(websocket::ws_handler))

        .layer(cors)
        .with_state(state);

    // Iniciar servidor
    let addr = format!("{}:{}", config.host, config.port);
    tracing::info!("🌐 Servidor escuchando en http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> &'static str {
    "OK"
}
