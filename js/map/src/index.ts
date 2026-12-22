import { type ClientOptions, Core, HyzmatError, type RequestOptions, seg, verifyWebhook as verify } from '@hyzmat/core';
import type {
    Asset,
    AssetCreate,
    AssetUpdate,
    Delivery,
    DeviceToken,
    Eta,
    Event,
    EventPage,
    Feature,
    FeatureCollectionInput,
    FeatureInput,
    FeaturePage,
    FeaturePatch,
    FeatureQuery,
    FeatureReplace,
    Geofence,
    GeofenceCreate,
    GeofenceUpdate,
    HistoryGeoJson,
    HistoryPolyline,
    Imported,
    IsochroneRequest,
    Isochrones,
    Layer,
    LayerCreate,
    LayerUpdate,
    MapToken,
    MatchRequest,
    MatchResult,
    Matrix,
    MatrixRequest,
    operations,
    PairingCode,
    Ping,
    Places,
    PolygonGeometry,
    Position,
    ProjectStats,
    Reverse,
    Route,
    RouteRequest,
    SnapRequest,
    SnapResult,
    Trip,
    TripPage,
    Usage,
    ViewerToken,
    ViewerTokenRequest,
    Webhook,
    WebhookCreate,
    WebhookUpdate,
    webhooks,
} from './schema.js';

/** The same as in package.json. */
const VERSION = '1.0.0';

export { type ClientOptions, HyzmatError, type RequestOptions } from '@hyzmat/core';
export type * from './types.js';

type Json<T> = T extends { content: { 'application/json': infer B } } ? B : never;
type Query<K extends keyof operations> = NonNullable<operations[K]['parameters']['query']>;
type Answer<K extends keyof operations, S extends number> = operations[K]['responses'] extends { [P in S]: infer R } ? Json<R> : never;

/** Everything Hyzmat Map can send to your webhook. Switch on `event`. */
export type WebhookEvent = {
    [K in keyof webhooks]: webhooks[K] extends { post: { requestBody: infer B } } ? Json<B> : never;
}[keyof webhooks];

export interface MapOptions extends ClientOptions {
    /** `prj_…`. Without it, `HYZMAT_MAP_PROJECT` or the project of the key is used. */
    project?: string;
}

/** The core plus the project of the key, asked for once. */
class Scope {
    readonly core: Core;
    #project: string | Promise<string> | undefined;

    constructor(core: Core, project: string | undefined) {
        this.core = core;
        this.#project = project;
    }

    async call<T>(method: string, path: string, call?: Parameters<Core['call']>[2]): Promise<T> {
        this.#project ??= this.core.call<Ping>('GET', '/api/v1/ping').then(({ project }) => {
            if (project) return project;
            throw new HyzmatError(0, 'project_required', 'This key has no project: pass { project } or set HYZMAT_MAP_PROJECT.');
        });
        let project: string;
        try {
            project = await this.#project;
        } catch (error) {
            // The next call may ask again.
            this.#project = undefined;
            throw error;
        }
        return this.core.call(method, `/api/v1/projects/${seg(project)}${path}`, call);
    }
}

/** The client for Hyzmat Map. Use it on your server with a secret key (`sk_live_…`). */
export class HyzmatMap {
    readonly #core: Core;
    readonly #scope: Scope;
    readonly places: PlacesApi;
    readonly areas: Areas;
    readonly layers: Layers;
    readonly features: Features;
    readonly assets: Assets;
    readonly positions: Positions;
    readonly trips: Trips;
    readonly events: Events;
    readonly geofences: Geofences;
    readonly webhooks: Webhooks;
    readonly viewerTokens: ViewerTokens;

