//! What you send. A field you do not set is left out.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{LinkResource, ProductKind, SandboxOrders, StockMoveReason, Unit};

/// The only setting of a shop the API changes.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ShopUpdate {
    /// How much of each product is never offered online, for goods that are sold at the till
    /// meanwhile.
    pub online_buffer_milli: i64,
}

impl ShopUpdate {
    /// With what it needs.
    pub fn new(online_buffer_milli: i64) -> Self {
        Self {
            online_buffer_milli,
        }
    }
}

/// A new product.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ProductCreate {
    /// The shop it belongs to.
    pub shop_id: String,
    /// Its name.
    pub name: String,
    /// The Russian name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ru: Option<String>,
    /// The English name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_en: Option<String>,
    /// The shop's own code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// The category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<String>,
    /// Needs `costs:write`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_minor: Option<i64>,
    /// The price before a markdown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_price_minor: Option<i64>,
    /// The brand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand: Option<String>,
    /// One free line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Where it stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shelf_place: Option<String>,
    /// Of a service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_minutes: Option<i64>,
    /// Sold only against a prescription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_prescription: Option<bool>,
    /// What it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<ProductKind>,
    /// `pcs`, `kg`, `l`, `m` or `pack`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<Unit>,
    /// The price of one unit.
    pub price_minor: i64,
    /// Default: on for goods, off for services.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_stock_tracked: Option<bool>,
    /// Kept in batches with an expiry date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_batch_tracked: Option<bool>,
    /// Every piece has its own number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_serial_tracked: Option<bool>,
    /// The codes to scan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub barcodes: Option<Vec<BarcodeInput>>,
    /// Your own id of it: makes a link for the app of this key. Used again while the first one
    /// waits or lives, it is `conflict`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
}

impl ProductCreate {
    /// With what it needs.
    pub fn new(shop_id: impl Into<String>, name: impl Into<String>, price_minor: i64) -> Self {
        Self {
            shop_id: shop_id.into(),
            name: name.into(),
            name_ru: None,
            name_en: None,
            sku: None,
            category_id: None,
            cost_minor: None,
            full_price_minor: None,
            brand: None,
            detail: None,
            shelf_place: None,
            duration_minutes: None,
            is_prescription: None,
            kind: None,
            unit: None,
            price_minor,
            is_stock_tracked: None,
            is_batch_tracked: None,
            is_serial_tracked: None,
            barcodes: None,
            external_id: None,
        }
    }

    /// The Russian name.
    pub fn name_ru(mut self, value: impl Into<String>) -> Self {
        self.name_ru = Some(value.into());
        self
    }

    /// The English name.
    pub fn name_en(mut self, value: impl Into<String>) -> Self {
        self.name_en = Some(value.into());
        self
    }

    /// The shop's own code.
    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    /// The category.
    pub fn category_id(mut self, value: impl Into<String>) -> Self {
        self.category_id = Some(value.into());
        self
    }

    /// Needs `costs:write`.
    pub fn cost_minor(mut self, value: i64) -> Self {
        self.cost_minor = Some(value);
        self
    }

    /// The price before a markdown.
    pub fn full_price_minor(mut self, value: i64) -> Self {
        self.full_price_minor = Some(value);
        self
    }

    /// The brand.
    pub fn brand(mut self, value: impl Into<String>) -> Self {
        self.brand = Some(value.into());
        self
    }

    /// One free line.
    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    /// Where it stands.
    pub fn shelf_place(mut self, value: impl Into<String>) -> Self {
        self.shelf_place = Some(value.into());
        self
    }

    /// Of a service.
    pub fn duration_minutes(mut self, value: i64) -> Self {
        self.duration_minutes = Some(value);
        self
    }

    /// Sold only against a prescription.
    pub fn is_prescription(mut self, value: bool) -> Self {
        self.is_prescription = Some(value);
        self
    }

    /// What it is.
    pub fn kind(mut self, value: impl Into<ProductKind>) -> Self {
        self.kind = Some(value.into());
        self
    }

