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
// │   │
// │   └── get_price_level()
// │         ├── Accept a Price
// │         └── Return immutable reference to PriceLevel
// │
//
// ├── PRICE LEVEL ACCESS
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

use crate::order::{Order, Price, Side};

pub struct BookSide{
    side:Side,
    price_levels:BTreeMap<Price,Order>,
}