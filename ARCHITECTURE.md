# 🏗️ Arquitectura Técnica - HFT Trading Platform

## 🎯 Decisiones de Diseño

### ¿Por Qué Rust + Axum?

#### Rust
- **Zero-cost abstractions**: Performance de C++ con seguridad de alto nivel
- **Memory safety sin GC**: Sin pauses impredecibles (critical para HFT)
- **Fearless concurrency**: Sistema de tipos previene data races
- **Type system**: Errores detectados en compile-time, no en producción

#### Axum (vs Actix-web/Rocket)
- **Tokio-native**: Mejor integración con async ecosystem
- **Type-safe**: Extractors tipados, menos errores runtime
- **Modern**: Async/await from day one
- **Modularity**: Easy to extend

### ¿Por Qué In-Memory Order Book?

```
COMPARACIÓN:

Database-backed:
  Orden nueva → Validar → INSERT a DB → Buscar matches en DB → UPDATE órdenes
  Latencia: ~5-15ms
  Throughput: ~10k órdenes/seg

In-Memory (Rust):
  Orden nueva → Validar → Match en RAM → Update balances
  Latencia: <1ms
  Throughput: 1M+ órdenes/seg
  
CONCLUSIÓN: 100x-500x mejora en performance
```

**Trade-offs:**
- ✅ Pro: Latencia ultra-baja
- ✅ Pro: Throughput masivo
- ❌ Con: Datos en RAM se pierden si crash
- ✅ Solución: Event Sourcing + Write-Ahead Log (WAL)

---

## 📊 Data Flow

### 1. Crear Orden (REST API)

```
Cliente (Next.js)
  ↓ POST /api/orders
  ↓ { symbol: "BTC/USD", side: "BUY", price: 50000, qty: 1.5 }
  ↓
API Handler (Rust)
  ↓ Validar (JWT, balances, limits)
  ↓
Matching Engine
  ↓ Intentar match inmediato
  ↓ Si no match completo → Agregar al order book
  ↓
Database (PostgreSQL)
  ↓ Guardar orden (async)
  ↓
WebSocket Broadcast
  ↓ Notificar a todos los clientes
  ↓ { type: "order_update", order: {...} }
  ↓
Redis Pub/Sub
  ↓ Publicar evento para otros servicios
  ↓
```

### 2. Match de Órdenes (Core Algorithm)

```rust
// Orden de COMPRA llega: BUY 1.5 BTC @ 50,100

Order Book (antes):
ASKS (ventas):
  50,000 @ 0.8 BTC  ← Match aquí primero
  50,100 @ 2.0 BTC  ← Luego aquí
  50,200 @ 1.0 BTC

// ALGORITMO:

1. Obtener mejor ask (50,000)
2. Comparar: buy_price (50,100) >= ask_price (50,000)? SÍ
3. Execute:
   - Cantidad: min(1.5, 0.8) = 0.8 BTC
   - Precio: 50,000 (precio del maker)
   - Crear Trade:
       { buyer, seller, price: 50,000, qty: 0.8 }
   - Actualizar balances:
       Buyer: -40,000 USD, +0.8 BTC
       Seller: +40,000 USD, -0.8 BTC
   - Fees:
       Buyer (taker): 0.2% = $80
       Seller (maker): 0.1% = $40

4. Remaining: 1.5 - 0.8 = 0.7 BTC
5. Siguiente ask (50,100)
6. Execute 0.7 BTC @ 50,100
7. Orden completada

Resultado:
  - 2 trades ejecutados
  - Precio promedio: ~50,047
  - Total: 1.5 BTC comprados
  - Broadcast vía WebSocket
```

### 3. Real-Time Updates (WebSocket)

```
Evento en Backend (Trade ejecutado)
  ↓
Rust → Serialize JSON
  ↓
WebSocket Broadcast a todos los clientes
  ↓
Next.js recibe en useEffect con WebSocket
  ↓
React State actualizado
  ↓
UI re-renderiza (Order Book, Charts, Trades)
```

