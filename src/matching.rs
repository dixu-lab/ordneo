// MatchingEngine
//
// ├── DATA
// │   │
// │   ├── order_book: OrderBook
// │   │   └── Maintains bids and asks
// │   │
// │   ├── order_store: OrderStore
// │   │   └── Stores currently active orders
// │   │
// │   ├── sequence_number: SequenceNumber
// │   │   └── Generates order priority
// │   │
// │   ├── event_sequence: EventSequence
// │   │   └── Generates event ordering
// │   │
// │   ├── event_id: EventId
// │   │   └── Generates unique event identifiers
// │   │
// │   ├── trade_id: TradeId
// │   │   └── Generates unique trade identifiers
// │   │
// │   └── event_buffer: EventBuffer
// │       └── Stores generated events
// │
// ├── CONSTRUCTION
// │   │
// │   └── new()
// │       └── Initialize components and counters
// │
// ├── IDENTIFIER MANAGEMENT
// │   │
// │   ├── next_sequence_number()
// │   │   └── Generate order priority sequence
// │   │
// │   ├── next_event_id()
// │   │   └── Generate unique event ID
// │   │
// │   ├── next_event_sequence()
// │   │   └── Generate event sequence
// │   │
// │   ├── next_trade_id()
// │   │   └── Generate unique trade ID
// │   │
// │   └── create_event_metadata()
// │       └── Create metadata for a new event
// │
// ├── ORDER LIFECYCLE
// │   │
// │   ├── submit_order()
// │   │   ├── Validate incoming order
// │   │   ├── Assign sequence number
// │   │   ├── Emit OrderAccepted
// │   │   ├── Match against opposing orders
// │   │   └── Handle remaining quantity
// │   │
// │   ├── validate_order()
// │   │   ├── Validate quantity
// │   │   ├── Validate price
// │   │   ├── Validate order type
// │   │   ├── Validate time-in-force
// │   │   └── Validate execution instructions
// │   │
// │   ├── cancel_order()
// │   │   ├── Find order
// │   │   ├── Remove from OrderBook
// │   │   ├── Remove from OrderStore
// │   │   └── Emit OrderCancelled
// │   │
// │   └── modify_order()
// │       ├── Find existing order
// │       ├── Cancel existing order
// │       └── Submit replacement order
// │
// ├── MATCHING
// │   │
// │   ├── match_order()
// │   │   ├── Find best opposing price
// │   │   ├── Check price crossing
// │   │   ├── Get maker order ID
// │   │   ├── Retrieve maker order
// │   │   ├── Calculate executable quantity
// │   │   ├── Execute trade
// │   │   └── Repeat while matching is possible
// │   │
// │   ├── can_match()
// │   │   └── Determine whether taker can execute
// │   │
// │   ├── execute_trade()
// │   │   ├── Determine execution price
// │   │   ├── Determine execution quantity
// │   │   ├── Update maker quantity
// │   │   ├── Update taker quantity
// │   │   ├── Generate TradeId
// │   │   └── Emit TradeExecuted
// │   │
// │   ├── process_partial_fill()
// │   │   ├── Update remaining quantity
// │   │   ├── Update cumulative filled quantity
// │   │   ├── Update cumulative execution value
// │   │   └── Emit OrderPartiallyFilled
// │   │
// │   └── process_full_fill()
// │       ├── Remove maker from OrderBook
// │       ├── Remove maker from OrderStore
// │       └── Emit OrderFilled
// │
// ├── BOOK MANAGEMENT
// │   │
// │   ├── rest_order()
// │   │   ├── Check whether order can rest
// │   │   ├── Insert into OrderStore
// │   │   └── Insert into OrderBook
// │   │
// │   ├── remove_from_book()
// │   │   └── Remove order ID from its price level
// │   │
// │   └── update_book_quantity()
// │       └── Update aggregate quantity at price level
// │
// ├── STORE MANAGEMENT
// │   │
// │   ├── insert_order()
// │   ├── update_order()
// │   └── remove_order()
// │
// ├── EVENT MANAGEMENT
// │   │
// │   ├── emit_order_accepted()
// │   ├── emit_order_rejected()
// │   ├── emit_order_cancelled()
// │   ├── emit_order_expired()
// │   ├── emit_trade()
// │   ├── emit_partial_fill()
// │   └── emit_full_fill()
// │
// └── ACCESSORS
//     │
//     ├── order_book()
//     ├── order_store()       // Optional read-only accessor
//     ├── event_buffer()
//     └── drain_events()

use thiserror::Error;
use crate::events::{EventBuffer, EventId, EventSequence, TradeId};
use crate::order::{ SequenceNumber};
use crate::order_book::{OrderBook, OrderBookError};
use crate::order_store::{OrderStore, OrderStoreError};

pub struct MatchingEngine{
    pub order_book: OrderBook,
    pub order_store: OrderStore,
    pub sequence_number: SequenceNumber,
    pub event_id: EventId,
    pub trade_id: TradeId,
    pub event_buffer: EventBuffer,
    pub event_sequence: EventSequence,
}

#[derive(Debug,Error)]
pub enum  MatchingEngineError{
   #[error(transparent)]
   OrderStoreError(#[from] OrderStoreError),
    #[error(transparent)]
    OrderBookError(#[from] OrderBookError),
}
impl MatchingEngine{
    pub fn new()->Self  {
        Self{
            order_book: OrderBook::new(),
            order_store: OrderStore::new(),
            sequence_number: SequenceNumber::new(0),
            event_id: EventId::new(0),
            trade_id: TradeId::new(0),
            event_sequence: EventSequence::new(0),
            event_buffer: EventBuffer::new(),
        }
    }

   

}