    /// `pcs`, `kg`, `l`, `m` or `pack`.
    pub fn unit(mut self, value: impl Into<Unit>) -> Self {
        self.unit = Some(value.into());
        self
    }

    /// Default: on for goods, off for services.
    pub fn is_stock_tracked(mut self, value: bool) -> Self {
        self.is_stock_tracked = Some(value);
        self
    }

    /// Kept in batches with an expiry date.
    pub fn is_batch_tracked(mut self, value: bool) -> Self {
        self.is_batch_tracked = Some(value);
        self
    }

    /// Every piece has its own number.
    pub fn is_serial_tracked(mut self, value: bool) -> Self {
        self.is_serial_tracked = Some(value);
        self
    }

    /// The codes to scan.
    pub fn barcodes(mut self, value: impl IntoIterator<Item = impl Into<BarcodeInput>>) -> Self {
        self.barcodes = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Your own id of it: makes a link for the app of this key. Used again while the first one
    /// waits or lives, it is `conflict`.
    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }
}

/// The fields to change; the others stay.
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[non_exhaustive]
pub struct ProductUpdate {
    /// Its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The Russian name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ru: Option<Option<String>>,
    /// The English name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_en: Option<Option<String>>,
    /// The shop's own code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<Option<String>>,
    /// The category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<Option<String>>,
    /// Needs `costs:write`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_minor: Option<Option<i64>>,
    /// The price before a markdown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_price_minor: Option<Option<i64>>,
    /// The brand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand: Option<Option<String>>,
    /// One free line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Option<String>>,
    /// Where it stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shelf_place: Option<Option<String>>,
    /// Of a service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_minutes: Option<Option<i64>>,
    /// Sold only against a prescription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_prescription: Option<bool>,
    /// The price of one unit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_minor: Option<i64>,
    /// Off: hidden from sale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_sellable: Option<bool>,
    /// The shop counts it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_stock_tracked: Option<bool>,
    /// Codes to add.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub barcodes_add: Option<Vec<String>>,
    /// Codes to take away.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub barcodes_remove: Option<Vec<String>>,
    /// The values you saw, by field. The till refuses the change with an edit conflict when one is
    /// different by now. Left out: the values our cloud has, with the waiting changes on top.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<serde_json::Map<String, Value>>,
}

impl ProductUpdate {
    /// Its name.
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// The Russian name.
    pub fn name_ru(mut self, value: impl Into<String>) -> Self {
        self.name_ru = Some(Some(value.into()));
        self
    }

    /// Takes `name_ru` away.
    pub fn clear_name_ru(mut self) -> Self {
        self.name_ru = Some(None);
        self
    }

    /// The English name.
    pub fn name_en(mut self, value: impl Into<String>) -> Self {
        self.name_en = Some(Some(value.into()));
        self
    }

    /// Takes `name_en` away.
    pub fn clear_name_en(mut self) -> Self {
        self.name_en = Some(None);
        self
    }

