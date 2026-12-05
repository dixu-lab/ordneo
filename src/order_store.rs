// OrderStore
// │
// ├── DATA
// │   │
// │   └── orders
// │       └── HashMap<OrderId, Order>
// │             ├── OrderId 1 → Order
// │             ├── OrderId 2 → Order
// │             └── OrderId 3 → Order
// │
// │
// ├── CONSTRUCTION
// │   │
// │   └── new()
// │         └── Creates an empty order store
// │
// │
// ├── ORDER INSERTION
// │   │
// │   └── insert_order()
// │         ├── Accept an Order
// │         ├── Extract its OrderId
// │         └── Insert into HashMap
// │
// │
// ├── ORDER ACCESS
// │   │
// │   ├── get_order()
// │   │     └── Get immutable reference to Order
// │   │
// │   └── get_order_mut()
// │         └── Get mutable reference to Order
// │
// │
// ├── ORDER REMOVAL
// │   │
// │   └── remove_order()
// │         └── Remove and return complete Order
// │
// │
// └── INFORMATION
// │
// ├── len()
// │     └── Number of stored orders
// │
// └── is_empty()
// │     └── Whether the store is empty
// │

use std::collections::{hash_map, HashMap};
use thiserror::Error;
use crate::order::{Order, OrderId};

#[derive(Debug)]
pub struct OrderStore{
    orders:HashMap<OrderId,Order>
}
#[derive(Debug,Error)]
pub enum OrderStoreError{
    #[error("order not found")]
    OrderDidNotFound,
    #[error("Duplicate order")]
    DuplicateOrderId
}
impl OrderStore{
    pub fn new()->Self{
        Self{
            orders:HashMap::new()
        }
    }

 /////////  ///////     ORDER INSERTION      //////////  ////////
   pub fn  insert_order(
     &mut self,
     order: Order)->Result<(),OrderStoreError>
   {
       match self.orders.entry(order.order_id) {
           hash_map::Entry::Vacant(entry) => {
               entry.insert(order);
               Ok(())
           }
           hash_map::Entry::Occupied(_) => Err(OrderStoreError::DuplicateOrderId),
       }
   }
   ////  ORDER ACCESS   ///

    pub fn get_order(&self,order_id: OrderId)->Result<&Order,OrderStoreError>{
      match  self.orders.get(&order_id) {
          Some(ord)=>{
              Ok(ord)
          }
          None=>{
              Err(OrderStoreError::OrderDidNotFound)
          }
      }
    }
    pub fn get_order_mut(&mut self,order_id: OrderId)->Result<&mut Order,OrderStoreError>{
        match  self.orders.get_mut(&order_id) {
            Some(ord)=>{
                Ok(ord)
            }
            None=>{
                Err(OrderStoreError::OrderDidNotFound)
            }
        }
    }

//   /// / / /   ORDER REMOVAL   / / / / / // /
    pub fn remove_order(&mut self ,order_id:OrderId)->Result<Order,OrderStoreError>{
        match self.orders.remove(&order_id){

            Some(ord)=>{
                Ok(ord)
            }
            None=>{
                Err(OrderStoreError::OrderDidNotFound)
            }

       }

   }


// /// / // /    INFORMATION  / / / / / // // / // / / //

    pub fn len(&self)->usize{
       self.orders.len()
    }
    pub fn is_empty(&self)->bool{
        self.orders.is_empty()
    }
}

  // /// / / /  REMAINING THINGS FOR FUTURE  /// / / / / / /


//
// ├── ORDER EXISTENCE
// │   │
// │   └── contains_order()
// │         ├── Accept an OrderId
// │         └── Return whether the ID exists in HashMap
// │
// │
// ├── MEMORY MANAGEMENT
// │   │
// │   └── reserve()
// │         ├── Accept additional capacity
// │         └── Preallocate memory for additional orders
// │
// │
// ├── ORDER CLEANUP
// │   │
// │   └── clear()
// │         ├── Remove all stored orders
// │         └── Retain allocated HashMap capacity
// │
// │
// └── CAPACITY INFORMATION
//     │
//     └── capacity()
//           └── Return currently allocated HashMap capacity