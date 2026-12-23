# hyzmat-pos

Read and change the shops that run on [Hyzmat POS](https://pos.hyzmat.biz): products, stock, sales, customers and online orders.

## Install

```sh
cargo add hyzmat-pos
cargo add tokio --features macros,rt-multi-thread
```

Rust 1.88 or newer.

## Quick start

```rust,no_run
use hyzmat_pos::{CommandStatus, HyzmatPos, ProductCreate};

#[tokio::main]
async fn main() -> Result<(), hyzmat_pos::HyzmatError> {
    let pos = HyzmatPos::from_env()?; // reads HYZMAT_POS_KEY
    let shop = &pos.shops().list().await?[0];
    let command = pos.products().create(ProductCreate::new(&shop.id, "Gök çaý", 2500)).await?;

    let done = pos.commands().wait_for(&command.id).await?;
    if done.status == CommandStatus::Done {
        println!("In the shop: {}", done.target.id);
    } else {
        println!("{}: {:?}", done.status, done.problem);
    }
    Ok(())
}
```

Or pass the key yourself: `HyzmatPos::new("hzp_...")?`.

The till in the shop decides, so every change is a `Command`. `wait_for` asks until the till has
answered: `Done`, `Rejected` or `Expired`. After its time (60 s) the command may still be `Waiting`:
the till is off and does it when it is back.

Money is in `*_minor` (1/100 manat), quantities are in `*_milli` (1000 is one piece or one kilogram).

Every change has its own `Idempotency-Key`, so a retry never does it twice. Set your own to make a
whole job safe to repeat: `pos.products().idempotency_key("price-list-42").update(id, changes)`.

In an update, a field you do not set stays as it is. `clear_…` empties it:
`ProductUpdate::default().price_minor(2600).clear_brand()`.

A key that starts with `hzp_test_` talks to a sandbox with a simulated till. `pos.sandbox()` turns it
off and on and sells things.

## Take an online order

```rust,ignore
let order = OrderCreate::new(shop_id, "web-1042", [OrderLineCreate::new(product_id, 2000)])
    .customer_name("Aman")
    .customer_phone("+99361234567");
match pos.orders().create(order).await {
    Ok(command) => println!("The goods are kept: {}", command.target.id),
    Err(error) if error.code() == "out_of_stock" => {
        println!("Too few: {:?}", error.body().map(|body| &body["items"]));
    }
    Err(error) => return Err(error),
}
```

The shop accepts the order at the till. Follow it with the events `order.changed` or with
`pos.orders().get(id)`.

## Lists

`list` gives one page, `iterate` walks all of them:

```rust,ignore
let mut products = pos.products().iterate(ListProducts::default().shop_id(shop_id));
while let Some(product) = products.next().await {
    println!("{}", product?.name);
}
```

## Follow the shop

By webhook. Pass the body exactly as it arrived, before any JSON parsing:

```rust,ignore
use hyzmat_pos::{DEFAULT_TOLERANCE, EventData, verify_webhook};

// `headers` is an `http::HeaderMap` (axum, hyper, ...), `body` the raw bytes.
let event = verify_webhook(&body, &headers, &secret, DEFAULT_TOLERANCE)?;
match event.data {
    EventData::Stock(stock) => println!("{}: {:?}", stock.product_id, stock.available_milli),
    EventData::Order(order) => println!("{} is {}", order.id, order.state),
    _ => {}
}
```

With another web framework pass a closure: `&|name: &str| request.header(name).map(str::to_owned)`.

Or ask for the changes. Keep the cursor and go on from there:

```rust,ignore
let page = pos.changes().list(ListChanges::default().cursor(cursor)).await?;
for change in &page.data {
    println!("{} {}", change.event, change.id);
}
cursor = page.next_cursor; // save it; ask again at once while page.has_more
```

`origin` is the program that asked for the change. Skip your own.

## Errors

Every method returns `HyzmatError`:

```rust,ignore
match pos.products().get(id).await {
    Err(error) if error.code() == "not_found" => println!("{}", error.message()),
    other => { other?; }
}
```

`status()` is the HTTP status, 0 when no answer came (`code()` is then `network` or `timeout`).
`body()` is the whole answer. Safe requests are tried again twice on network errors, 408, 429 and
5xx answers.

## Settings

```rust,ignore
let pos = HyzmatPos::builder()
    .timeout(Duration::from_secs(10))
    .max_retries(4)
    .build()?;
```

Also `api_key`, `base_url` and `http_client` (a `reqwest::Client`, for example with a proxy).

Full documentation: <https://docs.hyzmat.biz/pos>