    /// The shop's own code.
    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(Some(value.into()));
        self
    }

    /// Takes `sku` away.
    pub fn clear_sku(mut self) -> Self {
        self.sku = Some(None);
        self
    }

    /// The category.
    pub fn category_id(mut self, value: impl Into<String>) -> Self {
        self.category_id = Some(Some(value.into()));
        self
    }

    /// Takes `category_id` away.
    pub fn clear_category_id(mut self) -> Self {
        self.category_id = Some(None);
        self
    }

    /// Needs `costs:write`.
    pub fn cost_minor(mut self, value: i64) -> Self {
        self.cost_minor = Some(Some(value));
        self
    }

    /// Takes `cost_minor` away.
    pub fn clear_cost_minor(mut self) -> Self {
        self.cost_minor = Some(None);
        self
    }

    /// The price before a markdown.
    pub fn full_price_minor(mut self, value: i64) -> Self {
        self.full_price_minor = Some(Some(value));
        self
    }

    /// Takes `full_price_minor` away.
    pub fn clear_full_price_minor(mut self) -> Self {
        self.full_price_minor = Some(None);
        self
    }

    /// The brand.
    pub fn brand(mut self, value: impl Into<String>) -> Self {
        self.brand = Some(Some(value.into()));
        self
    }

    /// Takes `brand` away.
    pub fn clear_brand(mut self) -> Self {
        self.brand = Some(None);
        self
    }

    /// One free line.
    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(Some(value.into()));
        self
    }

    /// Takes `detail` away.
    pub fn clear_detail(mut self) -> Self {
        self.detail = Some(None);
        self
    }

    /// Where it stands.
    pub fn shelf_place(mut self, value: impl Into<String>) -> Self {
        self.shelf_place = Some(Some(value.into()));
        self
    }

    /// Takes `shelf_place` away.
    pub fn clear_shelf_place(mut self) -> Self {
        self.shelf_place = Some(None);
        self
    }

    /// Of a service.
    pub fn duration_minutes(mut self, value: i64) -> Self {
        self.duration_minutes = Some(Some(value));
        self
    }

    /// Takes `duration_minutes` away.
    pub fn clear_duration_minutes(mut self) -> Self {
        self.duration_minutes = Some(None);
        self
    }

    /// Sold only against a prescription.
    pub fn is_prescription(mut self, value: bool) -> Self {
        self.is_prescription = Some(value);
        self
    }

    /// The price of one unit.
    pub fn price_minor(mut self, value: i64) -> Self {
        self.price_minor = Some(value);
        self
    }

    /// Off: hidden from sale.
    pub fn is_sellable(mut self, value: bool) -> Self {
        self.is_sellable = Some(value);
        self
    }

    /// The shop counts it.
    pub fn is_stock_tracked(mut self, value: bool) -> Self {
        self.is_stock_tracked = Some(value);
        self
    }

    /// Codes to add.
    pub fn barcodes_add(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.barcodes_add = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Codes to take away.
    pub fn barcodes_remove(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.barcodes_remove = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// The value you saw in a field. The till refuses the change when it is another one by now.
    pub fn expected(mut self, field: impl Into<String>, value: impl Into<Value>) -> Self {
        self.expected
            .get_or_insert_default()
            .insert(field.into(), value.into());
        self
    }
}

/// A code to scan.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct BarcodeInput {
    /// EAN and UPC codes need a right check digit.
    pub code: String,
    /// How much one scan sells.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pack_qty_milli: Option<i64>,
    /// Price of the pack.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pack_price_minor: Option<i64>,
}

impl BarcodeInput {
    /// With what it needs.
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            pack_qty_milli: None,
            pack_price_minor: None,
        }
    }

    /// How much one scan sells.
    pub fn pack_qty_milli(mut self, value: i64) -> Self {
        self.pack_qty_milli = Some(value);
        self
    }

    /// Price of the pack.
    pub fn pack_price_minor(mut self, value: i64) -> Self {
        self.pack_price_minor = Some(value);
        self
    }
}

/// One size, colour or pack of a group.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct VariantInput {
    /// Value of the first option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_1: Option<String>,
    /// Value of the second option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_2: Option<String>,
    /// Value of the third option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_3: Option<String>,
    /// The shop's own code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// The price of one unit.
    pub price_minor: i64,
    /// Needs `costs:write`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_minor: Option<i64>,
    /// The code to scan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub barcode: Option<String>,
    /// Your own id of it: makes a link for the app of this key. Used again while the first one
    /// waits or lives, it is `conflict`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
}

impl VariantInput {
    /// With what it needs.
    pub fn new(price_minor: i64) -> Self {
        Self {
            option_1: None,
            option_2: None,
            option_3: None,
            sku: None,
            price_minor,
            cost_minor: None,
            barcode: None,
            external_id: None,
        }
    }

    /// Value of the first option.
    pub fn option_1(mut self, value: impl Into<String>) -> Self {
        self.option_1 = Some(value.into());
        self
    }

    /// Value of the second option.
    pub fn option_2(mut self, value: impl Into<String>) -> Self {
        self.option_2 = Some(value.into());
        self
    }

