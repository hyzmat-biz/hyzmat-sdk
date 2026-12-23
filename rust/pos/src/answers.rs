//! What the API answers. Times are RFC 3339 strings, money is in 1/100 manat (`*_minor`), quantities in 1/1000
//! (`*_milli`).

use serde::{Deserialize, Serialize};

hyzmat_core::string_enum! {
    /// Which world a key talks to: a real company or the sandbox.
    pub enum KeyMode {
        Live = "live",
        Test = "test",
    }
}

hyzmat_core::string_enum! {
    /// How far a change is. `waiting`: the till has not answered yet. `expired`: it did not come in
    /// time.
    pub enum CommandStatus {
        Waiting = "waiting",
        Done = "done",
        Rejected = "rejected",
        Expired = "expired",
    }
}

hyzmat_core::string_enum! {
    /// What a link points to.
    pub enum LinkResource {
        Product = "product",
        ProductGroup = "product_group",
        Category = "category",
    }
}

hyzmat_core::string_enum! {
    /// What the simulated till does with a new order.
    pub enum SandboxOrders {
        Accept = "accept",
        Reject = "reject",
        Wait = "wait",
    }
}

hyzmat_core::string_enum! {
    /// What is sold.
    pub enum ProductKind {
        Goods = "goods",
        Service = "service",
    }
}

hyzmat_core::string_enum! {
    /// How a product is counted.
    pub enum Unit {
        Pcs = "pcs",
        Kg = "kg",
        L = "l",
        M = "m",
        Pack = "pack",
    }
}

hyzmat_core::string_enum! {
    /// Why goods came in or went out. `found` only comes in, `supplier_return` only goes out,
    /// `other` needs a note.
    pub enum StockMoveReason {
        Correction = "correction",
        Found = "found",
        Damaged = "damaged",
        Expired = "expired",
        OwnUse = "own_use",
        Theft = "theft",
        SupplierReturn = "supplier_return",
        OtherReason = "other",
    }
}

hyzmat_core::string_enum! {
    /// Whether a webhook delivery arrived.
    pub enum DeliveryStatus {
        Pending = "pending",
        Ok = "ok",
        Failed = "failed",
    }
}

hyzmat_core::string_enum! {
    /// How far an order is.
    pub enum OrderState {
        New = "new",
        Accepted = "accepted",
        Ready = "ready",
        HandedOver = "handed_over",
        Cancelled = "cancelled",
    }
}

/// The key of this request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Key {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The connected program. It is the `origin` of its orders and changes, and owns its links.
    pub app: String,
    /// `test` keys talk to the sandbox.
    pub mode: KeyMode,
    /// What the key may do.
    pub scopes: Vec<String>,
    /// None: every shop of the company.
    pub shop_ids: Option<Vec<String>>,
    /// The company.
    pub company_name: String,
    /// The currency of all amounts.
    pub currency: String,
    /// When it was made.
    pub created_at: String,
}

/// One shop of the company.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Shop {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// `market`, `restaurant`, `cafe`, `clothes`, `pharmacy` or another one.
    pub business_type: String,
    /// When the till last sent something. What the API shows is as old as this.
    pub last_seen_at: Option<String>,
    /// How much of each product is never offered online.
    pub online_buffer_milli: i64,
    /// When it was made.
    pub created_at: String,
}

/// One thing a shop sells. A size or colour of a group is a product of its own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Product {
    /// Its id.
    pub id: String,
    /// The shop it belongs to.
    pub shop_id: String,
    /// The name in the shop's own language.
    pub name: String,
    /// The Russian name.
    pub name_ru: Option<String>,
    /// The English name.
    pub name_en: Option<String>,
    /// `goods` or `service`.
    pub kind: String,
    /// The shop's own code.
    pub sku: Option<String>,
    /// `pcs`, `kg`, `l`, `m` or `pack`.
    pub unit: String,
    /// The category.
    pub category_id: Option<String>,
    /// The group this variant belongs to.
    pub group_id: Option<String>,
    /// Value of the group's first option, such as `M`.
    pub option_1: Option<String>,
    /// Value of the second option.
    pub option_2: Option<String>,
    /// Value of the third option.
    pub option_3: Option<String>,
    /// The price that is charged for one unit.
    pub price_minor: i64,
    /// What the shop pays for one unit. Only with `costs:read`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_minor: Option<i64>,
    /// Off: hidden from sale.
    pub is_sellable: bool,
    /// The shop counts it.
    pub is_stock_tracked: bool,
    /// Kept in batches with an expiry date.
    pub is_batch_tracked: bool,
    /// Every piece has its own number.
    pub is_serial_tracked: bool,
    /// Of a service.
    pub duration_minutes: Option<i64>,
    /// Changes when the photo does; get it with `GET /products/{id}/photo`.
    pub photo_sha256: Option<String>,
    /// The brand.
    pub brand: Option<String>,
    /// One free line.
    pub detail: Option<String>,
    /// The price before a markdown.
    pub full_price_minor: Option<i64>,
    /// Sold only against a prescription.
    pub is_prescription: bool,
    /// Where it stands.
    pub shelf_place: Option<String>,
    /// The codes to scan.
    pub barcodes: Vec<Barcode>,
    /// When it was made.
    pub created_at: String,
    /// When it last changed.
    pub updated_at: String,
}

