//! `HYZMAT_MAP_KEY=sk_... cargo run -p hyzmat-map --example route -- Dermanhana`

use hyzmat_map::{GeocodeParams, HyzmatMap, RouteRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let query = std::env::args().nth(1).ok_or("pass a place to search")?;
    let map = HyzmatMap::from_env()?;
    let found = map.geocode(GeocodeParams::new(query)).await?;
    let place = found.results.first().ok_or("nothing found")?;

    let start = [58.3261, 37.9601];
    let route = map
        .route(RouteRequest::new([start, [place.lon, place.lat]]))
        .await?;
    println!(
        "{}: {:.1} km, {:.0} min",
        place.label,
        route.distance_m / 1000.0,
        route.duration_s / 60.0
    );
    Ok(())
}