---

## 🗄️ Database Schema (PostgreSQL)

```sql
-- Usuarios
CREATE TABLE users (
    id UUID PRIMARY KEY,
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    balance_usd DECIMAL(20,8) DEFAULT 0,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Órdenes
CREATE TABLE orders (
    id UUID PRIMARY KEY,
    user_id UUID REFERENCES users(id),
    symbol VARCHAR(20) NOT NULL,
    side VARCHAR(10) NOT NULL, -- BUY/SELL
    order_type VARCHAR(10) NOT NULL, -- LIMIT/MARKET
    price DECIMAL(20,8),
    quantity DECIMAL(20,8) NOT NULL,
    filled_quantity DECIMAL(20,8) DEFAULT 0,
    remaining_quantity DECIMAL(20,8),
    status VARCHAR(20) NOT NULL, -- PENDING/FILLED/CANCELLED
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),
    
    INDEX idx_user_orders (user_id, created_at DESC),
    INDEX idx_symbol_status (symbol, status)
);

-- Trades (historial de ejecuciones)
CREATE TABLE trades (
    id UUID PRIMARY KEY,
    symbol VARCHAR(20) NOT NULL,
    buy_order_id UUID REFERENCES orders(id),
    sell_order_id UUID REFERENCES orders(id),
    buyer_id UUID REFERENCES users(id),
    seller_id UUID REFERENCES users(id),
    price DECIMAL(20,8) NOT NULL,
    quantity DECIMAL(20,8) NOT NULL,
    buyer_fee DECIMAL(20,8),
    seller_fee DECIMAL(20,8),
    executed_at TIMESTAMPTZ DEFAULT NOW(),
    
    INDEX idx_symbol_trades (symbol, executed_at DESC),
    INDEX idx_user_trades (buyer_id, executed_at DESC),
    INDEX idx_seller_trades (seller_id, executed_at DESC)
);

-- Balances multi-asset
CREATE TABLE balances (
    id UUID PRIMARY KEY,
    user_id UUID REFERENCES users(id),
    asset VARCHAR(10) NOT NULL, -- USD, BTC, ETH, etc
    available DECIMAL(20,8) DEFAULT 0,
    locked DECIMAL(20,8) DEFAULT 0, -- En órdenes activas
    total DECIMAL(20,8) GENERATED ALWAYS AS (available + locked) STORED,
    updated_at TIMESTAMPTZ DEFAULT NOW(),
    
    UNIQUE(user_id, asset)
);
```

---

## ⚙️ Optimizaciones de Performance

### 1. Connection Pooling

```rust
// PostgreSQL Pool
let pool = PgPoolOptions::new()
    .max_connections(50)  // Pool de 50 conexiones
    .acquire_timeout(Duration::from_secs(3))
    .connect(&database_url)
    .await?;

// Redis Pool
let redis = redis::Client::open(redis_url)?
    .get_tokio_connection_manager()
    .await?;
```

### 2. Async All The Way

```rust
// MALO (bloquea el thread):
fn get_user(id: Uuid) -> User {
    db.query("SELECT * FROM users WHERE id = ?", id)  // ❌ Bloquea
}

// BUENO (non-blocking):
async fn get_user(id: Uuid) -> User {
    sqlx::query_as("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await?  // ✅ Otros requests pueden procesarse mientras espera
}
```

### 3. Zero-Copy Serialization

```rust
// serde_json es extremadamente eficiente
let order = Order { ... };
let json = serde_json::to_string(&order)?;  // <100ns

// WebSocket broadcast sin copiar data innecesariamente
ws_sender.send(Message::Text(json)).await?;
```

### 4. BTreeMap para Order Book