/// Part of a Product.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Barcode {
    /// The code to scan.
    pub code: String,
    /// `ean13`, `ean8`, `upca`, `code128` or `internal`.
    pub kind: String,
    /// How much one scan sells: 1000 for one piece, 12000 for a box of 12.
    pub pack_qty_milli: i64,
    /// Price of the pack; none: the quantity times the price.
    pub pack_price_minor: Option<i64>,
}

/// One model in several sizes, colours or packs. Its variants are products with this `group_id`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductGroup {
    /// Its id.
    pub id: String,
    /// The shop it belongs to.
    pub shop_id: String,
    /// Its name.
    pub name: String,
    /// The Russian name.
    pub name_ru: Option<String>,
    /// The English name.
    pub name_en: Option<String>,
    /// The category.
    pub category_id: Option<String>,
    /// Name of the first option, such as `Size`.
    pub option_1_name: Option<String>,
    /// Name of the second option.
    pub option_2_name: Option<String>,
    /// Name of the third option.
    pub option_3_name: Option<String>,
    /// Changes when the photo does.
    pub photo_sha256: Option<String>,
    /// The maker's number of the model.
    pub article: Option<String>,
    /// One free line.
    pub detail: Option<String>,
    /// When it was made.
    pub created_at: String,
    /// When it last changed.
    pub updated_at: String,
}

/// A category of products.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Category {
    /// Its id.
    pub id: String,
    /// The shop it belongs to.
    pub shop_id: String,
    /// Its name.
    pub name: String,
    /// The Russian name.
    pub name_ru: Option<String>,
    /// The English name.
    pub name_en: Option<String>,
    /// The category above it.
    pub parent_id: Option<String>,
    /// Small numbers come first.
    pub sort_order: i64,
    /// When it was made.
    pub created_at: String,
    /// When it last changed.
    pub updated_at: String,
}

/// A customer of a shop.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Customer {
    /// Its id.
    pub id: String,
    /// The shop it belongs to.
    pub shop_id: String,
    /// Its name.
    pub name: String,
    /// The phone number.
    pub phone: Option<String>,
    /// A note.
    pub note: Option<String>,
    /// Off: no longer used.
    pub is_active: bool,
    /// When it was made.
    pub created_at: String,
    /// When it last changed.
    pub updated_at: String,
}

/// How much of a product a shop has.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockLevel {
    /// The product.
    pub product_id: String,
    /// The shop it belongs to.
    pub shop_id: String,
    /// In the shop. Below 0 when more was sold than counted in.
    pub on_hand_milli: i64,
    /// Set aside at the till for orders.
    pub reserved_milli: i64,
    /// Ordered online; the till has not seen it yet.
    pub held_milli: i64,
    /// Free to order online: on hand, less reserved, held and the buffer of the shop; never below
    /// 0. None: the shop does not count this product.
    pub available_milli: Option<i64>,
    /// When it last changed.
    pub updated_at: String,
}

/// A finished sale. Its values never change; goods that come back are a refund.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Sale {
    /// Its id.
    pub id: String,
    /// The shop it belongs to.
    pub shop_id: String,
    /// The receipt number.
    pub number: String,
    /// `market`, `restaurant`, or another way of selling; new ones may come.
    pub kind: String,
    /// The order, table or booking it came from.
    pub source_id: Option<String>,
    /// The customer.
    pub customer_id: Option<String>,
    /// The cashier.
    pub staff_id: String,
    /// When it was sold.
    pub completed_at: String,
    /// The day of the shop it counts for.
    pub business_date: String,
    /// Before discounts.
    pub gross_minor: i64,
    /// Discounts on lines.
    pub line_discount_minor: i64,
    /// Discount on the whole receipt.
    pub bill_discount_minor: i64,
    /// Service charge.
    pub surcharge_minor: i64,
    /// What the customer paid.
    pub total_minor: i64,
    /// The lines.
    pub lines: Vec<SaleLine>,
    /// How it was paid.
    pub payments: Vec<SalePayment>,
    /// When it was made.
    pub created_at: String,
    /// When it last changed.
    pub updated_at: String,
}

