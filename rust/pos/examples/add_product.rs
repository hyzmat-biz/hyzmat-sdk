//! `HYZMAT_POS_KEY=hzp_test_... cargo run -p hyzmat-pos --example add_product -- "Gök çaý" 2500`

use hyzmat_pos::{CommandStatus, HyzmatPos, ProductCreate};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let name = args.next().ok_or("pass a name")?;
    let price: i64 = args.next().ok_or("pass a price in 1/100 manat")?.parse()?;
    let pos = HyzmatPos::from_env()?;
    let shops = pos.shops().list().await?;
    let shop = shops.first().ok_or("this key sees no shop")?;
    let product = ProductCreate::new(&shop.id, name, price);
    let command = pos.products().create(product).await?;
    let done = pos.commands().wait_for(&command.id).await?;
    match (done.status, done.problem) {
        (CommandStatus::Done, _) => println!("In the shop: {}", done.target.id),
        (_, Some(problem)) => println!("The till said no: {}", problem.error),
        (status, None) => println!("The command is {status}"),
    }
    Ok(())
}
