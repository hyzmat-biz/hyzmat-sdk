import { afterEach, describe, expect, it, vi } from 'vitest';

import spec from '../../../spec/map.json';
import { collect, covers, pages } from '../../core/test/covers';
import pkg from '../package.json';
import { HyzmatMap } from '../src/index';

const point: [number, number] = [58.38, 37.94];
const feature = { type: 'Feature' as const, geometry: { type: 'Point' as const, coordinates: point }, properties: {} };

afterEach(() => vi.unstubAllEnvs());

describe('HyzmatMap', () => {
    it('has a method for every operation, on its real path', () =>
        covers(spec as never, ['getHealth', 'getReady', 'pairDevice', 'uploadPositions', 'connectDevice', 'connectLive'], (fetch) => {
            const map = new HyzmatMap({ apiKey: 'k', fetch });
            const any = {} as never;
            return [
                map.ping(),
                map.token(),
                map.geocode({ q: 'Ashgabat' }),
                map.autocomplete({ q: 'Ash' }),
                map.reverse({ lat: 37.94, lon: 58.38 }),
                map.places.popular(),
                map.places.select({ id: 'x' }),
                map.areas.list(),
                map.areas.geometry(1),
                map.route(any),
                map.eta({ from: '58.3,37.9', to: '58.4,37.9' }),
                map.matrix(any),
                map.snap(any),
                map.match(any),
                map.isochrone(any),
                map.layers.list(),
                map.layers.create({ name: 'Shops' } as never),
                map.layers.get('l'),
                map.layers.update('l', any),
                map.layers.delete('l'),
                map.features.list('l', { near: '58.3,37.9', radius: 500 }),
                map.features.create('l', feature),
                map.features.query('l', any),
                map.features.get('l', 'f'),
                map.features.replace('l', 'f', any),
                map.features.update('l', 'f', any),
                map.features.delete('l', 'f'),
                map.features.import('l', 'lat,lon\n1,2', { format: 'csv' }),
                map.features.export('l'),
                map.assets.list(),
                map.assets.create({ name: 'Car' } as never),
                map.assets.get('a'),
                map.assets.update('a', any),
                map.assets.delete('a'),
                map.assets.deviceToken('a'),
                map.assets.pairingCode('a'),
                map.positions.last('a'),
                map.positions.all(),
                map.positions.history('a', { format: 'gpx' }),
                map.trips.list(),
                map.events.list(),
                map.geofences.list(),
                map.geofences.create(any),
                map.geofences.get('g'),
                map.geofences.update('g', any),
                map.geofences.delete('g'),
                map.webhooks.list(),
                map.webhooks.create({ url: 'https://example.com', events: ['ping'] } as never),
                map.webhooks.update(1, any),
                map.webhooks.delete(1),
                map.webhooks.test(1),
                map.webhooks.deliveries(1),
                map.usage(),
                map.stats(),
                map.viewerTokens.create(any),
            ];
        }));

    it('asks for the project of the key once', async () => {
        const seen: string[] = [];
        const fetch = (async (url: string, init: RequestInit) => {
            seen.push(new URL(url).pathname);
            expect(new Headers(init.headers).get('user-agent')).toBe(`hyzmat-map-js/${pkg.version}`);
            return new Response(JSON.stringify(url.endsWith('/ping') ? { kind: 'sk', project: 'prj_7' } : []));
        }) as unknown as typeof globalThis.fetch;
        const map = new HyzmatMap({ apiKey: 'k', fetch });
        await Promise.all([map.layers.list(), map.geofences.list()]);
        await map.assets.list();
        expect(seen.sort()).toEqual(['/api/v1/ping', '/api/v1/projects/prj_7/assets', '/api/v1/projects/prj_7/geofences', '/api/v1/projects/prj_7/layers']);
    });

    it('takes the project from the option or the environment without asking', async () => {
        vi.stubEnv('HYZMAT_MAP_PROJECT', 'prj_env');
        const seen: string[] = [];
        const fetch = (async (url: string) => {
            seen.push(new URL(url).pathname);
            return new Response('[]');
        }) as unknown as typeof globalThis.fetch;
        await new HyzmatMap({ apiKey: 'k', fetch }).layers.list();
        await new HyzmatMap({ apiKey: 'k', project: 'prj_own', fetch }).layers.list();
        expect(seen).toEqual(['/api/v1/projects/prj_env/layers', '/api/v1/projects/prj_own/layers']);
    });

    it('asks again after the question for the project failed', async () => {
        let fails = true;
        const fetch = (async (url: string) => {
            if (fails) return new Response('{"error":"No","code":"unauthorized"}', { status: 401 });
            return new Response(url.endsWith('/ping') ? '{"project":"prj_7"}' : '[]');
        }) as unknown as typeof globalThis.fetch;
        const map = new HyzmatMap({ apiKey: 'k', fetch });
        await expect(map.layers.list()).rejects.toMatchObject({ code: 'unauthorized' });
        fails = false;
        expect(await map.layers.list()).toEqual([]);
    });

    it('walks all pages of features, assets and trips', async () => {
        const f = pages({ type: 'FeatureCollection', features: [{ id: 'ftr_1' }], next: 'ftr_1' }, { type: 'FeatureCollection', features: [{ id: 'ftr_2' }], next: null });
        expect((await collect(new HyzmatMap({ apiKey: 'k', project: 'p', fetch: f.fetch }).features.iterate('l', { q: 'x' }))).length).toBe(2);
        expect(f.urls).toEqual(['?q=x', '?q=x&after=ftr_1']);

        const a = pages([{ id: 'ast_1' }, { id: 'ast_2' }], [{ id: 'ast_3' }]);
        expect((await collect(new HyzmatMap({ apiKey: 'k', project: 'p', fetch: a.fetch }).assets.iterate({ limit: 2 }))).length).toBe(3);
        expect(a.urls).toEqual(['?limit=2', '?limit=2&after=ast_2']);

        const t = pages({ items: [{ id: 'trp_1' }], next: 'c1' }, { items: [], next: null });
        expect((await collect(new HyzmatMap({ apiKey: 'k', project: 'p', fetch: t.fetch }).trips.iterate())).length).toBe(1);
        expect(t.urls).toEqual(['', '?cursor=c1']);
    });
});
