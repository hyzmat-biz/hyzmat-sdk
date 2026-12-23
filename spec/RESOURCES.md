# One method table for every language

The clients of all languages have the same resources and methods. TypeScript names are shown.
Python and Rust use `snake_case` (`messages.iterate`, `webhooks.deliveries`), Go uses `PascalCase` (`client.Messages.Send`).
The right column is the `operationId` in `spec/<service>.json`. Parameters, bodies and answers come from there, field for field.
`iterate(params)` walks all pages of the matching `list`. It is not a separate operation.

## SMS (`HyzmatSms`, base `https://sms.hyzmat.biz/api/v1`, env `HYZMAT_SMS_KEY`)
| Method | Operation |
| --- | --- |
| `messages.send(body, {idempotencyKey?})` | sendMessage (creates a key by itself) |
| `messages.list(params)` / `messages.iterate(params)` | listMessages (newest first with `next_before`; with `after` it reads forward with `next_after`) |
| `messages.get(id)` / `messages.cancel(id)` / `messages.retry(id)` | getMessage / cancelMessage / retryMessage |
| `devices.list()` / `devices.get(id)` | listDevices / getDevice |
| `webhooks.list()` / `create(body)` / `update(id, body)` / `delete(id)` / `test(id)` / `deliveries(id)` | listWebhooks / createWebhook / updateWebhook / deleteWebhook / testWebhook / listWebhookDeliveries |
| `queue()` / `stats({days})` | getQueue / getStats |

`pairDevice` is for the Android app only and is left out.

## Map (`HyzmatMap`, base `https://map.hyzmat.biz`, env `HYZMAT_MAP_KEY`)
Option `project` (env `HYZMAT_MAP_PROJECT`). When it is missing, the client asks `ping` once, on the first call that needs it, and remembers the answer. So no method takes a project id.
| Method | Operation |
| --- | --- |
| `ping()` / `token()` | ping / getMapToken |
| `geocode(params)` / `autocomplete(params)` / `reverse(params)` | geocode / autocomplete / reverseGeocode |
| `places.popular(params)` / `places.select(body)` | listPopularPlaces / selectGeocodeResult |
| `areas.list(params)` / `areas.geometry(id, params)` | listAdminAreas / getAdminGeometry |
| `route(body)` / `eta(params)` / `matrix(body)` / `snap(body)` / `match(body)` / `isochrone(body)` | computeRoute / getEta / computeMatrix / snapPoints / matchTrace / computeIsochrone |
| `layers.list/create/get/update/delete` | listLayers … deleteLayer |
| `features.list(layer, params)` / `iterate` / `create` / `query` / `get` / `replace` / `update` / `delete` / `import(layer, data, {format})` / `export(layer)` | listFeatures, createFeatures, queryFeatures, getFeature, replaceFeature, updateFeature, deleteFeature, importFeatures, exportFeatures |
| `assets.list(params)` / `iterate` / `create` / `get` / `update` / `delete` | listAssets … deleteAsset |
| `assets.deviceToken(id)` / `assets.pairingCode(id)` | createDeviceToken / createPairingCode |
| `positions.last(asset)` / `positions.all(params)` / `positions.history(asset, params)` | getLastPosition / listLastPositions / getPositionHistory |
| `trips.list(params)` / `iterate`; `events.list(params)` / `iterate` | listTrips; listEvents |
| `geofences.list/create/get/update/delete` | listGeofences … deleteGeofence |
| `webhooks.list/create/update/delete/test/deliveries` | listWebhooks … listWebhookDeliveries |
| `usage(params)` / `stats()` | getUsage / getProjectStats |
| `viewerTokens.create(body)` | createViewerToken |

Left out: `getHealth`, `getReady`, `pairDevice`, `uploadPositions`, `connectDevice`, `connectLive`. The first two are for us, the others belong to a phone, a tracker or a browser, not to a server with a secret key.
Python renames `match` to `match_trace` and `import` to `import_data`, Rust the same (both words are reserved). `features.import` in Go is `Import`.

## OTA (`HyzmatOta`, base `https://ota.hyzmat.biz/api`, env `HYZMAT_OTA_TOKEN`)
Option `app` (env `HYZMAT_OTA_APP`). When it is missing, the client asks `whoami` once and uses the app of the token. A token without an app and no option is the error code `app_required`.
| Method | Operation |
| --- | --- |
| `whoami()` | getTokenInfo |
| `updates.list(params)` / `publish(body)` / `promote(body)` / `rollback(body)` / `rollout(body)` / `halt(body)` | listUpdates / publishUpdate / promoteUpdate / rollbackUpdate / setRollout / haltUpdate |
| `assets.check(hashes)` / `assets.upload(hash, bytes, {ext, type})` | checkAssets / uploadAsset |
| `builds.list()` / `builds.add(body)` / `versions.setPolicy(body, {preview?})` / `versions.get({platform, dist, build})` | listBuilds / addBuild / setVersionPolicy / getVersion |
| `signing.set(body)` | setSigningKey |
| `push.send(body, {idempotencyKey?})` | sendPush (creates a key by itself; no app needed) |

