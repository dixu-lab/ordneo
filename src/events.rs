// events.rs
//
// ├── EVENT IDENTIFIERS
// │   │
// │   ├── EventId
// │   │   └── Unique identifier for every emitted event
// │   │
// │   ├── EventSequence
// │   │   └── Monotonically increasing event sequence
// │   │
// │   └── EventTimestamp
// │       └── Timestamp when the event was generated
// │
// ├── EVENT METADATA
// │   │
// │   └── EventMetadata
// │       ├── event_id: EventId
// │       ├── sequence: EventSequence
// │       └── timestamp: EventTimestamp
// │
// ├── ORDER EVENTS
// │   │
// │   ├── OrderAccepted
// │   │   ├── order_id
// │   │   ├── side
// │   │   ├── order_type
// │   │   ├── price
// │   │   └── quantity
// │   │
// │   ├── OrderRejected
// │   │   ├── order_id
// │   │   └── rejection_reason
// │   │
// │   ├── OrderCancelled
// │   │   ├── order_id
// │   │   ├── remaining_quantity
// │   │   └── cancellation_reason
// │   │
// │   └── OrderExpired
// │       ├── order_id
// │       └── remaining_quantity
// │
// ├── EXECUTION EVENTS
// │   │
// │   ├── TradeExecuted
// │   │   ├── trade_id
// │   │   ├── maker_order_id
// │   │   ├── taker_order_id
// │   │   ├── execution_price
// │   │   ├── execution_quantity
// │   │   └── execution_timestamp
// │   │
// │   ├── OrderPartiallyFilled
// │   │   ├── order_id
// │   │   ├── filled_quantity
// │   │   ├── remaining_quantity
// │   │   └── average_execution_price
// │   │
// │   └── OrderFilled
// │       ├── order_id
// │       ├── filled_quantity
// │       └── average_execution_price
// │
// ├── EVENT ENUM
// │   │
// │   └── EngineEvent
// │       ├── OrderAccepted(OrderAccepted)
// │       ├── OrderRejected(OrderRejected)
// │       ├── OrderCancelled(OrderCancelled)
// │       ├── OrderExpired(OrderExpired)
// │       ├── TradeExecuted(TradeExecuted)
// │       ├── OrderPartiallyFilled(OrderPartiallyFilled)
// │       └── OrderFilled(OrderFilled)
// │
// └── EVENT COLLECTION
//     │
//     └── EventBuffer
//         ├── events: Vec<EngineEvent>
//         ├── new()
//         ├── push()
//         ├── drain()
//         ├── len()
//         ├── is_empty()
//         └── clear()
//


use crate::order::{OrderId, OrderType, Price, Quantity, Side};
use crate::timestamps::Timestamp;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventId(u64);

impl EventId {
    pub fn new(p0: i32) -> EventId {
        EventId(p0 as u64)
    }
    pub fn next(&self) -> i32 { self.0 as i32 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventSequence(u64);

impl EventSequence {
    pub fn new(p0: i32) ->EventSequence { 
        EventSequence(p0 as u64)
    }
    pub fn next(&self) -> i32 { self.0 as i32 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TradeId(u64);

impl TradeId {
    pub fn new(p0: i32) -> TradeId {
        TradeId(p0 as u64)
    }
    pub fn next(&self) -> i32 { self.0 as i32 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventMetadata {
  pub  event_id: EventId,
  pub  event_sequence: EventSequence,
  pub  event_timestamp:Timestamp,

}

// /// ORDER EVENTS

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderAccepted{
    pub metadata: EventMetadata,
    pub order_id:OrderId,
    pub side:Side,
    pub order_type:OrderType,
    pub price:Option<Price>,
    pub quantity:Quantity,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectionReason {
    InvalidPrice,
    InvalidQuantity,
    InvalidOrderType,
    InsufficientFunds,
    PostOnlyWouldTakeLiquidity,
    RiskLimitExceeded,
    UnsupportedTimeInForce,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancellationReason {
    UserRequested,
    ImmediateOrCancel,
    FillOrKillUnfilled,
    SelfTradePrevention,
    RiskManagement,
    SystemCancelled,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderRejected{
    pub metadata: EventMetadata,
   pub order_id:OrderId,
   pub rejection_reason:RejectionReason,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderCancelled{
    pub metadata: EventMetadata,
   pub order_id: OrderId,
   pub remaining_quantity:Quantity,
   pub cancellation_reason:CancellationReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderExpired{
    pub metadata: EventMetadata,
   pub order_id: OrderId,
   pub remaining_quantity:Quantity,
}

// //// EXECUTION EVENTS   //// ///


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TradeExecuted{
    pub metadata: EventMetadata,
   pub trade_id:TradeId,
   pub maker_order_id:OrderId,
   pub taker_order_id:OrderId,
   pub execution_price:Price,
   pub execution_quantity:Quantity,
   pub execution_timestamp:Timestamp,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderPartiallyFilled{
    pub metadata: EventMetadata,
   pub order_id:OrderId,
   pub filled_quantity:Quantity,
   pub remaining_quantity:Quantity,
   pub average_execution_price :Price,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderFilled {
    pub metadata: EventMetadata,
   pub order_id:OrderId,
   pub filled_quantity:Quantity,
   pub average_execution_price:Price,
}

//  /// // // /   EVENT ENUM    ////
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub  enum EngineEvent {
    OrderAccepted(OrderAccepted),
    OrderRejected(OrderRejected),
    OrderCancelled(OrderCancelled),
    OrderExpired(OrderExpired),
    TradeExecuted(TradeExecuted),
    OrderPartiallyFilled(OrderPartiallyFilled),
    OrderFilled(OrderFilled),
}

#[derive(Debug, Clone, PartialEq, Eq,Default)]
pub struct EventBuffer{
     events: Vec<EngineEvent>
}
impl EventBuffer {
    pub fn new()->Self{
        Self{
            events:Vec::new()
        }
    }
    pub fn push(&mut self,engine_event: EngineEvent){
        self.events.push(engine_event);
    }
    pub fn len(&self)->usize{
        self.events.len()
    }
    pub fn  is_empty(&self)->bool{
        self.events.is_empty()
    }
    pub fn clear(&mut self){
        self.events.clear()
    }
    pub fn drain(&mut self) -> Vec<EngineEvent> {
        std::mem::take(&mut self.events)
    }
}