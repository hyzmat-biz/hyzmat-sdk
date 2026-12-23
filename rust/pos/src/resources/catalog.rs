use hyzmat_core::{Call, HyzmatError, segment};

use super::{Handle, lists, own_key};
use crate::{
    Category, CategoryCreate, CategoryUpdate, Command, Customer, CustomerCreate, CustomerUpdate,
    ListCategories, ListCustomers, ListProductGroups, ListProducts, Product, ProductCreate,
    ProductGroup, ProductGroupCreate, ProductGroupUpdate, ProductUpdate, VariantsAdd,
};

/// `get`, `create`, `update` and `delete` of a resource.
macro_rules! things {
    ($path:literal, $item:ty, $create:ty, $update:ty) => {
        /// One of them.
        pub async fn get(&self, id: &str) -> Result<$item, HyzmatError> {
            self.0
                .get(format!(concat!($path, "/{}"), segment(id)))
                .await
        }

        /// Asks the till to make a new one. `target.id` of the answer is its id, known at once.
        pub async fn create(&self, body: $create) -> Result<Command, HyzmatError> {
            self.0.write(Call::post($path).json(&body)?).await
        }

        /// Asks the till to change the given fields.
        pub async fn update(&self, id: &str, changes: $update) -> Result<Command, HyzmatError> {
            let path = format!(concat!($path, "/{}"), segment(id));
            self.0.write(Call::patch(path).json(&changes)?).await
        }

        /// Asks the till to delete it.
        pub async fn delete(&self, id: &str) -> Result<Command, HyzmatError> {
            let path = format!(concat!($path, "/{}"), segment(id));
            self.0.write(Call::delete(path)).await
        }
    };
}

/// The products of the shops.
#[derive(Debug, Clone)]
pub struct Products<'a>(pub(crate) Handle<'a>);

impl Products<'_> {
    own_key!();
    lists!("/products", Product, ListProducts);
    things!("/products", Product, ProductCreate, ProductUpdate);

    /// The picture. `photo_sha256` of the product says when it is another one.
    pub async fn photo(&self, id: &str) -> Result<Vec<u8>, HyzmatError> {
        let path = format!("/products/{}/photo", segment(id));
        self.0.core.bytes(Call::get(path)).await
    }

    /// Gives the product a picture of up to 2 MB. `content_type` is `image/jpeg` or `image/png`.
    pub async fn set_photo(
        &self,
        id: &str,
        photo: impl Into<Vec<u8>>,
        content_type: &str,
    ) -> Result<Command, HyzmatError> {
        let path = format!("/products/{}/photo", segment(id));
        let call = Call::put(path).body(photo.into(), content_type);
        self.0.write(call).await
    }
}

/// Models in several sizes, colours or packs. Their variants are products.
#[derive(Debug, Clone)]
pub struct ProductGroups<'a>(pub(crate) Handle<'a>);

impl ProductGroups<'_> {
    own_key!();
    lists!("/product-groups", ProductGroup, ListProductGroups);
    things!(
        "/product-groups",
        ProductGroup,
        ProductGroupCreate,
        ProductGroupUpdate
    );

    /// The picture of the group.
    pub async fn photo(&self, id: &str) -> Result<Vec<u8>, HyzmatError> {
        let path = format!("/product-groups/{}/photo", segment(id));
        self.0.core.bytes(Call::get(path)).await
    }

    /// Asks the till for more sizes, colours or packs of the group.
    pub async fn add_variants(&self, id: &str, body: VariantsAdd) -> Result<Command, HyzmatError> {
        let path = format!("/product-groups/{}/variants", segment(id));
        self.0.write(Call::post(path).json(&body)?).await
    }
}

/// The categories of the products.
#[derive(Debug, Clone)]
pub struct Categories<'a>(pub(crate) Handle<'a>);

impl Categories<'_> {
    own_key!();
    lists!("/categories", Category, ListCategories);
    things!("/categories", Category, CategoryCreate, CategoryUpdate);
}

/// The customers of the shops.
#[derive(Debug, Clone)]
pub struct Customers<'a>(pub(crate) Handle<'a>);

impl Customers<'_> {
    own_key!();
    lists!("/customers", Customer, ListCustomers);
    things!("/customers", Customer, CustomerCreate, CustomerUpdate);
}