    /// Value of the third option.
    pub fn option_3(mut self, value: impl Into<String>) -> Self {
        self.option_3 = Some(value.into());
        self
    }

    /// The shop's own code.
    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    /// Needs `costs:write`.
    pub fn cost_minor(mut self, value: i64) -> Self {
        self.cost_minor = Some(value);
        self
    }

    /// The code to scan.
    pub fn barcode(mut self, value: impl Into<String>) -> Self {
        self.barcode = Some(value.into());
        self
    }

    /// Your own id of it: makes a link for the app of this key. Used again while the first one
    /// waits or lives, it is `conflict`.
    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }
}

/// A new group with its variants.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ProductGroupCreate {
    /// The shop it belongs to.
    pub shop_id: String,
    /// Its name.
    pub name: String,
    /// The Russian name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ru: Option<String>,
    /// The English name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_en: Option<String>,
    /// The category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<String>,
    /// Name of the first option, such as `Size`.
    pub option_1_name: String,
    /// Name of the second option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_2_name: Option<String>,
    /// Name of the third option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_3_name: Option<String>,
    /// The maker's number of the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article: Option<String>,
    /// One free line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// `pcs`, `kg`, `l`, `m` or `pack`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<Unit>,
    /// The shop counts it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_stock_tracked: Option<bool>,
    /// The sizes, colours or packs.
    pub variants: Vec<VariantInput>,
    /// Your own id of it: makes a link for the app of this key. Used again while the first one
    /// waits or lives, it is `conflict`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
}

impl ProductGroupCreate {
    /// With what it needs.
    pub fn new(
        shop_id: impl Into<String>,
        name: impl Into<String>,
        option_1_name: impl Into<String>,
        variants: impl IntoIterator<Item = impl Into<VariantInput>>,
    ) -> Self {
        Self {
            shop_id: shop_id.into(),
            name: name.into(),
            name_ru: None,
            name_en: None,
            category_id: None,
            option_1_name: option_1_name.into(),
            option_2_name: None,
            option_3_name: None,
            article: None,
            detail: None,
            unit: None,
            is_stock_tracked: None,
            variants: variants.into_iter().map(Into::into).collect(),
            external_id: None,
        }
    }

    /// The Russian name.
    pub fn name_ru(mut self, value: impl Into<String>) -> Self {
        self.name_ru = Some(value.into());
        self
    }

    /// The English name.
    pub fn name_en(mut self, value: impl Into<String>) -> Self {
        self.name_en = Some(value.into());
        self
    }

    /// The category.
    pub fn category_id(mut self, value: impl Into<String>) -> Self {
        self.category_id = Some(value.into());
        self
    }

    /// Name of the second option.
    pub fn option_2_name(mut self, value: impl Into<String>) -> Self {
        self.option_2_name = Some(value.into());
        self
    }

    /// Name of the third option.
    pub fn option_3_name(mut self, value: impl Into<String>) -> Self {
        self.option_3_name = Some(value.into());
        self
    }

    /// The maker's number of the model.
    pub fn article(mut self, value: impl Into<String>) -> Self {
        self.article = Some(value.into());
        self
    }

    /// One free line.
    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    /// `pcs`, `kg`, `l`, `m` or `pack`.
    pub fn unit(mut self, value: impl Into<Unit>) -> Self {
        self.unit = Some(value.into());
        self
    }

    /// The shop counts it.
    pub fn is_stock_tracked(mut self, value: bool) -> Self {
        self.is_stock_tracked = Some(value);
        self
    }

    /// Your own id of it: makes a link for the app of this key. Used again while the first one
    /// waits or lives, it is `conflict`.
    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }
}

