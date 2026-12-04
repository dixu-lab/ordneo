// BookSide
//
// ├── DATA
// │   │
// │   ├── side
// │   │     └── Side (Buy / Sell)
// │   │
// │   └── price_levels
// │         └── BTreeMap<Price, PriceLevel>
// │               ├── Price 100 → PriceLevel
// │               ├── Price 101 → PriceLevel
// │               └── Price 102 → PriceLevel
// │
//
// ├── CONSTRUCTION
// │   │
// │   └── new()
// │         ├── Accept a Side
// │         └── Create an empty BTreeMap
// │
//
// ├── PRICE LEVEL MANAGEMENT
// │   │
// │   ├── add_order()
// │   │     ├── Accept Price, OrderId and Quantity
// │   │     ├── Find the corresponding PriceLevel
// │   │     ├── Create PriceLevel if it doesn't exist
// │   │     └── Insert OrderId into PriceLevel
// │   │
// │   ├── remove_order()
// │   │     ├── Accept Price, OrderId and Quantity
// │   │     ├── Find the corresponding PriceLevel
// │   │     ├── Remove OrderId from PriceLevel
// │   │     └── Remove PriceLevel if it becomes empty
// │
// │
// ├── PRICE LEVEL ACCESS
// │   │
// │   └── get_price_level()
// │   │      ├── Accept a Price
// │   │      └── Return immutable reference to PriceLevel
// │   │
// │   ├── get_price_level_mut()
// │   │     ├── Accept a Price
// │   │     └── Return mutable reference to PriceLevel
// │   │
// │   ├── best_price()
// │   │     ├── For Buy: Return highest available price
// │   │     └── For Sell: Return lowest available price
// │   │
// │   ├── best_price_level()
// │   │     └── Return reference to best PriceLevel
// │   │
// │   └── worst_price()
// │         ├── For Buy: Return lowest available price
// │         └── For Sell: Return highest available price
// │
//
// ├── QUANTITY MANAGEMENT
// │   │
// │   ├── total_quantity()
// │   │     └── Return aggregate quantity across all price levels
// │   │
// │   └── quantity_at_price()
// │         ├── Accept a Price
// │         └── Return total quantity at that price
// │
//
// ├── ORDER BOOK TRAVERSAL
// │   │
// │   ├── iter()
// │   │     └── Iterate over price levels in ascending order
// │   │
// │   ├── best_to_worst()
// │   │     ├── Buy: Iterate in descending price order
// │   │     └── Sell: Iterate in ascending price order
// │   │
// │   └── worst_to_best()
// │         └── Iterate in the opposite priority order
// │
//
// └── INFORMATION
//     │
//     ├── len()
//     │     └── Number of price levels
//     │
//     ├── is_empty()
//     │     └── Whether there are any price levels
//     │
//     └── clear()
//           └── Remove all price levels


use std::collections::BTreeMap;
use std::collections::btree_map::{Entry, Iter};
use thiserror::Error;
use crate::order::{ OrderId, Price, Quantity, Side};
use crate::price_level::{PriceLevel, PriceLevelError};

#[derive(Debug,Error)]
pub enum BookSideError{
    #[error(transparent)]
    PriceLevel(#[from] PriceLevelError),
    #[error("Price level did not found")]
    PriceLevelNotFound,
    #[error("Quantity overflow")]
    QuantityError,
}

#[derive(Debug)]
pub struct BookSide{

    side:Side,
    price_levels:BTreeMap<Price,PriceLevel>,
}

#[derive(Debug)]
pub enum BookSideIter<'a> {
    Ascending(Iter<'a,Price,PriceLevel>),
    Descending(std::iter::Rev<Iter<'a,Price,PriceLevel>>),
}
impl<'a> Iterator for BookSideIter<'a> {
    type Item = (&'a Price, &'a PriceLevel);

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Ascending(iter) => iter.next(),
            Self::Descending(iter) => iter.next(),
        }
    }
}
impl BookSide{
    pub fn new(side: Side)->Self {
        Self {
            side,
            price_levels: BTreeMap::new()
        }
    }

