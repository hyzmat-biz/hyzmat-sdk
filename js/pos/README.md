# @hyzmat/pos

Read and change the shops that run on [Hyzmat POS](https://pos.hyzmat.biz): products, stock, sales, customers and online orders. For servers: Node 20+, Bun, Deno and edge workers. No dependencies.

```sh
npm install @hyzmat/pos
```

```ts
import { HyzmatPos } from '@hyzmat/pos';

const pos = new HyzmatPos(); // reads HYZMAT_POS_KEY, or pass { apiKey }

const [shop] = await pos.shops.list();
const command = await pos.products.create({ shop_id: shop!.id, name: 'Gök çaý', price_minor: 2500 });

const done = await pos.commands.waitFor(command);
if (done.status === 'done') console.log('In the shop:', done.target.id);
else console.log(done.status, done.problem?.error);
```

The till in the shop decides, so every change is a `Command`. `waitFor` asks until the till has answered: `done`, `rejected` or `expired`. After its time (60 s) the command may still be `waiting`: the till is off and does it when it is back.

Money is in `*_minor` (1/100 manat), quantities are in `*_milli` (1000 is one piece or one kilogram).

Every change has its own `Idempotency-Key`, so a retry never does it twice. Pass your own to make a whole job safe to repeat: `{ idempotencyKey: 'price-list-42' }`.

A key that starts with `hzp_test_` talks to a sandbox with a simulated till. `pos.sandbox` turns it off and on and sells things.

## Take an online order

```ts
import { HyzmatError, type OrderShortage } from '@hyzmat/pos';

try {
    const command = await pos.orders.create({
        shop_id: shopId,
        external_ref: 'web-1042',
        customer_name: 'Aman',
        customer_phone: '+99361234567',
        lines: [{ product_id: productId, qty_milli: 2000 }],
    });
    console.log('The goods are kept:', command.target.id);
} catch (error) {
    if (!(error instanceof HyzmatError) || error.code !== 'out_of_stock') throw error;
    for (const item of error.body?.items as OrderShortage[]) console.log(item.product_id, item.available_milli);
}
```

The shop accepts the order at the till. Follow it with the events `order.changed` or with `pos.orders.get(id)`.

## Follow the shop

By webhook:

```ts
import { verifyWebhook } from '@hyzmat/pos';

// The raw body, not parsed JSON.
const event = await verifyWebhook(await request.text(), request.headers, process.env.WEBHOOK_SECRET!);
if (event.event === 'stock.changed') console.log(event.data.product_id, event.data.available_milli);
```

Or ask for the changes. Keep the cursor and go on from there:

```ts
const page = await pos.changes.list({ cursor });
for (const change of page.data) console.log(change.event, change.id, change.origin?.app);
cursor = page.next_cursor; // save it; ask again at once while page.has_more
```

`origin.app` is the program that asked for the change. Skip your own.

## Errors

```ts
try {
    await pos.products.get(productId);
} catch (error) {
    if (error instanceof HyzmatError) console.log(error.status, error.code, error.message, error.body);
}
```

`code` is stable, for example `not_found` or `quota_exceeded`. `body` is the whole answer. No answer from the server gives status 0 and `network` or `timeout`. Network errors, 429 and 5xx are tried twice more when that is safe.

Options: `apiKey`, `baseUrl`, `timeout` (30 s), `maxRetries` (2), `fetch`.

Full documentation: [docs.hyzmat.biz/pos](https://docs.hyzmat.biz/pos). MIT licence.