/// The fields to change; the others stay.
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[non_exhaustive]
pub struct ProductGroupUpdate {
    /// Its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The Russian name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ru: Option<Option<String>>,
    /// The English name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_en: Option<Option<String>>,
    /// The category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<Option<String>>,
    /// Name of the first option, such as `Size`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_1_name: Option<String>,
    /// Name of the second option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_2_name: Option<Option<String>>,
    /// Name of the third option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_3_name: Option<Option<String>>,
    /// The maker's number of the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article: Option<Option<String>>,
    /// One free line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Option<String>>,
    /// The values you saw, by field. The till refuses the change with an edit conflict when one is
    /// different by now. Left out: the values our cloud has, with the waiting changes on top.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<serde_json::Map<String, Value>>,
}

impl ProductGroupUpdate {
    /// Its name.
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// The Russian name.
    pub fn name_ru(mut self, value: impl Into<String>) -> Self {
        self.name_ru = Some(Some(value.into()));
        self
    }

    /// Takes `name_ru` away.
    pub fn clear_name_ru(mut self) -> Self {
        self.name_ru = Some(None);
        self
    }

    /// The English name.
    pub fn name_en(mut self, value: impl Into<String>) -> Self {
        self.name_en = Some(Some(value.into()));
        self
    }

    /// Takes `name_en` away.
    pub fn clear_name_en(mut self) -> Self {
        self.name_en = Some(None);
        self
    }

    /// The category.
    pub fn category_id(mut self, value: impl Into<String>) -> Self {
        self.category_id = Some(Some(value.into()));
        self
    }

    /// Takes `category_id` away.
    pub fn clear_category_id(mut self) -> Self {
        self.category_id = Some(None);
        self
    }

    /// Name of the first option, such as `Size`.
    pub fn option_1_name(mut self, value: impl Into<String>) -> Self {
        self.option_1_name = Some(value.into());
        self
    }

    /// Name of the second option.
    pub fn option_2_name(mut self, value: impl Into<String>) -> Self {
        self.option_2_name = Some(Some(value.into()));
        self
    }

    /// Takes `option_2_name` away.
    pub fn clear_option_2_name(mut self) -> Self {
        self.option_2_name = Some(None);
        self
    }

    /// Name of the third option.
    pub fn option_3_name(mut self, value: impl Into<String>) -> Self {
        self.option_3_name = Some(Some(value.into()));
        self
    }

    /// Takes `option_3_name` away.
    pub fn clear_option_3_name(mut self) -> Self {
        self.option_3_name = Some(None);
        self
    }

    /// The maker's number of the model.
    pub fn article(mut self, value: impl Into<String>) -> Self {
        self.article = Some(Some(value.into()));
        self
    }

    /// Takes `article` away.
    pub fn clear_article(mut self) -> Self {
        self.article = Some(None);
        self
    }

    /// One free line.
    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(Some(value.into()));
        self
    }

    /// Takes `detail` away.
    pub fn clear_detail(mut self) -> Self {
        self.detail = Some(None);
        self
    }

    /// The value you saw in a field. The till refuses the change when it is another one by now.
    pub fn expected(mut self, field: impl Into<String>, value: impl Into<Value>) -> Self {
        self.expected
            .get_or_insert_default()
            .insert(field.into(), value.into());
        self
    }
}

/// More variants for a group.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct VariantsAdd {
    /// The sizes, colours or packs.
    pub variants: Vec<VariantInput>,
}

impl VariantsAdd {
    /// With what it needs.
    pub fn new(variants: impl IntoIterator<Item = impl Into<VariantInput>>) -> Self {
        Self {
            variants: variants.into_iter().map(Into::into).collect(),
        }
    }
}

/// A new category.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct CategoryCreate {
    /// The shop it belongs to.
    pub shop_id: String,
    /// Its name.
    pub name: String,
    /// The Russian name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ru: Option<String>,
    /// The English name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_en: Option<String>,
    /// The category above it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    /// Small numbers come first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    /// Your own id of it: makes a link for the app of this key. Used again while the first one
    /// waits or lives, it is `conflict`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
}

