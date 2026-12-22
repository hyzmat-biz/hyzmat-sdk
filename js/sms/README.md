# @hyzmat/sms

Send and receive SMS through your own Android phone with [Hyzmat SMS](https://sms.hyzmat.biz). For servers: Node 20+, Bun, Deno and edge workers. No dependencies.

```sh
npm install @hyzmat/sms
```

```ts
import { HyzmatSms } from '@hyzmat/sms';

const sms = new HyzmatSms(); // reads HYZMAT_SMS_KEY, or pass { apiKey }

const message = await sms.messages.send({ to: '+99361234567', body: 'Your order is ready' });
console.log(message.id, message.status);
```

Every call to `send` has its own `Idempotency-Key`, so a retry never sends twice. Pass your own to make a whole job safe to repeat:

```ts
await sms.messages.send({ to, body }, { idempotencyKey: `order-${order.id}` });
```

## Receive SMS

By webhook:

```ts
import { verifyWebhook } from '@hyzmat/sms';

// The raw body, not parsed JSON.
const event = await verifyWebhook(await request.text(), request.headers, process.env.WEBHOOK_SECRET!);
if (event.event === 'message.received') console.log(event.data.from, event.data.body);
```

Or ask for new ones. Remember the last id and continue from there. An empty `after` starts at the oldest:

```ts
let lastId = '';
for await (const message of sms.messages.iterate({ direction: 'in', after: lastId })) {
    console.log(message.from, message.body);
    lastId = message.id;
}
```

## Errors

```ts
import { HyzmatError } from '@hyzmat/sms';

try {
    await sms.messages.send({ to: '123', body: 'Hi' });
} catch (error) {
    if (error instanceof HyzmatError) console.log(error.status, error.code, error.message);
}
```

`code` is stable, for example `quota_exceeded`. No answer from the server gives status 0 and `network` or `timeout`. Network errors, 429 and 5xx are tried twice more when that is safe.

Options: `apiKey`, `baseUrl`, `timeout` (30 s), `maxRetries` (2), `fetch`.

Full documentation: [docs.hyzmat.biz/sms](https://docs.hyzmat.biz/sms). MIT licence.
