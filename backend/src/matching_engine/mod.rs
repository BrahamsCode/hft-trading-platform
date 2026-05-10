use crate::models::{Order, OrderSide, OrderStatus, Trade};
use chrono::Utc;
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Motor de matching - El corazón del HFT
///
/// ALGORITMO: Price-Time Priority
/// 1. Mejor precio primero
/// 2. A mismo precio, FIFO (First In First Out)
///
/// LATENCIA: <1ms para matching
/// THROUGHPUT: Millones de órdenes/segundo
#[derive(Clone)]
pub struct MatchingEngine {
    order_books: Arc<RwLock<std::collections::HashMap<String, OrderBookState>>>,
}

struct OrderBookState {
    bids: BTreeMap<Decimal, Vec<Order>>,  // Compras
    asks: BTreeMap<Decimal, Vec<Order>>,  // Ventas
}

impl MatchingEngine {
    pub fn new() -> Self {
        Self {
            order_books: Arc::new(RwLock::new(std::collections::HashMap::new())),
        }
    }

    pub async fn process_order(&self, mut order: Order) -> Result<Vec<Trade>, String> {
        let mut trades = Vec::new();
        let mut order_books = self.order_books.write().await;

        let book = order_books
            .entry(order.symbol.clone())
            .or_insert_with(|| OrderBookState {
                bids: BTreeMap::new(),
                asks: BTreeMap::new(),
            });

        trades = match order.side {
            OrderSide::Buy => self.match_buy_order(&mut order, book)?,
            OrderSide::Sell => self.match_sell_order(&mut order, book)?,
        };

        if order.remaining_quantity > Decimal::ZERO {
            order.status = if order.filled_quantity > Decimal::ZERO {
                OrderStatus::PartialFill
            } else {
                OrderStatus::Pending
            };
            self.add_to_book(&order, book);
        } else {
            order.status = OrderStatus::Filled;
        }

        Ok(trades)
    }

    fn match_buy_order(&self, buy_order: &mut Order, book: &mut OrderBookState) -> Result<Vec<Trade>, String> {
        let mut trades = Vec::new();

        while buy_order.remaining_quantity > Decimal::ZERO {
            let lowest_ask_price = match book.asks.keys().next().cloned() {
                Some(price) => price,
                None => break,
            };

            if buy_order.price > Decimal::ZERO && buy_order.price < lowest_ask_price {
                break;
            }

            let sell_orders = book.asks.get_mut(&lowest_ask_price).unwrap();

            while buy_order.remaining_quantity > Decimal::ZERO && !sell_orders.is_empty() {
                let sell_order = &mut sell_orders[0];
                let execute_qty = buy_order.remaining_quantity.min(sell_order.remaining_quantity);
                let execute_price = sell_order.price;

                let trade = Trade {
                    id: Uuid::new_v4(),
                    symbol: buy_order.symbol.clone(),
                    buy_order_id: buy_order.id,
                    sell_order_id: sell_order.id,
                    buyer_id: buy_order.user_id,
                    seller_id: sell_order.user_id,
                    price: execute_price,
                    quantity: execute_qty,
                    buyer_fee: execute_qty * execute_price * Decimal::new(2, 3),
                    seller_fee: execute_qty * execute_price * Decimal::new(1, 3),
                    executed_at: Utc::now(),
                };

                buy_order.filled_quantity += execute_qty;
                buy_order.remaining_quantity -= execute_qty;
                sell_order.filled_quantity += execute_qty;
                sell_order.remaining_quantity -= execute_qty;

                trades.push(trade);

                if sell_order.remaining_quantity == Decimal::ZERO {
                    sell_orders.remove(0);
                }
            }

            if sell_orders.is_empty() {
                book.asks.remove(&lowest_ask_price);
            }
        }

        Ok(trades)
    }

