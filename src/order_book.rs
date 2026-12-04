// OrderBook
//
// ├── DATA
// │   ├── bids: BookSide
// │   └── asks: BookSide
// │
// ├── CONSTRUCTION
// │   └── new()
// │       └── Initialize Buy and Sell BookSide
// │
// ├── ORDER OPERATIONS
// │   ├── add_order()
// │   │   └── Route order to the correct BookSide
// │   │
// │   └── remove_order()
// │       └── Route removal to the correct BookSide
// │
// ├── PRICE INFORMATION
// │   ├── best_bid()
// │   ├── best_ask()
// │   ├── spread()
// │   └── mid_price()
// │
// ├── QUANTITY INFORMATION
// │   ├── total_bid_quantity()
// │   └── total_ask_quantity()
// │
// ├── ACCESSORS
// │   ├── bids()
// │   └── asks()
// │         └──return book side
// │
// └── INFORMATION
// │    ├── is_empty()
// │    ├── len()
// │    └── clear()
// │

use crate::book_side::{BookSide, BookSideError};
use crate::order::{ OrderId, Price, Quantity, Side};
use thiserror::Error;
#[derive(Debug)]
pub struct OrderBook{
    bids:BookSide,
    asks:BookSide,
}
#[derive(Debug, Error)]
pub enum OrderBookError {
    #[error(transparent)]
    BookSide(#[from] BookSideError),

}



impl OrderBook {
    pub fn new()->Self{
        Self{
            bids:BookSide::new(Side::Buy),
            asks:BookSide::new(Side::Sell)
        }
    }

    // // ORDER OPERATIONS /// //
    pub fn add_order(&mut self,
                     price: Price,
                     remaining_quantity:Quantity,
                     side: Side,
                     order_id: OrderId
    )->Result<(),OrderBookError>
    {
        match side {
            Side::Buy=>{
                self.bids.add_order(price,order_id,remaining_quantity)?;
            }
            Side::Sell=>{
                self.asks.add_order(price,order_id,remaining_quantity)?;
            }
        }
        Ok(())
    }

    pub fn remove_order(&mut self,
                     price: Price,
                     remaining_quantity:Quantity,
                     side: Side,
                     order_id: OrderId
    )->Result<(),OrderBookError>
    {
        match side {
            Side::Buy=>{
                self.bids.remove_order(price,remaining_quantity,order_id)?;
            }
            Side::Sell=>{
                self.asks.remove_order(price,remaining_quantity,order_id)?;
            }
        }
        Ok(())
    }

    // /// /////   PRICE INFORMATION / // /////

    pub fn best_bid(&self)->Option<&Price>{
        self.bids.best_price()
    }
    pub fn best_ask(&self)->Option<&Price>{
        self.asks.best_price()
    }
    pub fn spread(&self) -> Option<Price> {

        let ask = self.asks.best_price()?;
        let bid = self.bids.best_price()?;

        ask.checked_sub(*bid)
    }
    pub fn mid_price(&self) -> Option<Price> {

        let ask = self.asks.best_price()?;
        let bid = self.bids.best_price()?;

        bid.checked_add(ask.checked_sub(*bid)?.checked_div(2)?)
    }
    //// / /////   QUANTITY INFORMATION  ///// / //////

    pub fn total_bid_quantity(&self)->Option<Quantity>{
        self.bids.total_quantity()
    }
    pub fn bid_quantity_at_price(&self,price: Price)->Option<Quantity>{
        self.bids.quantity_at_price(price)
    }
    pub fn total_ask_quantity(&self) -> Option<Quantity> {
        self.asks.total_quantity()
    }
    pub fn ask_quantity_at_price(&self, price: Price) -> Option<Quantity> {
        self.asks.quantity_at_price(price)
    }

    // /// ///  ACCESSORS  &  INFORMATION  /// ////

    pub fn bids(&self) -> &BookSide {
        &self.bids
    }

    pub fn asks(&self) -> &BookSide {
        &self.asks
    }

    pub fn asks_is_empty(&self)->bool{
        self.asks.is_empty()
    }
    pub fn bids_is_empty(&self)->bool{
        self.bids.is_empty()
    }
    pub fn is_empty(&self)->bool{
        self.asks.is_empty() && self.bids.is_empty()
    }
    pub fn asks_len(&self)->usize{
        self.asks.len()
    }
    pub fn bids_len(&self)->usize{
        self.bids.len()
    }
    pub fn len(&self) -> usize {
        self.asks.len() + self.bids.len()
    }
    pub fn clear_asks(&mut self){
        self.asks.clear();
    }
    pub fn clear_bids(&mut self){
        self.bids.clear();
    }
    pub fn clear(&mut self){
        self.asks.clear();
        self.bids.clear();
    }
}