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
// │
// └── INFORMATION
//     ├── is_empty()
//     ├── len()
//     └── clear()