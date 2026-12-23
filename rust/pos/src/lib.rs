//! Official Rust SDK for [Hyzmat POS](https://docs.hyzmat.biz/pos): products, stock, sales and online orders.
//!
//! ```no_run
//! # async fn run() -> Result<(), hyzmat_pos::HyzmatError> {
//! use hyzmat_pos::{CommandStatus, HyzmatPos, ProductCreate};
//!
//! let pos = HyzmatPos::from_env()?;
//! let shop = &pos.shops().list().await?[0];
//! let command = pos.products().create(ProductCreate::new(&shop.id, "Gök çaý", 2500)).await?;
//! let done = pos.commands().wait_for(&command.id).await?;
//! if done.status == CommandStatus::Done {
//!     println!("In the shop: {}", done.target.id);
//! }
//! # Ok(())
//! # }
//! ```

#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod answers;
mod bodies;
mod queries;
mod resources;
mod webhook;

use hyzmat_core::{Call, Core, Options, ServiceConfig};

pub use answers::*;
pub use bodies::*;
pub use hyzmat_core::{DEFAULT_TOLERANCE, HyzmatError, Pager, WebhookHeaders, reqwest, serde_json};
pub use queries::*;
pub use resources::{
    Categories, Changes, Commands, Customers, Links, Orders, ProductGroups, Products, Refunds,
    Sales, Sandbox, Shops, Stock, Webhooks,
};
pub use webhook::{EventData, WebhookEvent, verify_webhook};

const CONFIG: ServiceConfig = ServiceConfig {
    service: "pos",
    version: env!("CARGO_PKG_VERSION"),
    base_url: "https://pos.hyzmat.biz/api/v1",
    env: "HYZMAT_POS_KEY",
};

/// The client of Hyzmat POS. Cheap to clone, and safe to share between threads.
#[derive(Debug, Clone)]
pub struct HyzmatPos {
    core: Core,
}

/// One method per resource.
macro_rules! resources {
    ($($(#[$doc:meta])* $name:ident: $resource:ident,)+) => {
        $($(#[$doc])* pub fn $name(&self) -> $resource<'_> {
            $resource(resources::Handle { core: &self.core, key: None })
        })+
    };
}

impl HyzmatPos {
    /// A client with this API key and the default settings.
    pub fn new(api_key: impl Into<String>) -> Result<Self, HyzmatError> {
        Self::builder().api_key(api_key).build()
    }

    /// A client with the key of the `HYZMAT_POS_KEY` environment variable.
    pub fn from_env() -> Result<Self, HyzmatError> {
        Self::builder().build()
    }

    /// A client with your own settings.
    pub fn builder() -> HyzmatPosBuilder {
        HyzmatPosBuilder::default()
    }

    /// What this key is and may do.
    pub async fn me(&self) -> Result<Key, HyzmatError> {
        self.core.json(Call::get("/me")).await
    }

    resources! {
        /// The shops of the company.
        shops: Shops,
        /// The products of the shops.
        products: Products,
        /// Models in several sizes, colours or packs.
        product_groups: ProductGroups,
        /// The categories of the products.
        categories: Categories,
        /// The customers of the shops.
        customers: Customers,
        /// How much the shops have.
        stock: Stock,
        /// What was sold.
        sales: Sales,
        /// What was given back.
        refunds: Refunds,
        /// Goods somebody asked for, online or at the till.
        orders: Orders,
        /// What changed in the shops.
        changes: Changes,
        /// Changes on their way to the tills.
        commands: Commands,
        /// Your ids for the things of the shops.
        links: Links,
        /// Where Hyzmat tells your server what happened.
        webhooks: Webhooks,
        /// A simulated till, for test keys.
        sandbox: Sandbox,
    }
}

/// Settings of a [`HyzmatPos`] client.
#[derive(Debug, Clone, Default)]
pub struct HyzmatPosBuilder {
    options: Options,
}

impl HyzmatPosBuilder {
    hyzmat_core::builder_setters!();

    /// Builds the client. Fails with code `missing_key` when there is no key.
    pub fn build(self) -> Result<HyzmatPos, HyzmatError> {
        Ok(HyzmatPos {
            core: Core::new(&CONFIG, self.options)?,
        })
    }
}