    // /// / / PRICE LEVEL MANAGEMENT  /// //
    pub fn add_order(&mut self,
                     price: Price,
                     order_id: OrderId,
                     quantity: Quantity
    )
        -> Result<(),BookSideError>
    {

      match self.price_levels.entry(price)
      {
          Entry::Occupied(
              mut entry
          )=>{
              entry
                  .get_mut()
                  .add_order(
                          quantity,
                          order_id
                  ) ?;
          }
          Entry::Vacant(
              entry
          )=>{
              let mut level = PriceLevel::new();
              level
                  .add_order(
                      quantity,
                      order_id
                  )?;

              entry.insert(level);
          }
      }
        Ok(())
    }

    pub fn remove_order(&mut self,
                        price: Price,
                        quantity: Quantity,
                        order_id: OrderId)
    ->Result<(),BookSideError>
    {
     let price_lvl =
         self
             .price_levels
             .get_mut(&price)
             .ok_or(
                 BookSideError::PriceLevelNotFound
             )?;

        price_lvl.remove_order(order_id,quantity)?;
        if price_lvl.is_empty(){
            self.price_levels.remove(&price);
        }

        Ok(())
    }

    // PRICE LEVEL ACCESS  /// /
    pub fn get_price_level(
        &self,price: Price
    )
    ->  Option<&PriceLevel>
    {
        self
            .price_levels
            .get(&price)

    }
    pub fn get_price_level_mut(
        & mut self,price: Price
    )
        ->  Option<&mut PriceLevel>
    {
        self
            .price_levels
            .get_mut(&price)

    }

    pub fn  best_price(&self)->Option<&Price>{
        match self.side {
            Side::Buy => self.price_levels.last_key_value(),
            Side::Sell => self.price_levels.first_key_value(),
        }
            .map(|(price, _)| price)
    }

    pub fn best_price_level(&self)->Option<&PriceLevel>{
        match self.side {
            Side::Buy => self.price_levels.last_key_value(),
            Side::Sell => self.price_levels.first_key_value(),
        }
            .map(|(_, price_level)| price_level)
    }

    pub fn  worst_price(&self)->Option<&Price>{
        match self.side {
            Side::Buy => self.price_levels.first_key_value(),
            Side::Sell => self.price_levels.last_key_value(),
        }
            .map(|(price, _)| price)
    }

    // // / /    QUANTITY MANAGEMENT   / ////// / //
    pub fn total_quantity(&self)->Option<Quantity>{
        self.price_levels
            .values()
            .try_fold(Quantity::zero(), |total, level| {
                total.checked_add(level.total_quantity())
            })

    }
    pub fn quantity_at_price(&self, price: Price) -> Option<Quantity> {
        self.price_levels
            .get(&price)
            .map(|level| level.total_quantity())
    }
    // /// /// // ORDER BOOK TRAVERSAL // // ////

    pub fn iter(&self)->impl Iterator<Item = (&Price, &PriceLevel)>{
        self.price_levels.iter()
    }
    pub fn  worst_to_best(&self)->BookSideIter<'_>{
        match self.side {
            Side::Buy=>{
               BookSideIter::Ascending( self.price_levels.iter())
            }
            Side::Sell=>{
               BookSideIter::Descending( self.price_levels.iter().rev())
            }
        }
    }
    pub fn best_to_worst (&self)->BookSideIter<'_>{
        match self.side {
            Side::Buy=>{
                BookSideIter::Descending( self.price_levels.iter().rev())
            }
            Side::Sell=>{

                BookSideIter::Ascending( self.price_levels.iter())
            }
        }
    }

 ///////   // INFORMATION & CLEAR /// /// //
    pub fn len(&self)->usize{
     self.price_levels.len()
   }

    pub fn is_empty(&self)->bool{
        self.price_levels.is_empty()
    }

    pub fn clear(&mut self){
        self.price_levels.clear()
    }
}