```rust
// O(log n) para insertar/eliminar
// O(1) para acceder a mejor precio (first/last)

bids: BTreeMap<Decimal, Vec<Order>>
     ^^^^^^^  Mantiene keys ordenadas automáticamente
     
// Mejor bid (precio más alto)
let best_bid = bids.keys().next_back()?;  // O(1)

// Mejor ask (precio más bajo)
let best_ask = asks.keys().next()?;  // O(1)
```

---

## 🔐 Security Considerations

### 1. JWT Authentication

```rust
// Login retorna JWT
let token = create_token(user_id, secret)?;

// Cada request incluye: Authorization: Bearer <token>

// Middleware extrae y valida
let claims = verify_token(token, secret)?;
let user_id = claims.sub;
```

### 2. SQL Injection Prevention

```rust
// ❌ VULNERABLE:
let query = format!("SELECT * FROM users WHERE email = '{}'", email);
db.query(query)  // SQL injection!

// ✅ SEGURO (sqlx con prepared statements):
sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
    .bind(email)  // Automáticamente escapado
    .fetch_one(&pool)
    .await?
```

### 3. Rate Limiting

```rust
use governor::RateLimiter;

// 100 requests/segundo por IP
let limiter = RateLimiter::direct(Quota::per_second(100));

// En middleware
if limiter.check().is_err() {
    return StatusCode::TOO_MANY_REQUESTS;
}
```

### 4. Input Validation

```rust
// Validar rangos
if order.quantity < MIN_ORDER_SIZE || order.quantity > MAX_ORDER_SIZE {
    return Err("Invalid order size");
}

// Validar balance
let available_balance = get_balance(user_id, "USD").await?;
let required = order.price * order.quantity;
if available_balance < required {
    return Err("Insufficient balance");
}
```

---

## 📈 Scaling Strategy

### Horizontal Scaling

```
          Load Balancer (nginx)
                 │
    ┌────────────┼────────────┐
    │            │            │
API Server 1  API Server 2  API Server 3
    │            │            │
    └────────────┴────────────┘
                 │
         Shared State (Redis)
                 │
         PostgreSQL (Primary)
                 │
    ┌────────────┴────────────┐
Replica 1              Replica 2
```

### Separation of Concerns

```
Service 1: API (Orders, Auth)
Service 2: Matching Engine (Critical path)
Service 3: Market Data (WebSocket broadcast)
Service 4: Analytics (Non-critical)

Communication: Redis Pub/Sub
```

---

## 🚀 Deployment

### Docker Compose (Development)

```yaml
version: '3.8'

services:
  postgres:
    image: postgres:16
    environment:
      POSTGRES_DB: hft_trading
      POSTGRES_USER: trading_user
      POSTGRES_PASSWORD: password
    ports:
      - "5432:5432"

  redis:
    image: redis:7
    ports:
      - "6379:6379"

  backend:
    build: ./backend
    ports:
      - "8080:8080"
    depends_on:
      - postgres
      - redis

  frontend:
    build: ./frontend
    ports:
      - "3000:3000"
    depends_on:
      - backend
```

### Kubernetes (Production)

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: trading-backend
spec:
  replicas: 3
  selector:
    matchLabels:
      app: trading-backend
  template:
    spec:
      containers:
      - name: backend
        image: trading-backend:latest
        resources:
          requests:
            memory: "256Mi"
            cpu: "500m"
          limits:
            memory: "512Mi"
            cpu: "1000m"
```

---

## 🎓 Recursos Técnicos

**Rust Performance:**
- [Jon Gjengset - Decrusting Tokio](https://www.youtube.com/watch?v=o2ob8zkeq2s)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)

**System Design:**
- [Designing Data-Intensive Applications](https://dataintensive.net/)
- [System Design Primer](https://github.com/donnemartin/system-design-primer)

**Trading Systems:**
- [Jane Street Tech Talks](https://blog.janestreet.com/category/ocaml/)
- [Citadel Securities Engineering Blog](https://www.citadelsecurities.com/careers/engineering/)

---

**Última actualización:** Mayo 2026  
**Mantenido por:** Brahams
