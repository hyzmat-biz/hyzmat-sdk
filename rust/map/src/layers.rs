use hyzmat_core::{Call, HyzmatError, Page, Pager, reqwest, segment};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Geometry, HyzmatMap, LonLat};

hyzmat_core::string_enum! {
    /// Which geometries a layer holds.
    pub enum LayerKind {
        Point = "point",
        Line = "line",
        Polygon = "polygon",
        Mixed = "mixed",
    }
}

/// A named set of your own features.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Layer {
    /// `lyr_…` id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Features must match it.
    pub kind: LayerKind,
    /// Styling hints.
    pub style: Option<Value>,
    /// `pk_` keys may read it.
    pub public: bool,
    /// Properties searched by `q`.
    pub search_fields: Vec<String>,
    /// Number of features.
    pub feature_count: i64,
    /// RFC 3339 time.
    pub created_at: String,
    /// RFC 3339 time.
    pub updated_at: String,
}

hyzmat_core::params! {
    /// A new layer.
    pub struct LayerCreate {
        required {
            /// Name.
            name: String,
            /// Features must match it.
            kind: LayerKind,
        }
        into {
            /// Free-form styling hints, under 16 KB.
            style: Value,
        }
        optional {
            /// Whether `pk_` keys may read it.
            public: bool,
            /// Properties searched by `q`.
            search_fields: Vec<String>,
        }
    }
}

hyzmat_core::params! {
    /// Changes of a layer. Only what you set changes.
    pub struct LayerUpdate {
        into {
            /// Name.
            name: String,
            /// Free-form styling hints, under 16 KB.
            style: Value,
        }
        optional {
            /// Whether `pk_` keys may read it.
            public: bool,
            /// Properties searched by `q`.
            search_fields: Vec<String>,
        }
    }
}

/// A geometry with its properties.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Feature {
    /// Always `Feature`.
    pub r#type: String,
    /// `ftr_…` id.
    pub id: String,
    /// Geometry.
    pub geometry: Geometry,
    /// Your properties.
    pub properties: Value,
    /// Metres; only for `near` queries.
    pub distance_m: Option<f64>,
}

hyzmat_core::params! {
    /// A feature to add.
    #[serde(tag = "type", rename = "Feature")]
    pub struct FeatureInput {
        required {
            /// Geometry.
            geometry: Geometry,
        }
        into {
            /// Free JSON object, under 64 KB.
            properties: Value,
        }
    }
}

hyzmat_core::params! {
    /// Several features to add at once.
    #[serde(tag = "type", rename = "FeatureCollection")]
    pub struct FeatureCollectionInput {
        required {
            /// The features.
            features: Vec<FeatureInput>,
        }
    }
}

/// What [`Features::create`] adds: one feature or several.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum FeatureCreate {
    /// One feature.
    One(FeatureInput),
    /// A collection.
    Many(FeatureCollectionInput),
}

impl From<FeatureInput> for FeatureCreate {
    fn from(feature: FeatureInput) -> Self {
        Self::One(feature)
    }
}

impl From<Vec<FeatureInput>> for FeatureCreate {
    fn from(features: Vec<FeatureInput>) -> Self {
        Self::Many(FeatureCollectionInput::new(features))
    }
}

impl From<FeatureCollectionInput> for FeatureCreate {
    fn from(collection: FeatureCollectionInput) -> Self {
        Self::Many(collection)
    }
}

/// The ids of added features.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FeatureCreated {
    /// How many.
    pub created: i64,
    /// Their ids.
    pub ids: Vec<String>,
}

/// The answer of [`Features::create`]: the feature for one, the ids for a collection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreatedFeatures {
    /// One feature was added.
    One(Feature),
    /// Several features were added.
    Many(FeatureCreated),
}

/// A page of features.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FeaturePage {
    /// Always `FeatureCollection`.
    pub r#type: String,
    /// The features.
    pub features: Vec<Feature>,
    /// Pass as `after`; `None` on the last page and for `near`.
    pub next: Option<String>,
}

/// A whole layer as GeoJSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FeatureCollection {
    /// Always `FeatureCollection`.
    pub r#type: String,
    /// The features.
    pub features: Vec<Feature>,
}

