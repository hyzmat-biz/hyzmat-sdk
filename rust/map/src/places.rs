use hyzmat_core::{Call, HyzmatError};
use serde::{Deserialize, Serialize};

use crate::{Geometry, HyzmatMap, Lang};

hyzmat_core::string_enum! {
    /// What a search result is.
    pub enum PlaceKind {
        Admin = "admin",
        Place = "place",
        Street = "street",
        Water = "water",
        Poi = "poi",
        Building = "building",
        Address = "address",
    }
}

hyzmat_core::string_enum! {
    /// The kind of an administrative area.
    pub enum AreaKind {
        Velayat = "velayat",
        City = "city",
        Etrap = "etrap",
        Mikrorayon = "mikrorayon",
    }
}

/// An area around a result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AdminName {
    /// OSM `admin_level`.
    pub level: i64,
    /// Name.
    pub name: String,
    /// Stable area id (OSM relation).
    pub id: i64,
    /// Kind of area.
    pub kind: Option<AreaKind>,
    /// The area it lies in.
    pub parent_id: Option<i64>,
}

/// A good spot to pick someone up.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PickupPoint {
    /// `pkp_…` id.
    pub id: String,
    /// OSM element of the place it belongs to.
    pub place: String,
    /// Name.
    pub name: Option<String>,
    /// Kind.
    pub kind: String,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
    /// The travel profile it suits.
    pub profile_hint: Option<String>,
    /// Metres.
    pub distance_m: Option<f64>,
}

/// A place or address.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Place {
    /// OSM element (`n123`, `w123`, `r123`) or an alias id.
    pub id: String,
    /// What it is.
    pub kind: PlaceKind,
    /// OSM tag such as `place=city` or `amenity=pharmacy`.
    pub category: String,
    /// Group of the category.
    pub group: Option<String>,
    /// Name.
    pub name: Option<String>,
    /// House number.
    pub housenumber: Option<String>,
    /// Street.
    pub street: Option<String>,
    /// Ready-to-show one line.
    pub label: String,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
    /// Areas around the result, smallest first.
    pub admin: Vec<AdminName>,
    /// Metres from `near`; only when `near` is given.
    pub distance_m: Option<f64>,
    /// The custom name that matched.
    pub alias: Option<String>,
    /// Pickup points.
    pub pickup_points: Option<Vec<PickupPoint>>,
}

/// Search results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SearchResults {
    /// The places, best first.
    pub results: Vec<Place>,
    /// Present and true when giving `near` would help.
    pub near_hint: Option<bool>,
}

/// A name and how far it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NamedDistance {
    /// Name.
    pub name: String,
    /// Metres.
    pub distance_m: f64,
}

/// The parts of an address.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AddressParts {
    /// City.
    pub city: Option<String>,
    /// Etrap.
    pub etrap: Option<String>,
    /// Mikrorayon.
    pub mikrorayon: Option<String>,
    /// Street.
    pub street: Option<String>,
    /// House number.
    pub house: Option<String>,
    /// A known place nearby.
    pub landmark: Option<NamedDistance>,
}

/// The address of a point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Reverse {
    /// Full line.
    pub label: String,
    /// Short line.
    pub short_label: String,
    /// The parts.
    pub parts: AddressParts,
    /// The place at the point.
    pub place: Option<Place>,
    /// The nearest street.
    pub street: Option<NamedDistance>,
    /// Areas around the point, smallest first.
    pub admin: Vec<AdminName>,
}

/// A velayat, city, etrap or mikrorayon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AdminArea {
    /// Area id.
    pub id: i64,
    /// OSM `admin_level`.
    pub level: i64,
    /// Kind of area.
    pub kind: AreaKind,
    /// The area it lies in.
    pub parent_id: Option<i64>,
    /// Name in `lang`.
    pub name: String,
    /// Turkmen name.
    pub name_tk: String,
    /// Russian name.
    pub name_ru: String,
    /// English name.
    pub name_en: String,
    /// Latitude.
    pub lat: f64,
    /// Longitude (note: `lng`, not `lon`).
    pub lng: f64,
    /// `[minLon, minLat, maxLon, maxLat]`.
    pub bbox: Vec<f64>,
}

/// A list of areas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AreaList {
    /// The areas.
    pub results: Vec<AdminArea>,
}