/// Part of a Sale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SaleLine {
    /// Its id.
    pub id: String,
    /// The product.
    pub product_id: String,
    /// As printed.
    pub name: String,
    /// `pcs`, `kg`, `l`, `m` or `pack`.
    pub unit: String,
    /// How much: 1000 is one piece or one kilogram.
    pub qty_milli: i64,
    /// The price of one unit.
    pub unit_price_minor: i64,
    /// After discounts.
    pub total_minor: i64,
    /// Only with `costs:read`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_cost_minor: Option<i64>,
}

/// Part of a Sale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalePayment {
    /// `cash`, `card`, `debt` or another one.
    pub method: String,
    /// How much money.
    pub amount_minor: i64,
}

/// Goods or money given back for a sale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Refund {
    /// Its id.
    pub id: String,
    /// The shop it belongs to.
    pub shop_id: String,
    /// The shop's number.
    pub number: String,
    /// None: taken back without a receipt.
    pub sale_id: Option<String>,
    /// When it was given back.
    pub refunded_at: String,
    /// The day of the shop it counts for.
    pub business_date: String,
    /// How much money.
    pub amount_minor: i64,
    /// Why.
    pub reason: Option<String>,
    /// The lines.
    pub lines: Vec<RefundLine>,
    /// How the money went back.
    pub payouts: Vec<RefundPayout>,
    /// When it was made.
    pub created_at: String,
    /// When it last changed.
    pub updated_at: String,
}

/// Part of a Refund.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RefundLine {
    /// Its id.
    pub id: String,
    /// The `id` of the sale's line. None: taken back without a receipt.
    pub sale_line_id: Option<String>,
    /// The product.
    pub product_id: String,
    /// Its name.
    pub name: String,
    /// How much: 1000 is one piece or one kilogram.
    pub qty_milli: i64,
    /// How much money.
    pub amount_minor: i64,
    /// The goods went back to the shelf.
    pub is_restocked: bool,
}

/// Part of a Refund.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RefundPayout {
    /// How the money went back.
    pub method: String,
    /// How much money.
    pub amount_minor: i64,
}

/// Goods somebody asked for: placed through the API or taken at the till.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Order {
    /// Its id.
    pub id: String,
    /// The shop it belongs to.
    pub shop_id: String,
    /// The shop's number.
    pub number: String,
    /// `online`, `hold`, `special_order` or `takeaway`.
    pub kind: String,
    /// `new`, `accepted`, `ready`, `handed_over` or `cancelled`.
    pub state: OrderState,
    /// Who placed it: the app of a key, or `till`.
    pub origin: String,
    /// Your own number.
    pub external_ref: Option<String>,
    /// The customer.
    pub customer_id: Option<String>,
    /// Name of the customer.
    pub customer_name: Option<String>,
    /// Phone of the customer.
    pub customer_phone: Option<String>,
    /// When it was ordered.
    pub ordered_at: String,
    /// When the customer wants it.
    pub promised_at: Option<String>,
    /// How long a new order waits for the shop. After it the goods are free again; the shop can
    /// still accept. None: the goods are kept until the order is closed.
    pub expires_at: Option<String>,
    /// When the shop accepted it.
    pub accepted_at: Option<String>,
    /// When it was ready.
    pub ready_at: Option<String>,
    /// When it was handed over or cancelled.
    pub closed_at: Option<String>,
    /// Why it was cancelled.
    pub cancel_reason: Option<String>,
    /// What it costs all together.
    pub total_minor: i64,
    /// What comes to the shop through the app and not at the till.
    pub paid_externally_minor: i64,
    /// The sale it became.
    pub sale_id: Option<String>,
    /// A note.
    pub note: Option<String>,
    /// The lines.
    pub lines: Vec<OrderLine>,
    /// `expires_at` passed before the shop finished it: the goods are no longer kept.
    pub is_expired: bool,
    /// When it was made.
    pub created_at: String,
    /// When it last changed.
    pub updated_at: String,
}

/// Part of an Order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OrderLine {
    /// Its id.
    pub id: String,
    /// None: something without a product, such as delivery.
    pub product_id: Option<String>,
    /// Its name.
    pub name: String,
    /// `pcs`, `kg`, `l`, `m` or `pack`.
    pub unit: String,
    /// How much: 1000 is one piece or one kilogram.
    pub qty_milli: i64,
    /// The price of one unit.
    pub unit_price_minor: i64,
    /// What it costs all together.
    pub total_minor: i64,
}