    constructor(options: MapOptions = {}) {
        this.#core = new Core(
            { service: 'map', version: VERSION, baseUrl: 'https://map.hyzmat.biz', env: 'HYZMAT_MAP_KEY' },
            options,
        );
        const fromEnv = (globalThis as { process?: { env?: Record<string, string | undefined> } }).process?.env?.HYZMAT_MAP_PROJECT;
        this.#scope = new Scope(this.#core, options.project || fromEnv || undefined);
        this.places = new PlacesApi(this.#core);
        this.areas = new Areas(this.#core);
        this.layers = new Layers(this.#scope);
        this.features = new Features(this.#scope);
        this.assets = new Assets(this.#scope);
        this.positions = new Positions(this.#scope);
        this.trips = new Trips(this.#scope);
        this.events = new Events(this.#scope);
        this.geofences = new Geofences(this.#scope);
        this.webhooks = new Webhooks(this.#scope);
        this.viewerTokens = new ViewerTokens(this.#core);
    }

    /** Which project and kind of key this is. */
    ping(options?: RequestOptions): Promise<Ping> {
        return this.#core.call('GET', '/api/v1/ping', { ...options });
    }

    /** A short-lived token for map tiles and styles, for apps that must not hold a key. */
    token(options?: RequestOptions): Promise<MapToken> {
        return this.#core.call('GET', '/api/v1/map/token', { ...options });
    }

    /** Finds places and addresses for a full search text. */
    geocode(query: Query<'geocode'>, options?: RequestOptions): Promise<Places> {
        return this.#core.call('GET', '/api/v1/geocode', { ...options, query });
    }

    /** Suggestions while a person types. */
    autocomplete(query: Query<'autocomplete'>, options?: RequestOptions): Promise<Places> {
        return this.#core.call('GET', '/api/v1/autocomplete', { ...options, query });
    }

    /** What is at this point: address, street, district, city. */
    reverse(query: Query<'reverseGeocode'>, options?: RequestOptions): Promise<Reverse> {
        return this.#core.call('GET', '/api/v1/reverse', { ...options, query });
    }

    /** The way between two or more points, with time, distance and steps. */
    route(request: RouteRequest, options?: RequestOptions): Promise<Route> {
        return this.#core.call('POST', '/api/v1/route', { ...options, json: request });
    }

    /** Only the time and the distance. */
    eta(query: Query<'getEta'>, options?: RequestOptions): Promise<Eta> {
        return this.#core.call('GET', '/api/v1/eta', { ...options, query });
    }

    /** Times and distances from many points to many points. */
    matrix(request: MatrixRequest, options?: RequestOptions): Promise<Matrix> {
        return this.#core.call('POST', '/api/v1/matrix', { ...options, json: request });
    }

    /** Moves points to the nearest road. */
    snap(request: SnapRequest, options?: RequestOptions): Promise<SnapResult> {
        return this.#core.call('POST', '/api/v1/snap', { ...options, json: request });
    }

    /** Turns a noisy GPS trace into the roads that were driven. */
    match(request: MatchRequest, options?: RequestOptions): Promise<MatchResult> {
        return this.#core.call('POST', '/api/v1/match', { ...options, json: request });
    }

    /** The area that can be reached within some minutes. */
    isochrone(request: IsochroneRequest, options?: RequestOptions): Promise<Isochrones> {
        return this.#core.call('POST', '/api/v1/isochrone', { ...options, json: request });
    }

    /** How much this project used. */
    usage(query?: Query<'getUsage'>, options?: RequestOptions): Promise<Usage> {
        return this.#scope.call('GET', '/usage', { ...options, query });
    }

    /** Counts of layers, features, assets and more. */
    stats(options?: RequestOptions): Promise<ProjectStats> {
        return this.#scope.call('GET', '/stats', { ...options });
    }
}

class PlacesApi {
    readonly #core: Core;
    constructor(core: Core) {
        this.#core = core;
    }

    /** Places people search for most, for an empty search box. */
    popular(query?: Query<'listPopularPlaces'>, options?: RequestOptions): Promise<Answer<'listPopularPlaces', 200>> {
        return this.#core.call('GET', '/api/v1/places/popular', { ...options, query });
    }

    /** Tells the search which result was picked, so it ranks better next time. */
    select(place: { id: string }, options?: RequestOptions): Promise<void> {
        return this.#core.call('POST', '/api/v1/geocode/select', { ...options, json: place });
    }
}

class Areas {
    readonly #core: Core;
    constructor(core: Core) {
        this.#core = core;
    }

    /** Regions, cities and districts of Turkmenistan. */
    list(query?: Query<'listAdminAreas'>, options?: RequestOptions): Promise<Answer<'listAdminAreas', 200>> {
        return this.#core.call('GET', '/api/v1/admin', { ...options, query });
    }

    /** The border of one area as GeoJSON. */
    geometry(id: number, query?: Query<'getAdminGeometry'>, options?: RequestOptions): Promise<PolygonGeometry> {
        return this.#core.call('GET', `/api/v1/admin/${seg(id)}/geometry`, { ...options, query });
    }
}

class Layers {
    readonly #scope: Scope;
    constructor(scope: Scope) {
        this.#scope = scope;
    }

    list(options?: RequestOptions): Promise<Layer[]> {
        return this.#scope.call('GET', '/layers', { ...options });
    }

    create(layer: LayerCreate, options?: RequestOptions): Promise<Layer> {
        return this.#scope.call('POST', '/layers', { ...options, json: layer });
    }

    get(id: string, options?: RequestOptions): Promise<Layer> {
        return this.#scope.call('GET', `/layers/${seg(id)}`, { ...options });
    }

    update(id: string, changes: LayerUpdate, options?: RequestOptions): Promise<Layer> {
        return this.#scope.call('PATCH', `/layers/${seg(id)}`, { ...options, json: changes });
    }

    /** Deletes the layer with all its features. */
    delete(id: string, options?: RequestOptions): Promise<void> {
        return this.#scope.call('DELETE', `/layers/${seg(id)}`, { ...options });
    }
}

class Features {
    readonly #scope: Scope;
    constructor(scope: Scope) {
        this.#scope = scope;
    }

    /** One page. Filter by `bbox`, `near` + `radius`, `within` or `q`. */
    list(layer: string, query?: Query<'listFeatures'>, options?: RequestOptions): Promise<FeaturePage> {
        return this.#scope.call('GET', `/layers/${seg(layer)}/features`, { ...options, query });
    }

    /** All matching features, page by page. */
    async *iterate(layer: string, query: Query<'listFeatures'> = {}, options?: RequestOptions): AsyncGenerator<Feature, void, undefined> {
        for (let page = query; ; ) {
            const { features, next } = await this.list(layer, page, options);
            yield* features;
            if (!next) return;
            page = { ...query, after: next };
        }
    }

    /** Adds one feature or a whole collection. */
    create(layer: string, data: FeatureInput | FeatureCollectionInput, options?: RequestOptions): Promise<Answer<'createFeatures', 201>> {
        return this.#scope.call('POST', `/layers/${seg(layer)}/features`, { ...options, json: data });
    }

    /** Like `list`, for shapes that are too long for an address. */
    query(layer: string, query: FeatureQuery, options?: RequestOptions): Promise<FeaturePage> {
        return this.#scope.call('POST', `/layers/${seg(layer)}/features/query`, { ...options, json: query });
    }

    get(layer: string, id: string, options?: RequestOptions): Promise<Feature> {
        return this.#scope.call('GET', `/layers/${seg(layer)}/features/${seg(id)}`, { ...options });
    }

    replace(layer: string, id: string, feature: FeatureReplace, options?: RequestOptions): Promise<Feature> {
        return this.#scope.call('PUT', `/layers/${seg(layer)}/features/${seg(id)}`, { ...options, json: feature });
    }

    update(layer: string, id: string, changes: FeaturePatch, options?: RequestOptions): Promise<Feature> {
        return this.#scope.call('PATCH', `/layers/${seg(layer)}/features/${seg(id)}`, { ...options, json: changes });
    }

    delete(layer: string, id: string, options?: RequestOptions): Promise<void> {
        return this.#scope.call('DELETE', `/layers/${seg(layer)}/features/${seg(id)}`, { ...options });
    }

    /** Loads a GeoJSON or CSV file. One bad row imports nothing. */
    import(
        layer: string,
        file: string | Uint8Array<ArrayBuffer> | Blob,
        { format = 'geojson', ...options }: RequestOptions & { format?: 'geojson' | 'csv' } = {},
    ): Promise<Imported> {
        return this.#scope.call('POST', `/layers/${seg(layer)}/import`, {
            ...options,
            query: { format },
            body: file,
            headers: { 'content-type': format === 'csv' ? 'text/csv' : 'application/geo+json' },
        });
    }

    /** The whole layer as GeoJSON text. */
    export(layer: string, options?: RequestOptions): Promise<string> {
        return this.#scope.call('GET', `/layers/${seg(layer)}/export`, { ...options, as: 'text' });
    }
}

class Assets {
    readonly #scope: Scope;
    constructor(scope: Scope) {
        this.#scope = scope;
    }

    /** One page of cars, couriers and other things you track. */
    list(query?: Query<'listAssets'>, options?: RequestOptions): Promise<Asset[]> {
        return this.#scope.call('GET', '/assets', { ...options, query });
    }

    async *iterate(query: Query<'listAssets'> = {}, options?: RequestOptions): AsyncGenerator<Asset, void, undefined> {
        const limit = Math.min(query.limit ?? 500, 500);
        for (let after = query.after; ; ) {
            const page = await this.list({ ...query, limit, after }, options);
            yield* page;
            after = page.at(-1)?.id;
            if (page.length < limit || !after) return;
        }
    }

    create(asset: AssetCreate, options?: RequestOptions): Promise<Asset> {
        return this.#scope.call('POST', '/assets', { ...options, json: asset });
    }

    get(id: string, options?: RequestOptions): Promise<Asset> {
        return this.#scope.call('GET', `/assets/${seg(id)}`, { ...options });
    }

    update(id: string, changes: AssetUpdate, options?: RequestOptions): Promise<Asset> {
        return this.#scope.call('PATCH', `/assets/${seg(id)}`, { ...options, json: changes });
    }

    delete(id: string, options?: RequestOptions): Promise<void> {
        return this.#scope.call('DELETE', `/assets/${seg(id)}`, { ...options });
    }

    /** A new token for the device of this asset. The old one stops working. */
    deviceToken(id: string, options?: RequestOptions): Promise<DeviceToken> {
        return this.#scope.call('POST', `/assets/${seg(id)}/device-token`, { ...options });
    }

    /** A short code that a person types into the app of the device. */
    pairingCode(id: string, options?: RequestOptions): Promise<PairingCode> {
        return this.#scope.call('POST', `/assets/${seg(id)}/pairing-code`, { ...options });
    }
}

type HistoryQuery = Query<'getPositionHistory'>;

class Positions {
    readonly #scope: Scope;
    constructor(scope: Scope) {
        this.#scope = scope;
    }

    /** Where an asset was seen last. */
    last(asset: string, options?: RequestOptions): Promise<Answer<'getLastPosition', 200>> {
        return this.#scope.call('GET', `/assets/${seg(asset)}/last`, { ...options });
    }

    /** Where all assets were seen last. */
    all(query?: Query<'listLastPositions'>, options?: RequestOptions): Promise<Position[]> {
        return this.#scope.call('GET', '/last', { ...options, query });
    }

    /** Where an asset was between two times. `csv` and `gpx` come as text. */
    history(asset: string, query?: HistoryQuery & { format?: 'geojson' }, options?: RequestOptions): Promise<HistoryGeoJson>;
    history(asset: string, query: HistoryQuery & { format: 'polyline' }, options?: RequestOptions): Promise<HistoryPolyline>;
    history(asset: string, query: HistoryQuery & { format: 'csv' | 'gpx' }, options?: RequestOptions): Promise<string>;
    history(asset: string, query: HistoryQuery = {}, options?: RequestOptions): Promise<unknown> {
        const as = query.format === 'csv' || query.format === 'gpx' ? 'text' : 'json';
        return this.#scope.call('GET', `/assets/${seg(asset)}/history`, { ...options, query, as });
    }
}

class Trips {
    readonly #scope: Scope;
    constructor(scope: Scope) {
        this.#scope = scope;
    }

    list(query?: Query<'listTrips'>, options?: RequestOptions): Promise<TripPage> {
        return this.#scope.call('GET', '/trips', { ...options, query });
    }

    async *iterate(query: Query<'listTrips'> = {}, options?: RequestOptions): AsyncGenerator<Trip, void, undefined> {
        for (let page = query; ; ) {
            const { items, next } = await this.list(page, options);
            yield* items;
            if (!next) return;
            page = { ...query, cursor: next };
        }
    }
}

class Events {
    readonly #scope: Scope;
    constructor(scope: Scope) {
        this.#scope = scope;
    }

    /** What happened: zones entered and left, speeding, devices online and offline. */
    list(query?: Query<'listEvents'>, options?: RequestOptions): Promise<EventPage> {
        return this.#scope.call('GET', '/events', { ...options, query });
    }

    async *iterate(query: Query<'listEvents'> = {}, options?: RequestOptions): AsyncGenerator<Event, void, undefined> {
        for (let page = query; ; ) {
            const { items, next } = await this.list(page, options);
            yield* items;
            if (!next) return;
            page = { ...query, cursor: next };
        }
    }
}

class Geofences {
    readonly #scope: Scope;
    constructor(scope: Scope) {
        this.#scope = scope;
    }

    list(options?: RequestOptions): Promise<Geofence[]> {
        return this.#scope.call('GET', '/geofences', { ...options });
    }

    create(geofence: GeofenceCreate, options?: RequestOptions): Promise<Geofence> {
        return this.#scope.call('POST', '/geofences', { ...options, json: geofence });
    }

    get(id: string, options?: RequestOptions): Promise<Geofence> {
        return this.#scope.call('GET', `/geofences/${seg(id)}`, { ...options });
    }

    update(id: string, changes: GeofenceUpdate, options?: RequestOptions): Promise<Geofence> {
        return this.#scope.call('PATCH', `/geofences/${seg(id)}`, { ...options, json: changes });
    }

    delete(id: string, options?: RequestOptions): Promise<void> {
        return this.#scope.call('DELETE', `/geofences/${seg(id)}`, { ...options });
    }
}

class Webhooks {
    readonly #scope: Scope;
    constructor(scope: Scope) {
        this.#scope = scope;
    }

    list(options?: RequestOptions): Promise<Webhook[]> {
        return this.#scope.call('GET', '/webhooks', { ...options });
    }

    /** The answer holds the `secret` for `verifyWebhook`. */
    create(webhook: WebhookCreate, options?: RequestOptions): Promise<Webhook> {
        return this.#scope.call('POST', '/webhooks', { ...options, json: webhook });
    }

    update(id: number, changes: WebhookUpdate, options?: RequestOptions): Promise<Webhook> {
        return this.#scope.call('PATCH', `/webhooks/${seg(id)}`, { ...options, json: changes });
    }

    delete(id: number, options?: RequestOptions): Promise<void> {
        return this.#scope.call('DELETE', `/webhooks/${seg(id)}`, { ...options });
    }

    /** Sends a `ping` event to the address. */
    test(id: number, options?: RequestOptions): Promise<void> {
        return this.#scope.call('POST', `/webhooks/${seg(id)}/test`, { ...options });
    }

    /** The latest deliveries with the answers of your server. */
    deliveries(id: number, options?: RequestOptions): Promise<Delivery[]> {
        return this.#scope.call('GET', `/webhooks/${seg(id)}/deliveries`, { ...options });
    }
}

class ViewerTokens {
    readonly #core: Core;
    constructor(core: Core) {
        this.#core = core;
    }

    /** A token that lets one customer watch some assets live, for example the courier with their order. */
    create(request: ViewerTokenRequest, options?: RequestOptions): Promise<ViewerToken> {
        return this.#core.call('POST', '/api/v1/viewer-tokens', { ...options, json: request });
    }
}

/**
 * Checks that a webhook really comes from Hyzmat Map and returns its event. Pass the body exactly as it arrived,
 * not parsed JSON. Throws a `HyzmatError` with code `invalid_signature` otherwise.
 */
export const verifyWebhook = (
    rawBody: string | Uint8Array,
    headers: Parameters<typeof verify>[1],
    secret: string,
    toleranceSeconds?: number,
): Promise<WebhookEvent> => verify<WebhookEvent>(rawBody, headers, secret, toleranceSeconds);