hyzmat_core::params! {
    /// What to search for.
    pub struct GeocodeParams {
        required {
            /// The search text.
            q: String,
        }
        into {
            /// `lat,lon`, latitude first: pass a [`LatLon`](crate::LatLon). Closer results rank higher.
            near: String,
            /// Comma list of `admin`, `place`, `street`, `water`, `poi`, `building`, `address`.
            kind: String,
        }
        optional {
            /// Most results.
            limit: u32,
            /// Language of names and texts.
            lang: Lang,
        }
    }
}

hyzmat_core::params! {
    /// Suggestions while the user types.
    pub struct AutocompleteParams {
        required {
            /// The text typed so far.
            q: String,
        }
        into {
            /// `lat,lon`, latitude first: pass a [`LatLon`](crate::LatLon). Closer results rank higher.
            near: String,
            /// City name in any language, to keep results there.
            city: String,
        }
        optional {
            /// Most results.
            limit: u32,
            /// Language of names and texts.
            lang: Lang,
        }
    }
}

hyzmat_core::params! {
    /// The point to name.
    pub struct ReverseParams {
        required {
            /// Latitude.
            lat: f64,
            /// Longitude.
            lon: f64,
        }
        optional {
            /// Language of names and texts.
            lang: Lang,
            /// Search radius in metres.
            radius: u32,
        }
    }
}

hyzmat_core::params! {
    /// Which popular places.
    pub struct PopularPlacesParams {
        required {
            /// City name in any language.
            city: String,
        }
        optional {
            /// Most results.
            limit: u32,
            /// Language of names and texts.
            lang: Lang,
        }
    }
}

hyzmat_core::params! {
    /// The search result the user picked.
    pub struct SelectPlace {
        required {
            /// `id` of the result.
            id: String,
        }
    }
}

hyzmat_core::params! {
    /// Which areas.
    pub struct ListAreas {
        optional {
            /// OSM `admin_level`, for example 4 for velayats.
            level: u32,
            /// Only direct children of this area id.
            parent: i64,
            /// Language of names and texts.
            lang: Lang,
        }
    }
}

hyzmat_core::params! {
    /// How exact a boundary should be.
    pub struct AreaGeometryParams {
        optional {
            /// Tolerance in degrees; 0.001 is about 100 m.
            simplify: f64,
        }
    }
}

impl HyzmatMap {
    /// Search places and addresses.
    pub async fn geocode(&self, params: GeocodeParams) -> Result<SearchResults, HyzmatError> {
        let call = Call::get("/api/v1/geocode").query(&params)?;
        self.core.json(call).await
    }

    /// Suggest places while the user types.
    pub async fn autocomplete(
        &self,
        params: AutocompleteParams,
    ) -> Result<SearchResults, HyzmatError> {
        let call = Call::get("/api/v1/autocomplete").query(&params)?;
        self.core.json(call).await
    }

    /// Address of a point.
    pub async fn reverse(&self, params: ReverseParams) -> Result<Reverse, HyzmatError> {
        let call = Call::get("/api/v1/reverse").query(&params)?;
        self.core.json(call).await
    }

    /// Popular places and picked search results.
    pub fn places(&self) -> Places<'_> {
        Places { map: self }
    }

    /// Velayats, cities, etraps and mikrorayons.
    pub fn areas(&self) -> Areas<'_> {
        Areas { map: self }
    }
}

/// Popular places and picked search results.
#[derive(Debug, Clone, Copy)]
pub struct Places<'a> {
    map: &'a HyzmatMap,
}

impl Places<'_> {
    /// Popular places of a city.
    pub async fn popular(&self, params: PopularPlacesParams) -> Result<SearchResults, HyzmatError> {
        let call = Call::get("/api/v1/places/popular").query(&params)?;
        self.map.core.json(call).await
    }

    /// Tell us which result the user picked.
    pub async fn select(&self, place: SelectPlace) -> Result<(), HyzmatError> {
        let call = Call::post("/api/v1/geocode/select").json(&place)?;
        self.map.core.empty(call).await
    }
}

/// Velayats, cities, etraps and mikrorayons.
#[derive(Debug, Clone, Copy)]
pub struct Areas<'a> {
    map: &'a HyzmatMap,
}

impl Areas<'_> {
    /// List the areas.
    pub async fn list(&self, params: ListAreas) -> Result<AreaList, HyzmatError> {
        let call = Call::get("/api/v1/admin").query(&params)?;
        self.map.core.json(call).await
    }

    /// Boundary of one area.
    pub async fn geometry(
        &self,
        id: i64,
        params: AreaGeometryParams,
    ) -> Result<Geometry, HyzmatError> {
        let call = Call::get(format!("/api/v1/admin/{id}/geometry")).query(&params)?;
        self.map.core.json(call).await
    }
}
