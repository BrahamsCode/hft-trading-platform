# 🚀 Quick Start - 15 Minutos para Correr el Sistema

## ✅ Pre-requisitos

```bash
# Verificar instalaciones
rustc --version  # Debe mostrar 1.75+
node --version   # Debe mostrar 18+
psql --version   # PostgreSQL 14+
redis-cli ping   # Debe responder PONG
```

Si falta algo:
```bash
# Rust
winget install rustlang.rustup

# Node.js
winget install OpenJS.NodeJS.LTS

# PostgreSQL
winget install PostgreSQL.PostgreSQL

# Redis (Windows con WSL o Docker)
docker run -d -p 6379:6379 redis:7
```

---

## 🎯 Setup Rápido (15 min)

### Paso 1: Clonar y Configurar (2 min)

```bash
cd C:/Users/Brahams/hft-trading-platform

# Backend
cd backend
cp .env.example .env

# Editar .env (cambiar credenciales si es necesario)
notepad .env
```

**.env mínimo:**
```env
DATABASE_URL=postgresql://postgres:password@localhost:5432/hft_trading
REDIS_URL=redis://localhost:6379
JWT_SECRET=mi_secreto_super_seguro_123
HOST=127.0.0.1
PORT=8080
CORS_ORIGIN=http://localhost:3000
```

### Paso 2: Base de Datos (3 min)

```bash
# Crear database
psql -U postgres -c "CREATE DATABASE hft_trading;"

# Verificar
psql -U postgres -d hft_trading -c "\dt"
```

### Paso 3: Backend (5 min)

```bash
cd backend

# Compilar (primera vez tarda ~3-5 min)
cargo build --release

# Ejecutar
cargo run --release

# Deberías ver:
# 🚀 Iniciando HFT Trading Platform...
# ✅ Configuración cargada
# ✅ Conectado a PostgreSQL
# ✅ Conectado a Redis
# ✅ Matching engine inicializado
# 🌐 Servidor escuchando en http://127.0.0.1:8080
```

### Paso 4: Probar Backend (1 min)

En otra terminal:

```bash
# Health check
curl http://localhost:8080/health
# Respuesta: OK

# Registrar usuario
curl -X POST http://localhost:8080/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email":"test@example.com","password":"password123"}'

# Respuesta:
# {
#   "token": "eyJ0eXAiOiJKV1QiLCJhbGc...",
#   "user": {
#     "id": "550e8400-...",
#     "email": "test@example.com",
#     "created_at": "2026-05-09T..."
#   }
# }

# Copiar el token para siguientes requests
```

### Paso 5: Frontend - Next.js (4 min)

```bash
cd ../frontend

# Instalar dependencias
npm install

# Crear .env.local
echo "NEXT_PUBLIC_API_URL=http://localhost:8080" > .env.local
echo "NEXT_PUBLIC_WS_URL=ws://localhost:8080/ws" >> .env.local

# Desarrollo
npm run dev

# Deberías ver:
# ▲ Next.js 14.2.0
# - Local:        http://localhost:3000
# - Network:      http://192.168.1.x:3000
# ✓ Ready in 2.3s
```

### Paso 6: Abrir Browser

```
http://localhost:3000
```

¡Listo! Deberías ver el trading terminal.

---

## 🧪 Testing del Sistema

### Test 1: Crear Orden

```bash
# Guardar token del registro
TOKEN="eyJ0eXAiOiJKV1QiLCJhbGc..."

# Crear orden de compra
curl -X POST http://localhost:8080/api/orders \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{
    "symbol": "BTC/USD",
    "side": "Buy",
    "order_type": "Limit",
    "price": 50000,
    "quantity": 1.5
  }'
```

### Test 2: Ver Order Book

```bash
curl http://localhost:8080/api/market/orderbook/BTC/USD
```

### Test 3: Market Ticker

```bash
curl http://localhost:8080/api/market/ticker/BTC/USD
```

### Test 4: WebSocket (Frontend)

Abrir Developer Tools → Console:

```javascript
const ws = new WebSocket('ws://localhost:8080/ws');

ws.onmessage = (event) => {
  console.log('Evento:', JSON.parse(event.data));
};

ws.onopen = () => {
  console.log('✅ WebSocket conectado');
};
```

---

## 🐛 Troubleshooting

### Backend no inicia

**Error: "could not connect to database"**
```bash
# Verificar PostgreSQL
pg_isready

# Si no está corriendo
net start postgresql-x64-16  # Windows
# o
sudo service postgresql start  # Linux
```

**Error: "could not connect to Redis"**
```bash
# Verificar Redis
redis-cli ping

# Si no responde, iniciar
docker start redis  # Si usas Docker
# o
redis-server  # Si instalaste nativo
```

**Error: "JWT_SECRET not found"**
```bash
# Verificar .env
cat backend/.env

# Debe tener:
# JWT_SECRET=algo_aqui
```

### Frontend no compila

**Error: "Cannot find module 'next'"**
```bash
cd frontend
rm -rf node_modules package-lock.json
npm install
```

**Error: "NEXT_PUBLIC_API_URL is not defined"**
```bash
# Verificar .env.local
cat frontend/.env.local

# Debe existir con:
# NEXT_PUBLIC_API_URL=http://localhost:8080
# NEXT_PUBLIC_WS_URL=ws://localhost:8080/ws
```

### Rust compilation errors

**Error: "linking with cc failed"**
```bash
# Windows: instalar Visual Studio Build Tools
# https://visualstudio.microsoft.com/downloads/

# O usar rustup default
rustup default stable
```

**Error: "sqlx offline mode"**
```bash
# sqlx necesita compilar queries, temporalmente deshabilitar
# En Cargo.toml, comentar features de sqlx temporalmente
```

---

## 📊 Estado del Sistema

### Verificar todo está corriendo

```bash
# PostgreSQL
psql -U postgres -c "SELECT version();"

# Redis
redis-cli ping

# Backend
curl http://localhost:8080/health

# Frontend
curl http://localhost:3000
```

### Logs

```bash
# Backend logs
cd backend
cargo run --release 2>&1 | tee backend.log

# Frontend logs
cd frontend
npm run dev 2>&1 | tee frontend.log
```

---

## 🎉 Siguiente Paso

Una vez todo corriendo:

1. **Explorar el código:** Lee `backend/src/matching_engine/mod.rs`
2. **Hacer cambios:** Modifica la dificultad del matching
3. **Crear features:** Agrega stop-loss orders
4. **Optimizar:** Profile con `cargo flamegraph`

---

**¿Problemas?** Abre un issue o contacta.
