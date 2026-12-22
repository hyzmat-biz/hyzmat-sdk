//! `HYZMAT_SMS_KEY=sk_... cargo run -p hyzmat-sms --example send_sms -- +99361234567`

use hyzmat_sms::{HyzmatSms, SendMessage};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let to = std::env::args().nth(1).ok_or("pass a phone number")?;
    let sms = HyzmatSms::from_env()?;
    let message = sms.messages().send(SendMessage::new(to, "Salam!")).await?;
    println!("{} is {}", message.id, message.status);
    Ok(())
}
