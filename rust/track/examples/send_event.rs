//! `HYZMAT_TRACK_KEY=htk_... cargo run -p hyzmat-track --example send_event -- order_paid`

use hyzmat_track::{HyzmatTrack, ServerEvent};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let name = std::env::args().nth(1).ok_or("pass an event name")?;
    let track = HyzmatTrack::from_env()?;
    let answer = track.events().send(ServerEvent::new(name)).await?;
    println!("accepted {}", answer.accepted);
    Ok(())
}