impl CategoryCreate {
    /// With what it needs.
    pub fn new(shop_id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            shop_id: shop_id.into(),
            name: name.into(),
            name_ru: None,
            name_en: None,
            parent_id: None,
            sort_order: None,
            external_id: None,
        }
    }

    /// The Russian name.
    pub fn name_ru(mut self, value: impl Into<String>) -> Self {
        self.name_ru = Some(value.into());
        self
    }

    /// The English name.
    pub fn name_en(mut self, value: impl Into<String>) -> Self {
        self.name_en = Some(value.into());
        self
    }

    /// The category above it.
    pub fn parent_id(mut self, value: impl Into<String>) -> Self {
        self.parent_id = Some(value.into());
        self
    }

    /// Small numbers come first.
    pub fn sort_order(mut self, value: i64) -> Self {
        self.sort_order = Some(value);
        self
    }

    /// Your own id of it: makes a link for the app of this key. Used again while the first one
    /// waits or lives, it is `conflict`.
    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }
}

/// The fields to change; the others stay.
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[non_exhaustive]
pub struct CategoryUpdate {
    /// Its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The Russian name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ru: Option<Option<String>>,
    /// The English name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_en: Option<Option<String>>,
    /// The category above it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Option<String>>,
    /// Small numbers come first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    /// The values you saw, by field. The till refuses the change with an edit conflict when one is
    /// different by now. Left out: the values our cloud has, with the waiting changes on top.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<serde_json::Map<String, Value>>,
}

impl CategoryUpdate {
    /// Its name.
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// The Russian name.
    pub fn name_ru(mut self, value: impl Into<String>) -> Self {
        self.name_ru = Some(Some(value.into()));
        self
    }

    /// Takes `name_ru` away.
    pub fn clear_name_ru(mut self) -> Self {
        self.name_ru = Some(None);
        self
    }

    /// The English name.
    pub fn name_en(mut self, value: impl Into<String>) -> Self {
        self.name_en = Some(Some(value.into()));
        self
    }

    /// Takes `name_en` away.
    pub fn clear_name_en(mut self) -> Self {
        self.name_en = Some(None);
        self
    }

    /// The category above it.
    pub fn parent_id(mut self, value: impl Into<String>) -> Self {
        self.parent_id = Some(Some(value.into()));
        self
    }

    /// Takes `parent_id` away.
    pub fn clear_parent_id(mut self) -> Self {
        self.parent_id = Some(None);
        self
    }

    /// Small numbers come first.
    pub fn sort_order(mut self, value: i64) -> Self {
        self.sort_order = Some(value);
        self
    }

    /// The value you saw in a field. The till refuses the change when it is another one by now.
    pub fn expected(mut self, field: impl Into<String>, value: impl Into<Value>) -> Self {
        self.expected
            .get_or_insert_default()
            .insert(field.into(), value.into());
        self
    }
}

/// A new customer.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct CustomerCreate {
    /// The shop it belongs to.
    pub shop_id: String,
    /// Its name.
    pub name: String,
    /// The phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// A note.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl CustomerCreate {
    /// With what it needs.
    pub fn new(shop_id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            shop_id: shop_id.into(),
            name: name.into(),
            phone: None,
            note: None,
        }
    }

    /// The phone number.
    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    /// A note.
    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }
}

/// The fields to change; the others stay.
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[non_exhaustive]
pub struct CustomerUpdate {
    /// Its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<Option<String>>,
    /// A note.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<Option<String>>,
    /// Off: no longer used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    /// The values you saw, by field. The till refuses the change with an edit conflict when one is
    /// different by now. Left out: the values our cloud has, with the waiting changes on top.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<serde_json::Map<String, Value>>,
}

impl CustomerUpdate {
    /// Its name.
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// The phone number.
    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(Some(value.into()));
        self
    }

    /// Takes `phone` away.
    pub fn clear_phone(mut self) -> Self {
        self.phone = Some(None);
        self
    }

    /// A note.
    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(Some(value.into()));
        self
    }

    /// Takes `note` away.
    pub fn clear_note(mut self) -> Self {
        self.note = Some(None);
        self
    }

    /// Off: no longer used.
    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
        self
    }

    /// The value you saw in a field. The till refuses the change when it is another one by now.
    pub fn expected(mut self, field: impl Into<String>, value: impl Into<Value>) -> Self {
        self.expected
            .get_or_insert_default()
            .insert(field.into(), value.into());
        self
    }
}