hyzmat_core::params! {
    /// Which features, in the query string. Use at most one of `bbox`, `near`, `within`.
    pub struct ListFeatures {
        into {
            /// `[lon, lat]`; nearest first, with `distance_m`.
            near: LonLat,
            /// GeoJSON `Polygon` or `MultiPolygon` as text: pass a [`Geometry`].
            within: String,
            /// Prefix search over the layer's search fields, at most 8 words.
            q: String,
            /// `next` of the previous page.
            after: String,
        }
        optional {
            /// `[minLon, minLat, maxLon, maxLat]`.
            bbox: [f64; 4],
            /// Metres, with `near`.
            radius: f64,
            /// Page size.
            limit: u32,
            /// Simplify geometry for this zoom.
            simplify_z: u32,
        }
    }
}

hyzmat_core::params! {
    /// Which features, as a JSON body: for large areas. Use at most one of `bbox`, `near`, `within`.
    pub struct FeatureQuery {
        into {
            /// `[lon, lat]`; nearest first, with `distance_m`.
            near: LonLat,
            /// GeoJSON `Polygon`, `MultiPolygon` or a `Feature` holding one: pass a [`Geometry`].
            within: Value,
            /// Prefix search over the layer's search fields, at most 8 words.
            q: String,
            /// `next` of the previous page.
            after: String,
        }
        optional {
            /// `[minLon, minLat, maxLon, maxLat]`.
            bbox: [f64; 4],
            /// Metres, with `near`.
            radius: f64,
            /// Page size.
            limit: u32,
            /// Simplify geometry for this zoom.
            simplify_z: u32,
        }
    }
}

hyzmat_core::params! {
    /// The new content of a feature.
    pub struct FeatureReplace {
        required {
            /// Geometry.
            geometry: Geometry,
        }
        into {
            /// Free JSON object, under 64 KB.
            properties: Value,
        }
    }
}

hyzmat_core::params! {
    /// Changes of a feature. Only what you set changes.
    pub struct FeaturePatch {
        into {
            /// Geometry.
            geometry: Geometry,
            /// Merged key by key; a `null` value removes the key.
            properties: Value,
        }
    }
}

/// The file type of an import.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImportFormat {
    /// A GeoJSON file.
    GeoJson,
    /// A CSV file.
    Csv,
}

/// The result of an import.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Imported {
    /// Number of features added.
    pub imported: i64,
}

impl HyzmatMap {
    /// Layers of your own features.
    pub fn layers(&self) -> Layers<'_> {
        Layers { map: self }
    }

    /// The features of a layer.
    pub fn features(&self) -> Features<'_> {
        Features { map: self }
    }
}

/// Layers of your own features.
#[derive(Debug, Clone, Copy)]
pub struct Layers<'a> {
    map: &'a HyzmatMap,
}

impl Layers<'_> {
    async fn path(&self, id: &str) -> Result<String, HyzmatError> {
        self.map
            .project_path(&format!("/layers/{}", segment(id)))
            .await
    }

    /// List layers.
    pub async fn list(&self) -> Result<Vec<Layer>, HyzmatError> {
        let path = self.map.project_path("/layers").await?;
        self.map.core.json(Call::get(path)).await
    }

    /// Create a layer.
    pub async fn create(&self, layer: LayerCreate) -> Result<Layer, HyzmatError> {
        let path = self.map.project_path("/layers").await?;
        self.map.core.json(Call::post(path).json(&layer)?).await
    }

    /// Get a layer.
    pub async fn get(&self, id: &str) -> Result<Layer, HyzmatError> {
        let path = self.path(id).await?;
        self.map.core.json(Call::get(path)).await
    }

    /// Change a layer.
    pub async fn update(&self, id: &str, changes: LayerUpdate) -> Result<Layer, HyzmatError> {
        let path = self.path(id).await?;
        self.map.core.json(Call::patch(path).json(&changes)?).await
    }

    /// Delete a layer and its features.
    pub async fn delete(&self, id: &str) -> Result<(), HyzmatError> {
        let path = self.path(id).await?;
        self.map.core.empty(Call::delete(path)).await
    }
}

