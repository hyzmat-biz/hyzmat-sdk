//! What a list is asked for.

use serde::Serialize;

use crate::{LinkResource, OrderState};

/// Which products to list.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ListProducts {
    /// Only this shop.
    pub shop_id: Option<String>,
    /// Only these, up to 100.
    pub ids: Option<Vec<String>>,
    /// The product with this code.
    pub barcode: Option<String>,
    /// The product with the shop's own code.
    pub sku: Option<String>,
    /// The variants of a group.
    pub group_id: Option<String>,
    /// The products of a category.
    pub category_id: Option<String>,
    /// How many on a page: 1 to 200, 100 when unset.
    pub limit: Option<i64>,
    /// `next_cursor` of the page before.
    pub cursor: Option<String>,
}

impl ListProducts {
    /// Only this shop.
    pub fn shop_id(mut self, value: impl Into<String>) -> Self {
        self.shop_id = Some(value.into());
        self
    }

    /// Only these, up to 100.
    pub fn ids(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ids = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// The product with this code.
    pub fn barcode(mut self, value: impl Into<String>) -> Self {
        self.barcode = Some(value.into());
        self
    }

    /// The product with the shop's own code.
    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    /// The variants of a group.
    pub fn group_id(mut self, value: impl Into<String>) -> Self {
        self.group_id = Some(value.into());
        self
    }

    /// The products of a category.
    pub fn category_id(mut self, value: impl Into<String>) -> Self {
        self.category_id = Some(value.into());
        self
    }

    /// How many on a page: 1 to 200, 100 when unset.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// `next_cursor` of the page before.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// Which groups to list.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ListProductGroups {
    /// Only this shop.
    pub shop_id: Option<String>,
    /// Only these, up to 100.
    pub ids: Option<Vec<String>>,
    /// How many on a page: 1 to 200, 100 when unset.
    pub limit: Option<i64>,
    /// `next_cursor` of the page before.
    pub cursor: Option<String>,
}

impl ListProductGroups {
    /// Only this shop.
    pub fn shop_id(mut self, value: impl Into<String>) -> Self {
        self.shop_id = Some(value.into());
        self
    }

    /// Only these, up to 100.
    pub fn ids(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ids = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// How many on a page: 1 to 200, 100 when unset.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// `next_cursor` of the page before.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// Which categories to list.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ListCategories {
    /// Only this shop.
    pub shop_id: Option<String>,
    /// Only these, up to 100.
    pub ids: Option<Vec<String>>,
    /// How many on a page: 1 to 200, 100 when unset.
    pub limit: Option<i64>,
    /// `next_cursor` of the page before.
    pub cursor: Option<String>,
}

impl ListCategories {
    /// Only this shop.
    pub fn shop_id(mut self, value: impl Into<String>) -> Self {
        self.shop_id = Some(value.into());
        self
    }

    /// Only these, up to 100.
    pub fn ids(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ids = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// How many on a page: 1 to 200, 100 when unset.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// `next_cursor` of the page before.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// Which customers to list.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ListCustomers {
    /// Only this shop.
    pub shop_id: Option<String>,
    /// Only these, up to 100.
    pub ids: Option<Vec<String>>,
    /// The customer with this number.
    pub phone: Option<String>,
    /// How many on a page: 1 to 200, 100 when unset.
    pub limit: Option<i64>,
    /// `next_cursor` of the page before.
    pub cursor: Option<String>,
}

impl ListCustomers {
    /// Only this shop.
    pub fn shop_id(mut self, value: impl Into<String>) -> Self {
        self.shop_id = Some(value.into());
        self
    }

    /// Only these, up to 100.
    pub fn ids(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ids = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// The customer with this number.
    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    /// How many on a page: 1 to 200, 100 when unset.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// `next_cursor` of the page before.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// Which stock levels to list.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ListStock {
    /// Only this shop.
    pub shop_id: Option<String>,
    /// Only these products, up to 100.
    pub ids: Option<Vec<String>>,
    /// How many on a page: 1 to 200, 100 when unset.
    pub limit: Option<i64>,
    /// `next_cursor` of the page before.
    pub cursor: Option<String>,
}

impl ListStock {
    /// Only this shop.
    pub fn shop_id(mut self, value: impl Into<String>) -> Self {
        self.shop_id = Some(value.into());
        self
    }

    /// Only these products, up to 100.
    pub fn ids(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ids = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// How many on a page: 1 to 200, 100 when unset.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// `next_cursor` of the page before.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// Which sales to list.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ListSales {
    /// Only this shop.
    pub shop_id: Option<String>,
    /// Only these, up to 100.
    pub ids: Option<Vec<String>>,
    /// Completed at this time or later.
    pub from: Option<String>,
    /// Completed before this time.
    pub to: Option<String>,
    /// The newest first.
    pub newest: Option<bool>,
    /// How many on a page: 1 to 200, 100 when unset.
    pub limit: Option<i64>,
    /// `next_cursor` of the page before.
    pub cursor: Option<String>,
}

impl ListSales {
    /// Only this shop.
    pub fn shop_id(mut self, value: impl Into<String>) -> Self {
        self.shop_id = Some(value.into());
        self
    }

