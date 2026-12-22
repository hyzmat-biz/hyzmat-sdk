# @hyzmat/map

Search, routing, live tracking and geofences for Turkmenistan with [Hyzmat Map](https://map.hyzmat.biz). For servers: Node 20+, Bun, Deno and edge workers. No dependencies.

```sh
npm install @hyzmat/map
```

```ts
import { HyzmatMap } from '@hyzmat/map';

const map = new HyzmatMap(); // reads HYZMAT_MAP_KEY, or pass { apiKey }

const { results } = await map.geocode({ q: 'Berkarar', near: '58.38,37.94' });
const trip = await map.eta({ from: '58.379,37.940', to: '58.361,37.987' });
console.log(results[0], trip.duration_s, trip.distance_m);
```

Use a secret key (`sk_live_…`) and keep it on your server. The client finds the project of the key by itself, so you never pass a project id.

To draw the map in a browser or an app you do not need this package: see [docs.hyzmat.biz/map](https://docs.hyzmat.biz/map).

## Track things

```ts
const car = await map.assets.create({ name: 'Taxi AG 12-34', kind: 'car' });
const { code } = await map.assets.pairingCode(car.id); // typed into the driver's app

for await (const asset of map.assets.iterate()) console.log(asset.name, asset.last_seen_at);
```

## Webhooks

```ts
import { verifyWebhook } from '@hyzmat/map';

// The raw body, not parsed JSON.
const event = await verifyWebhook(await request.text(), request.headers, process.env.WEBHOOK_SECRET!);
if (event.event === 'geofence.entered') console.log(event.data);
```

## Errors

Every failure is a `HyzmatError` with `status`, `code` and `message`. `code` is stable. No answer from the server gives status 0 and `network` or `timeout`. Network errors, 429 and 5xx are tried twice more when that is safe; requests that create something are not.

Options: `apiKey`, `project`, `baseUrl`, `timeout` (30 s), `maxRetries` (2), `fetch`.

Full documentation: [docs.hyzmat.biz/map](https://docs.hyzmat.biz/map). MIT licence.