/// The features of a layer.
#[derive(Debug, Clone, Copy)]
pub struct Features<'a> {
    map: &'a HyzmatMap,
}

impl Features<'_> {
    async fn path(&self, layer: &str, rest: &str) -> Result<String, HyzmatError> {
        self.map
            .project_path(&format!("/layers/{}{rest}", segment(layer)))
            .await
    }

    async fn item(&self, layer: &str, id: &str) -> Result<String, HyzmatError> {
        self.path(layer, &format!("/features/{}", segment(id)))
            .await
    }

    /// One page of the features of a layer, filtered or searched.
    pub async fn list(
        &self,
        layer: &str,
        params: ListFeatures,
    ) -> Result<FeaturePage, HyzmatError> {
        let path = self.path(layer, "/features").await?;
        self.map.core.json(Call::get(path).query(&params)?).await
    }

    /// All features of [`list`](Self::list), page by page.
    pub fn iterate(&self, layer: &str, params: ListFeatures) -> Pager<Feature> {
        let map = self.map.clone();
        let layer = layer.to_owned();
        Pager::new(params.after.clone(), move |cursor| {
            let map = map.clone();
            let layer = layer.clone();
            let mut params = params.clone();
            params.after = cursor;
            async move {
                let page = map.features().list(&layer, params).await?;
                Ok::<_, HyzmatError>(Page {
                    items: page.features,
                    next: page.next,
                })
            }
        })
    }

    /// Add one feature, or a `Vec` of them.
    pub async fn create(
        &self,
        layer: &str,
        features: impl Into<FeatureCreate>,
    ) -> Result<CreatedFeatures, HyzmatError> {
        let path = self.path(layer, "/features").await?;
        let call = Call::post(path).json(&features.into())?;
        self.map.core.json(call).await
    }

    /// Search features with a JSON body.
    pub async fn query(
        &self,
        layer: &str,
        query: FeatureQuery,
    ) -> Result<FeaturePage, HyzmatError> {
        let path = self.path(layer, "/features/query").await?;
        self.map.core.json(Call::post(path).json(&query)?).await
    }

    /// Get a feature.
    pub async fn get(&self, layer: &str, id: &str) -> Result<Feature, HyzmatError> {
        let path = self.item(layer, id).await?;
        self.map.core.json(Call::get(path)).await
    }

    /// Replace a feature.
    pub async fn replace(
        &self,
        layer: &str,
        id: &str,
        feature: FeatureReplace,
    ) -> Result<Feature, HyzmatError> {
        let path = self.item(layer, id).await?;
        self.map.core.json(Call::put(path).json(&feature)?).await
    }

    /// Change a feature.
    pub async fn update(
        &self,
        layer: &str,
        id: &str,
        changes: FeaturePatch,
    ) -> Result<Feature, HyzmatError> {
        let path = self.item(layer, id).await?;
        self.map.core.json(Call::patch(path).json(&changes)?).await
    }

    /// Delete a feature.
    pub async fn delete(&self, layer: &str, id: &str) -> Result<(), HyzmatError> {
        let path = self.item(layer, id).await?;
        self.map.core.empty(Call::delete(path)).await
    }

    /// Import a GeoJSON or CSV file into a layer: text, bytes or a stream.
    pub async fn import_data(
        &self,
        layer: &str,
        data: impl Into<reqwest::Body>,
        format: ImportFormat,
    ) -> Result<Imported, HyzmatError> {
        let (name, content_type) = match format {
            ImportFormat::GeoJson => ("geojson", "application/geo+json"),
            ImportFormat::Csv => ("csv", "text/csv"),
        };
        let path = self.path(layer, "/import").await?;
        let call = Call::post(path)
            .query(&serde_json::json!({ "format": name }))?
            .body(data, content_type);
        self.map.core.json(call).await
    }

    /// Download a layer as GeoJSON.
    pub async fn export(&self, layer: &str) -> Result<FeatureCollection, HyzmatError> {
        let path = self.path(layer, "/export").await?;
        self.map.core.json(Call::get(path)).await
    }
}
