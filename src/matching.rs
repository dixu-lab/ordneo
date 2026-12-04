// MatchingEngine
// │
// ├── DATA
// │   ├── order_book: OrderBook
// │   ├── order_store: OrderStore
// │   └── sequence_number: SequenceNumber
// │
// ├── ORDER LIFECYCLE
// │   ├── submit_order()
// │   ├── cancel_order()
// │   ├── modify_order()
// │   └── validate_order()
// │
// ├── MATCHING
// │   ├── match_order()
// │   ├── execute_trade()
// │   ├── process_partial_fill()
// │   └── process_full_fill()
// │
// ├── BOOK MANAGEMENT
// │   ├── rest_order()
// │   ├── remove_from_book()
// │   └── update_book_quantity()
// │
// ├── STORE MANAGEMENT
// │   ├── insert_order()
// │   ├── update_order()
// │   └── remove_order()
// │
// └── EVENTS
// ├── emit_order_accepted()
// ├── emit_trade()
// ├── emit_order_cancelled()
// └── emit_order_rejected()