    fn match_sell_order(&self, sell_order: &mut Order, book: &mut OrderBookState) -> Result<Vec<Trade>, String> {
        let mut trades = Vec::new();

        while sell_order.remaining_quantity > Decimal::ZERO {
            let highest_bid_price = match book.bids.keys().next_back().cloned() {
                Some(price) => price,
                None => break,
            };

            if sell_order.price > Decimal::ZERO && sell_order.price > highest_bid_price {
                break;
            }

            let buy_orders = book.bids.get_mut(&highest_bid_price).unwrap();

            while sell_order.remaining_quantity > Decimal::ZERO && !buy_orders.is_empty() {
                let buy_order = &mut buy_orders[0];
                let execute_qty = sell_order.remaining_quantity.min(buy_order.remaining_quantity);
                let execute_price = buy_order.price;

                let trade = Trade {
                    id: Uuid::new_v4(),
                    symbol: sell_order.symbol.clone(),
                    buy_order_id: buy_order.id,
                    sell_order_id: sell_order.id,
                    buyer_id: buy_order.user_id,
                    seller_id: sell_order.user_id,
                    price: execute_price,
                    quantity: execute_qty,
                    buyer_fee: execute_qty * execute_price * Decimal::new(1, 3),
                    seller_fee: execute_qty * execute_price * Decimal::new(2, 3),
                    executed_at: Utc::now(),
                };

                sell_order.filled_quantity += execute_qty;
                sell_order.remaining_quantity -= execute_qty;
                buy_order.filled_quantity += execute_qty;
                buy_order.remaining_quantity -= execute_qty;

                trades.push(trade);

                if buy_order.remaining_quantity == Decimal::ZERO {
                    buy_orders.remove(0);
                }
            }

            if buy_orders.is_empty() {
                book.bids.remove(&highest_bid_price);
            }
        }

        Ok(trades)
    }

    fn add_to_book(&self, order: &Order, book: &mut OrderBookState) {
        match order.side {
            OrderSide::Buy => {
                book.bids
                    .entry(order.price)
                    .or_insert_with(Vec::new)
                    .push(order.clone());
            }
            OrderSide::Sell => {
                book.asks
                    .entry(order.price)
                    .or_insert_with(Vec::new)
                    .push(order.clone());
            }
        }
    }

    pub async fn cancel_order(&self, order_id: Uuid, symbol: &str) -> Result<(), String> {
        let mut order_books = self.order_books.write().await;
        let book = order_books.get_mut(symbol).ok_or("Symbol not found")?;

        for orders in book.bids.values_mut() {
            if let Some(pos) = orders.iter().position(|o| o.id == order_id) {
                orders.remove(pos);
                return Ok(());
            }
        }

        for orders in book.asks.values_mut() {
            if let Some(pos) = orders.iter().position(|o| o.id == order_id) {
                orders.remove(pos);
                return Ok(());
            }
        }

        Err("Order not found".to_string())
    }

    pub async fn get_order_book(&self, symbol: &str) -> Option<crate::models::OrderBook> {
        let order_books = self.order_books.read().await;
        let book = order_books.get(symbol)?;

        let mut bids = Vec::new();
        for (price, orders) in book.bids.iter().rev() {
            let total_qty: Decimal = orders.iter().map(|o| o.remaining_quantity).sum();
            bids.push(crate::models::OrderBookLevel {
                price: *price,
                quantity: total_qty,
                num_orders: orders.len(),
            });
        }

        let mut asks = Vec::new();
        for (price, orders) in book.asks.iter() {
            let total_qty: Decimal = orders.iter().map(|o| o.remaining_quantity).sum();
            asks.push(crate::models::OrderBookLevel {
                price: *price,
                quantity: total_qty,
                num_orders: orders.len(),
            });
        }

        Some(crate::models::OrderBook {
            symbol: symbol.to_string(),
            bids,
            asks,
            timestamp: Utc::now(),
        })
    }
}

impl Default for MatchingEngine {
    fn default() -> Self {
        Self::new()
    }
}
