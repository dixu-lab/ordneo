use std::cmp::PartialEq;

use crate::timestamps::Timestamp;

// Order
// │
// ├── order_id
// ├── client_order_id
// ├── sequence_number
// │
// ├── side
// │   ├── Buy
// │   └── Sell
// │
// ├── OrderType
// │   ├── Limit
// │   ├── Market
// │   ├── StopMarket
// │   ├── StopLimit
// │   ├── TrailingStop
// │   └── Pegged
// │
// ├── time_in_force
// │   ├── GTC
// │   ├── IOC
// │   ├── FOK
// │   └── GTD
// │
// ├── ExecutionInstructions
// │   ├── PostOnly t/f
// │   ├── ReduceOnly t/f
// │   └── SelfTradePrevention
// │         ├── STPPolicy
// │         ├── CancelMaker
// │         ├──    CancelTaker
// │         └──   CancelBoth
// ├── price
// ├── OriginalQuantity
// └── RemainingQuantity
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Price(u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrderId(u64);
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ClientOrderId(String);
#[derive(	Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SequenceNumber(u64);
impl SequenceNumber {
    pub fn new(n: u64) -> Self { SequenceNumber(n) }
    pub fn next(&self) -> u64 { self.0 + 1 }

}
#[derive(	Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Quantity(u64);
impl Quantity {
    pub fn zero() -> Self {
        Self(0)
    }

    pub fn new(value: u64) -> Self {
        Self(value)
    }
    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).map(Self)
    }
}
impl Price {
    pub fn zero() -> Self {
        Self(0)
    }

    pub fn new(value: u64) -> Self {
        Self(value)
    }
    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).map(Self)
    }
    pub fn checked_div(self, other: u64) -> Option<Self> {
        self.0.checked_div(other).map(Self)
    }
}
impl std::iter::Sum for Quantity {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        Quantity(iter.map(|q| q.0).sum())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side{
       Buy,Sell
 }



impl Side {
     pub fn is_buy(&self)->bool{
         matches!(self, Side::Buy)
     }
    pub fn is_sell(&self)->bool{
        matches!(self, Side::Sell)
    }
    pub fn opposite(&self) ->Self{
        match self {
            Side::Buy => Side::Sell,
            Side::Sell => Side::Buy,
        }
    }
}

#[derive(	Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OrderType{

     Limit,
    Market,
    StopMarket,
    StopLimit,
    TrailingStop,
    Pegged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct  ExecutionInstruction{

    pub post_only: bool,
    pub reduce_only: bool,
    pub self_trade_prevention: Option<STPPolicy>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum STPPolicy {
    CancelMaker,
    CancelTaker,
    CancelBoth,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimeInForce{
        GTC,
        IOC,
        FOK,
        GTD
}

#[derive(Debug, Clone)]
pub struct Order{
    pub order_id:OrderId,
    pub client_order_id:ClientOrderId,
    pub sequence_number:SequenceNumber,
    pub price:Option<Price>,
    pub original_quantity: Quantity,
    pub remaining_quantity: Quantity,
    pub side:Side,
    pub order_type:OrderType,
    pub time_in_force:TimeInForce,
    pub  expires_at :Option<Timestamp> ,
    pub execution_instruction:ExecutionInstruction,
}