    /// Only these, up to 100.
    pub fn ids(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ids = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Completed at this time or later.
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    /// Completed before this time.
    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// The newest first.
    pub fn newest(mut self, value: bool) -> Self {
        self.newest = Some(value);
        self
    }

    /// How many on a page: 1 to 200, 100 when unset.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// `next_cursor` of the page before.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// Which refunds to list.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ListRefunds {
    /// Only this shop.
    pub shop_id: Option<String>,
    /// Only these, up to 100.
    pub ids: Option<Vec<String>>,
    /// The refunds of one sale.
    pub sale_id: Option<String>,
    /// Given back at this time or later.
    pub from: Option<String>,
    /// Given back before this time.
    pub to: Option<String>,
    /// The newest first.
    pub newest: Option<bool>,
    /// How many on a page: 1 to 200, 100 when unset.
    pub limit: Option<i64>,
    /// `next_cursor` of the page before.
    pub cursor: Option<String>,
}

impl ListRefunds {
    /// Only this shop.
    pub fn shop_id(mut self, value: impl Into<String>) -> Self {
        self.shop_id = Some(value.into());
        self
    }

    /// Only these, up to 100.
    pub fn ids(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ids = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// The refunds of one sale.
    pub fn sale_id(mut self, value: impl Into<String>) -> Self {
        self.sale_id = Some(value.into());
        self
    }

    /// Given back at this time or later.
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    /// Given back before this time.
    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// The newest first.
    pub fn newest(mut self, value: bool) -> Self {
        self.newest = Some(value);
        self
    }

    /// How many on a page: 1 to 200, 100 when unset.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// `next_cursor` of the page before.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// Which orders to list.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ListOrders {
    /// Only this shop.
    pub shop_id: Option<String>,
    /// Only these, up to 100.
    pub ids: Option<Vec<String>>,
    /// Only orders in this state.
    pub state: Option<OrderState>,
    /// Your own number.
    pub external_ref: Option<String>,
    /// Ordered at this time or later.
    pub from: Option<String>,
    /// Ordered before this time.
    pub to: Option<String>,
    /// The newest first.
    pub newest: Option<bool>,
    /// How many on a page: 1 to 200, 100 when unset.
    pub limit: Option<i64>,
    /// `next_cursor` of the page before.
    pub cursor: Option<String>,
}

impl ListOrders {
    /// Only this shop.
    pub fn shop_id(mut self, value: impl Into<String>) -> Self {
        self.shop_id = Some(value.into());
        self
    }

    /// Only these, up to 100.
    pub fn ids(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ids = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Only orders in this state.
    pub fn state(mut self, value: impl Into<OrderState>) -> Self {
        self.state = Some(value.into());
        self
    }

    /// Your own number.
    pub fn external_ref(mut self, value: impl Into<String>) -> Self {
        self.external_ref = Some(value.into());
        self
    }

    /// Ordered at this time or later.
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    /// Ordered before this time.
    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// The newest first.
    pub fn newest(mut self, value: bool) -> Self {
        self.newest = Some(value);
        self
    }

    /// How many on a page: 1 to 200, 100 when unset.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// `next_cursor` of the page before.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// Which changes to read.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ListChanges {
    /// `next_cursor` of the last answer.
    pub cursor: Option<String>,
    /// Only this shop.
    pub shop_id: Option<String>,
    /// How many on a page: 1 to 200, 100 when unset.
    pub limit: Option<i64>,
}

impl ListChanges {
    /// `next_cursor` of the last answer.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Only this shop.
    pub fn shop_id(mut self, value: impl Into<String>) -> Self {
        self.shop_id = Some(value.into());
        self
    }

    /// How many on a page: 1 to 200, 100 when unset.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
}

/// Which commands to list.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ListCommands {
    /// Only this shop.
    pub shop_id: Option<String>,
    /// Only those the till has not answered.
    pub waiting: Option<bool>,
    /// How many on a page: 1 to 200, 100 when unset.
    pub limit: Option<i64>,
    /// `next_cursor` of the page before.
    pub cursor: Option<String>,
}

impl ListCommands {
    /// Only this shop.
    pub fn shop_id(mut self, value: impl Into<String>) -> Self {
        self.shop_id = Some(value.into());
        self
    }

    /// Only those the till has not answered.
    pub fn waiting(mut self, value: bool) -> Self {
        self.waiting = Some(value);
        self
    }

    /// How many on a page: 1 to 200, 100 when unset.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// `next_cursor` of the page before.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// Which links to list.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ListLinks {
    /// Only this shop.
    pub shop_id: Option<String>,
    /// Only links to this kind of thing.
    pub resource: Option<LinkResource>,
    /// The link of your own id.
    pub external_id: Option<String>,
    /// The links of our id.
    pub id: Option<String>,
    /// How many on a page: 1 to 200, 100 when unset.
    pub limit: Option<i64>,
    /// `next_cursor` of the page before.
    pub cursor: Option<String>,
}

impl ListLinks {
    /// Only this shop.
    pub fn shop_id(mut self, value: impl Into<String>) -> Self {
        self.shop_id = Some(value.into());
        self
    }

    /// Only links to this kind of thing.
    pub fn resource(mut self, value: impl Into<LinkResource>) -> Self {
        self.resource = Some(value.into());
        self
    }

    /// The link of your own id.
    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    /// The links of our id.
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// How many on a page: 1 to 200, 100 when unset.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// `next_cursor` of the page before.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}
