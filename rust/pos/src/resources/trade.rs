use hyzmat_core::{Call, HyzmatError, segment};

use super::{Handle, lists, own_key};
use crate::{
    Command, ListOrders, ListRefunds, ListSales, ListStock, Order, OrderCancel, OrderCreate,
    Refund, Sale, StockLevel, StockMoveCreate,
};

/// How much the shops have.
#[derive(Debug, Clone)]
pub struct Stock<'a>(pub(crate) Handle<'a>);

impl Stock<'_> {
    own_key!();
    lists!("/stock", StockLevel, ListStock);

    /// The stock of one product.
    pub async fn get(&self, product_id: &str) -> Result<StockLevel, HyzmatError> {
        self.0.get(format!("/stock/{}", segment(product_id))).await
    }

    /// Goods that came in or went out beside a sale: an amount, not a new level.
    pub async fn move_goods(&self, body: StockMoveCreate) -> Result<Command, HyzmatError> {
        self.0.write(Call::post("/stock-moves").json(&body)?).await
    }
}

/// What was sold.
#[derive(Debug, Clone)]
pub struct Sales<'a>(pub(crate) Handle<'a>);

impl Sales<'_> {
    lists!("/sales", Sale, ListSales);

    /// One sale.
    pub async fn get(&self, id: &str) -> Result<Sale, HyzmatError> {
        self.0.get(format!("/sales/{}", segment(id))).await
    }
}

/// What was given back.
#[derive(Debug, Clone)]
pub struct Refunds<'a>(pub(crate) Handle<'a>);

impl Refunds<'_> {
    lists!("/refunds", Refund, ListRefunds);

    /// One refund.
    pub async fn get(&self, id: &str) -> Result<Refund, HyzmatError> {
        self.0.get(format!("/refunds/{}", segment(id))).await
    }
}

/// Goods somebody asked for, online or at the till.
#[derive(Debug, Clone)]
pub struct Orders<'a>(pub(crate) Handle<'a>);

impl Orders<'_> {
    own_key!();
    lists!("/orders", Order, ListOrders);

    /// One order.
    pub async fn get(&self, id: &str) -> Result<Order, HyzmatError> {
        self.0.get(format!("/orders/{}", segment(id))).await
    }

    /// Places an order. The goods are kept at once; the shop accepts or refuses. When too little is
    /// left the error has the code `out_of_stock`, and `items` of its [`body`](HyzmatError::body)
    /// says how much is free.
    pub async fn create(&self, order: OrderCreate) -> Result<Command, HyzmatError> {
        self.0.write(Call::post("/orders").json(&order)?).await
    }

    /// Asks the till to cancel an order.
    pub async fn cancel(&self, id: &str, body: OrderCancel) -> Result<Command, HyzmatError> {
        let path = format!("/orders/{}/cancel", segment(id));
        self.0.write(Call::post(path).json(&body)?).await
    }
}