/// Goods that came in or went out beside a sale. An amount, not a new level: two changes at once
/// add up.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct StockMoveCreate {
    /// The shop it belongs to.
    pub shop_id: String,
    /// The product.
    pub product_id: String,
    /// Above 0: comes in. Below 0: goes out. Never 0.
    pub qty_milli: i64,
    /// `found` only comes in, `supplier_return` only goes out; `other` needs a note.
    pub reason: StockMoveReason,
    /// A note.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl StockMoveCreate {
    /// With what it needs.
    pub fn new(
        shop_id: impl Into<String>,
        product_id: impl Into<String>,
        qty_milli: i64,
        reason: impl Into<StockMoveReason>,
    ) -> Self {
        Self {
            shop_id: shop_id.into(),
            product_id: product_id.into(),
            qty_milli,
            reason: reason.into(),
            note: None,
        }
    }

    /// A note.
    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }
}

/// An order for a shop. The goods are held at once; the shop accepts or refuses.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct OrderCreate {
    /// The shop it belongs to.
    pub shop_id: String,
    /// Your own number of the order. In one shop the same number is the same order; a try that
    /// ended `rejected` or `expired` frees it.
    pub external_ref: String,
    /// The lines.
    pub lines: Vec<OrderLineCreate>,
    /// Name of the customer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_name: Option<String>,
    /// Phone of the customer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_phone: Option<String>,
    /// The customer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,
    /// A note.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// When the customer wants it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promised_at: Option<String>,
    /// Until when the shop can answer and the goods are held. Default 24 hours, at most 7 days. An
    /// order the till did not see by then never arrives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// What comes to the shop through you and not at the till: paid by card in your app, or cash
    /// your courier collects. At most what the order costs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_externally_minor: Option<i64>,
}

impl OrderCreate {
    /// With what it needs.
    pub fn new(
        shop_id: impl Into<String>,
        external_ref: impl Into<String>,
        lines: impl IntoIterator<Item = impl Into<OrderLineCreate>>,
    ) -> Self {
        Self {
            shop_id: shop_id.into(),
            external_ref: external_ref.into(),
            lines: lines.into_iter().map(Into::into).collect(),
            customer_name: None,
            customer_phone: None,
            customer_id: None,
            note: None,
            promised_at: None,
            expires_at: None,
            paid_externally_minor: None,
        }
    }

    /// Name of the customer.
    pub fn customer_name(mut self, value: impl Into<String>) -> Self {
        self.customer_name = Some(value.into());
        self
    }

    /// Phone of the customer.
    pub fn customer_phone(mut self, value: impl Into<String>) -> Self {
        self.customer_phone = Some(value.into());
        self
    }

    /// The customer.
    pub fn customer_id(mut self, value: impl Into<String>) -> Self {
        self.customer_id = Some(value.into());
        self
    }

    /// A note.
    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    /// When the customer wants it.
    pub fn promised_at(mut self, value: impl Into<String>) -> Self {
        self.promised_at = Some(value.into());
        self
    }

    /// Until when the shop can answer and the goods are held. Default 24 hours, at most 7 days. An
    /// order the till did not see by then never arrives.
    pub fn expires_at(mut self, value: impl Into<String>) -> Self {
        self.expires_at = Some(value.into());
        self
    }

    /// What comes to the shop through you and not at the till: paid by card in your app, or cash
    /// your courier collects. At most what the order costs.
    pub fn paid_externally_minor(mut self, value: i64) -> Self {
        self.paid_externally_minor = Some(value);
        self
    }
}

/// One product. Delivery is one too: a product of the kind `service`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct OrderLineCreate {
    /// The product.
    pub product_id: String,
    /// Default: the name of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// How much: 1000 is one piece or one kilogram.
    pub qty_milli: i64,
    /// Default: today's price in the shop.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price_minor: Option<i64>,
    /// Off the whole line, for whole pieces. The shop sees the price after it; when that does not
    /// divide, the last piece is a line of its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_minor: Option<i64>,
}