Left out: everything a phone calls (`getManifest`, `getAsset`, `downloadBuild`, `verifyTesterInvite`, `sendDeviceEvents`, `registerPushToken`, `openDeviceSocket`).

## Track (`HyzmatTrack`, base `https://track.hyzmat.biz/api/v1`, env `HYZMAT_TRACK_KEY`)
| Method | Operation |
| --- | --- |
| `events.send(event or list of events)` | createEvents (one call holds up to 50; the client puts them in `{events: […]}`) |
| `releases.create(body)` | createRelease |
| `stats.overview/active/breakdown/props/retention/versions/releases/installs/hours(params)` / `stats.online()` | getStatsOverview … getStatsOnline. The answer keeps `range`, `persistentIds` and `data` |
| `monitors.list({limit?})` / `create(body)` / `get(id)` / `update(id, body)` / `delete(id)` | listMonitors … deleteMonitor |
| `monitors.checks(id, {range?})` / `monitors.incidents(id, {limit?})` | listMonitorChecks / listMonitorIncidents |

`monitors.list` and `monitors.incidents` give back the list itself, without its `data` wrapper.
Left out: `ingestEvents`, which the browser package and the apps call. The TypeScript client is `@hyzmat/track/server`, in the repository of Track.

## POS (`HyzmatPos`, base `https://pos.hyzmat.biz/api/v1`, env `HYZMAT_POS_KEY`)
| Method | Operation |
| --- | --- |
| `me()` | getKey |
| `shops.list()` / `get(id)` / `update(id, body)` | listShops / getShop / updateShop |
| `products.list(params)` / `iterate` / `get` / `create(body, write?)` / `update(id, body, write?)` / `delete(id, write?)` | listProducts, getProduct, createProduct, updateProduct, deleteProduct |
| `products.photo(id)` / `products.setPhoto(id, bytes, {contentType}, write?)` | getProductPhoto / setProductPhoto |
| `productGroups.list` / `iterate` / `get` / `create` / `update` / `delete` / `photo(id)` / `addVariants(id, body, write?)` | listProductGroups … addProductGroupVariants |
| `categories.list` / `iterate` / `get` / `create` / `update` / `delete` | listCategories … deleteCategory |
| `customers.list` / `iterate` / `get` / `create` / `update` / `delete` | listCustomers … deleteCustomer |
| `stock.list(params)` / `iterate` / `get(productId)` / `move(body, write?)` | listStock / getStock / createStockMove |
| `sales.list` / `iterate` / `get`; `refunds.list` / `iterate` / `get` | listSales, getSale; listRefunds, getRefund |
| `orders.list` / `iterate` / `get` / `create(body, write?)` / `cancel(id, body, write?)` | listOrders, getOrder, createOrder, cancelOrder |
| `changes.list({cursor?, shop_id?, limit?})` | listChanges (one page with `next_cursor`, `has_more` and `resync`; no `iterate`, because the program must keep the cursor) |
| `commands.list` / `iterate` / `get(id, {wait?})` / `waitFor(command or id, {timeout?})` | listCommands / getCommand |
| `links.list` / `iterate` / `put(body)` / `delete(resource, externalId, {shop_id})` | listLinks / putLink / deleteLink |
| `webhooks.list/create/get/update/delete/test/deliveries` | listWebhooks … listWebhookDeliveries |
| `sandbox.till()` / `setTill(body)` / `sale(body)` / `reset()` | getSandboxTill / setSandboxTill / createSandboxSale / resetSandbox (test keys only) |

`write?` is `{idempotencyKey?}`: every write that a till carries out answers with a `Command` and gets its own key by itself, so it is safe to repeat. An empty key counts as none; one that is not 1 to 128 printable ASCII characters is `invalid_argument` before anything is sent.
`waitFor` asks `getCommand` with `wait` (20 s at most) again and again until the status is not `waiting`, or `timeout` (60 s) is over. The usual retries come on top when the server does not answer.
It gives back the command as it is then: `done`, `rejected`, `expired`, or still `waiting` when the till is off. Only a failed request is an error. A `wait` never makes the request run into its own time limit.
Every list answers `{data, next_cursor}`; `iterate` goes on with `next_cursor` until it is null. `webhooks.list` and `shops.list` have one page only and give back the list itself, like `webhooks.deliveries`.
Rust names three of them its own way: `stock().move_goods(body)` (`move` is reserved), `commands().wait_for_up_to(id, time)` for `timeout` and `wait`, and `products().idempotency_key(key)` before the method for `write`.
An error keeps the whole answer: `error.body` holds `field`, `items` (what is missing, with `out_of_stock`) and `request_id`.

## Webhooks (`sms`, `map`, `pos`, `track`)
`verifyWebhook(rawBody, headers, secret, toleranceSeconds = 300)`; Go `sms.VerifyWebhook`, Python/Rust `verify_webhook`. Headers `X-Hyzmat-Timestamp` and `X-Hyzmat-Signature` for all of them. Vectors: `spec/webhook-vectors.json`.
