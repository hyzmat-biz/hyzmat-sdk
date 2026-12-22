//! `HYZMAT_OTA_TOKEN=... cargo run -p hyzmat-ota --example push -- shop "Salam!"`

use hyzmat_ota::{HyzmatOta, PushKind, PushSendRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let app = args.next().ok_or("pass an app slug")?;
    let text = args.next().ok_or("pass a text")?;

    let ota = HyzmatOta::from_env()?;
    let push = PushSendRequest::new(app, PushKind::Visible).title(text);
    let sent = ota.push().send(push).await?;
    println!("campaign {}", sent.campaign_id);
    Ok(())
}