/// A product of which less is free.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OrderShortage {
    /// The product.
    pub product_id: String,
    /// How much is free to order.
    pub available_milli: i64,
}

/// A change on its way to the till. The till decides; ask again (with `wait` the answer comes when
/// it is there) or let a webhook tell you: `command.finished`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Command {
    /// Its id.
    pub id: String,
    /// The shop it belongs to.
    pub shop_id: String,
    /// What was asked, such as `product.update`.
    pub action: String,
    /// `waiting`: the till has not answered yet. `expired`: it did not come in time. A late answer
    /// of the till can still turn it into `done` or `rejected`.
    pub status: CommandStatus,
    /// What it changes. Known at once, also for a new thing.
    pub target: Target,
    /// Why the till refused.
    pub problem: Option<Problem>,
    /// When it was made.
    pub created_at: String,
    /// Until when the till can do it.
    pub expires_at: String,
    /// When the till answered.
    pub finished_at: Option<String>,
}

/// The thing a command is about.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Target {
    /// What it is, such as `product`.
    pub resource: String,
    /// Its id.
    pub id: String,
}

/// Why the till refused a command.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Problem {
    /// A code of the till in small letters, such as `catalog_edit_conflict`,
    /// `catalog_barcode_taken` or `stock_would_go_negative`.
    pub code: String,
    /// English words for a person.
    pub error: String,
    /// The field it is about, when the till names one.
    pub field: Option<String>,
}

/// Something is new, different or gone. It carries no values: read them by id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Change {
    /// The name of the event, such as `product.changed`.
    pub event: String,
    /// What it is, such as `product`.
    pub resource: String,
    /// Its id.
    pub id: String,
    /// The shop it belongs to.
    pub shop_id: String,
    /// When it happened.
    pub at: String,
    /// Which program asked for it. None: a person did it, or several changes came together.
    pub origin: Option<Origin>,
}

/// Which program asked for a change through the API. None: a person did it, or several changes came
/// together. Skip what only your own app did.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Origin {
    /// The program: the app of a key.
    pub app: String,
    /// Its command.
    pub command_id: String,
}

/// A page of changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChangePage {
    /// Oldest first.
    pub data: Vec<Change>,
    /// Keep it after you worked off the page, and ask with it next time. It is always there.
    pub next_cursor: String,
    /// Ask again at once.
    pub has_more: bool,
    /// Changes are missing here. Read the lists again, then go on from `next_cursor`.
    pub resync: bool,
    /// The shops it is about; empty: every shop.
    pub resync_shop_ids: Vec<String>,
}

/// Your id for a thing of a shop. Links belong to the app of the key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Link {
    /// What it is, such as `product`.
    pub resource: LinkResource,
    /// Your id. One per app, resource and shop: the same id may name one product in each shop.
    pub external_id: String,
    /// The shop it belongs to.
    pub shop_id: String,
    /// Our id.
    pub id: String,
    /// When it was made.
    pub created_at: String,
}

/// An address that gets the events of this key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Webhook {
    /// Its id.
    pub id: String,
    /// Public https address, port 443 or 8443.
    pub url: String,
    /// Empty or left out: every event the key may see.
    #[serde(default)]
    pub events: Vec<String>,
    /// Off: nothing is sent.
    pub active: bool,
    /// Why we turned it off: nothing arrived for 3 days.
    pub off_reason: Option<String>,
    /// Signs every delivery. Only in the answer to create.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
    /// When it was made.
    pub created_at: String,
}

/// One event on its way to a webhook.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Delivery {
    /// The value of the `X-Hyzmat-Delivery` header.
    pub id: String,
    /// The name of the event, such as `product.changed`.
    pub event: String,
    /// How far it is.
    pub status: DeliveryStatus,
    /// How often we tried.
    pub attempts: i64,
    /// HTTP status of the last attempt.
    pub last_status: Option<i64>,
    /// What went wrong last.
    pub last_error: Option<String>,
    /// When it was made.
    pub created_at: String,
    /// When it arrived.
    pub delivered_at: Option<String>,
}

/// What was deleted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Gone {
    /// Its id.
    pub id: String,
    /// The shop it belongs to.
    pub shop_id: String,
}

/// Which shops to read again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Resync {
    /// Empty: every shop.
    pub shop_ids: Vec<String>,
}

/// Nothing happened; only a test.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TestEvent {
    /// A test text.
    pub message: String,
}

/// One page of a list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct List<T> {
    /// The things of this page.
    pub data: Vec<T>,
    /// Send it as `cursor` for the next page; `None` on the last one.
    pub next_cursor: Option<String>,
}