impl OrderLineCreate {
    /// With what it needs.
    pub fn new(product_id: impl Into<String>, qty_milli: i64) -> Self {
        Self {
            product_id: product_id.into(),
            name: None,
            qty_milli,
            unit_price_minor: None,
            discount_minor: None,
        }
    }

    /// Default: the name of the product.
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Default: today's price in the shop.
    pub fn unit_price_minor(mut self, value: i64) -> Self {
        self.unit_price_minor = Some(value);
        self
    }

    /// Off the whole line, for whole pieces. The shop sees the price after it; when that does not
    /// divide, the last piece is a line of its own.
    pub fn discount_minor(mut self, value: i64) -> Self {
        self.discount_minor = Some(value);
        self
    }
}

/// Why.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct OrderCancel {
    /// The shop reads it.
    pub reason: String,
}

impl OrderCancel {
    /// With what it needs.
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

/// Your id for a thing of a shop.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct LinkPut {
    /// What it is, such as `product`.
    pub resource: LinkResource,
    /// Your id. One per app, resource and shop: the same id may name one product in each shop.
    pub external_id: String,
    /// The shop it belongs to.
    pub shop_id: String,
    /// Our id.
    pub id: String,
}

impl LinkPut {
    /// With what it needs.
    pub fn new(
        resource: impl Into<LinkResource>,
        external_id: impl Into<String>,
        shop_id: impl Into<String>,
        id: impl Into<String>,
    ) -> Self {
        Self {
            resource: resource.into(),
            external_id: external_id.into(),
            shop_id: shop_id.into(),
            id: id.into(),
        }
    }
}

/// A new webhook.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct WebhookCreate {
    /// Public https address, port 443 or 8443.
    pub url: String,
    /// Empty or left out: every event the key may see.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
}

impl WebhookCreate {
    /// With what it needs.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            events: None,
        }
    }

    /// Empty or left out: every event the key may see.
    pub fn events(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.events = Some(value.into_iter().map(Into::into).collect());
        self
    }
}

/// The fields to change.
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[non_exhaustive]
pub struct WebhookUpdate {
    /// Public https address, port 443 or 8443.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Empty: every event the key may see. Left out: stays as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
    /// Turn it off or on again. Turned on, it goes on where it stopped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}

impl WebhookUpdate {
    /// Public https address, port 443 or 8443.
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Empty: every event the key may see. Left out: stays as it is.
    pub fn events(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.events = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Turn it off or on again. Turned on, it goes on where it stopped.
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }
}

/// How the simulated till behaves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SandboxTill {
    /// Off: commands wait, as when a shop has no internet.
    pub is_online: bool,
    /// What it does with a new order.
    pub orders: SandboxOrders,
}

impl SandboxTill {
    /// With what it needs.
    pub fn new(is_online: bool, orders: impl Into<SandboxOrders>) -> Self {
        Self {
            is_online,
            orders: orders.into(),
        }
    }
}

/// What the simulated till sells.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SandboxSaleCreate {
    /// The shop it belongs to.
    pub shop_id: String,
    /// The lines.
    pub lines: Vec<SandboxSaleLine>,
}

impl SandboxSaleCreate {
    /// With what it needs.
    pub fn new(
        shop_id: impl Into<String>,
        lines: impl IntoIterator<Item = impl Into<SandboxSaleLine>>,
    ) -> Self {
        Self {
            shop_id: shop_id.into(),
            lines: lines.into_iter().map(Into::into).collect(),
        }
    }
}

/// One product of a simulated sale.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SandboxSaleLine {
    /// The product.
    pub product_id: String,
    /// How much: 1000 is one piece or one kilogram.
    pub qty_milli: i64,
}

impl SandboxSaleLine {
    /// With what it needs.
    pub fn new(product_id: impl Into<String>, qty_milli: i64) -> Self {
        Self {
            product_id: product_id.into(),
            qty_milli,
        }
    }
}
