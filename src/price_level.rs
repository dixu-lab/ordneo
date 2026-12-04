//
// PriceLevel
// │
// ├── DATA
// │   │
// │   ├── orders
// │   │     └── VecDeque<OrderId>
// │   │           ├── OrderId 1
// │   │           ├── OrderId 2
// │   │           └── OrderId 3
// │   │
// │   └── total_quantity
// │         └── Quantity
// │
// │
// ├── CONSTRUCTION
// │   │
// │   └── new()
// │         └── Creates an empty price level
// │
// │
// ├── ORDER INSERTION
// │   │
// │   └── add_order()
// │         ├── Append OrderId to back of queue
// │         └── Increase total_quantity
// │
// │
// ├── ORDER ACCESS
// │   │
// │   ├── front()
// │   │     └── Get oldest OrderId
// │   │
// │   ├── back()
// │   │     └── Get newest OrderId
// │   │
// │   └── iter()
// │         └── Iterate through orders in FIFO order
// │
// │
// ├── ORDER REMOVAL
// │   │
// │   ├── pop_front()
// │   │     ├── Remove oldest OrderId
// │   │     └── Update total_quantity
// │   │
// │   ├── remove_order()
// │   │     ├── Remove a specific OrderId
// │   │     └── Update total_quantity
// │   │
// │   └── is_empty()
// │         └── Check whether the queue is empty
// │
// │
// ├── QUANTITY MANAGEMENT
// │   │
// │   ├── add_quantity()
// │   │     └── Increase aggregate quantity
// │   │
// │   ├── reduce_quantity()
// │   │     └── Decrease aggregate quantity after execution
// │   │
// │   └── total_quantity()
// │         └── Return aggregate quantity
// │
// │
// └── INFORMATION
// │
// ├── len()
// │     └── Number of resting orders
// │
// └── is_empty()
// │     └── Whether this level has orders
// │
use thiserror::Error;
use std::collections::VecDeque;

use crate::order::{OrderId, Quantity};
use crate::price_level::PriceLevelError::*;

#[derive(Debug)]
pub struct PriceLevel{
    pub orders:VecDeque<OrderId>,
    pub total_quantity:Quantity,

}
#[derive(Debug, Error)]
pub enum PriceLevelError {
    #[error("Quantity overflow")]
    QuantityOverflow,
    #[error("Quantity underflow")]
    QuantityUnderflow,
    #[error("Quantity is zero")]
    ZeroQuantity,
    #[error("Order not found")]
    OrderNotFound,
}


impl PriceLevel{
    pub fn new()->Self{
        Self {
            orders:VecDeque::new(),
            total_quantity:Quantity::zero(),
        }
    }

   // //    ORDER INSERTION     //  //
    pub fn add_order(&mut self,
                     quantity: Quantity,
                     order_id: OrderId
    )->Result<(),PriceLevelError>{
       let new_total_quantity
           = self
                .total_quantity
                .checked_add(quantity)
                .ok_or(QuantityOverflow)?;

        self.orders.push_back(order_id);

        self.total_quantity = new_total_quantity;
       Ok(())
    }

   // //   ORDER ACCESS    //  //
    pub fn front(&self)
               ->Option<&OrderId>
    {
            self.orders.front()
    }

    pub fn back(&self)
                 ->Option<&OrderId>
    {
        self.orders.back()
    }
    pub fn iter(&self)
                ->
                impl Iterator<Item = &OrderId>
    {
        self.orders.iter()
    }
    // pub fn iter_mut(&mut self)
    //             ->
    //             impl Iterator<Item = &mut OrderId>
    // {
    //     self.orders.iter_mut()
    // }


    // //  ORDER REMOVAL //  //
    pub fn pop_front(&mut self,quantity: Quantity)
        ->Result<Option<OrderId>,PriceLevelError>
    {
        if self.orders.is_empty(){
             return Ok(None);
        }
        let new_quantity =
             self
            .total_quantity
            .checked_sub(quantity)
            .ok_or(QuantityUnderflow);

        self.total_quantity = new_quantity?;

        Ok(self.orders.pop_front())

    }

    pub fn remove_order(
        &mut self,
        order_id: OrderId,
        quantity: Quantity
    )
        -> Result<OrderId,PriceLevelError>
    {
        let index = self
                            .orders
                            .iter()
                            .position(
                                |&id| id == order_id
                            ).ok_or(
                                    OrderNotFound
                                )? ;

        let new_quantity = self
                                    .total_quantity
                                    .checked_sub(quantity)
                                    .ok_or(QuantityUnderflow)?;

        self.total_quantity =new_quantity ;
        match self.orders.remove(index){
            Some(ord_id)=>{
                Ok(ord_id)
            },
            None=>{
                Err(OrderNotFound)
            }
        }
    }


   //  // QUANTITY MANAGEMENT  // //

    pub fn add_quantity(
        &mut self,
        quantity: Quantity
    ) -> Result<(), PriceLevelError>{
        let new_total = self.total_quantity
            .checked_add(quantity)
            .ok_or(QuantityOverflow)?;

        self.total_quantity = new_total;
        Ok(())
   }
    pub fn reduce_quantity(
        &mut self,
        quantity: Quantity
    ) -> Result<(), PriceLevelError>{

        let new_total = self.total_quantity
            .checked_sub(quantity)
            .ok_or(QuantityUnderflow)?;

        self.total_quantity = new_total;
        Ok(())
    }

    pub fn total_quantity(&self)->Quantity{
        self.total_quantity
    }

   ///// /////   INFORMATION   ///// /////

    pub fn len(&self) -> usize {
        self.orders.len()
    }
    pub fn is_empty(&self) -> bool {
        self.orders.is_empty()
    }

}