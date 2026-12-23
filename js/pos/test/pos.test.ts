import { inspect } from 'node:util';
import { describe, expect, it, vi } from 'vitest';

import spec from '../../../spec/pos.json';
import vectors from '../../../spec/webhook-vectors.json';
import { collect, covers, pages } from '../../core/test/covers';
import pkg from '../package.json';
import { HyzmatPos, verifyWebhook } from '../src/index';

const id = 'a/b';
const png = Uint8Array.of(0x89, 0x50, 0x4e, 0x47);

/** Gives the answers in order (the last one repeats) and remembers the requests. */
function serve(...answers: (() => Response)[]) {
    const seen: { url: URL; init: RequestInit; key: string | null }[] = [];
    const fetch = (async (input: string, init: RequestInit) => {
        seen.push({ url: new URL(input), init, key: new Headers(init.headers).get('idempotency-key') });
        return answers[Math.min(seen.length, answers.length) - 1]?.();
    }) as unknown as typeof globalThis.fetch;
    return { seen, pos: new HyzmatPos({ apiKey: 'k', fetch }) };
}
const command = (status: string) => () => Response.json({ id: 'c1', status });

describe('HyzmatPos', () => {
    it('has a method for every operation, on its real path', () =>
        covers(spec, [], (fetch) => {
            const pos = new HyzmatPos({ apiKey: 'k', fetch });
            const shop = { shop_id: 's' };
            return [
                pos.me(),
                pos.shops.list(),
                pos.shops.get(id),
                pos.shops.update(id, { online_buffer_milli: 1000 }),
                pos.products.list({ ...shop, barcode: '1', sku: '2', limit: 3, cursor: 'c' }),
                pos.products.get(id),
                pos.products.create({ ...shop, name: 'Çaý', price_minor: 2500 }),
                pos.products.update(id, { price_minor: 2600, expected: { price_minor: 2500 } }),
                pos.products.delete(id),
                pos.products.photo(id),
                pos.products.setPhoto(id, png, { contentType: 'image/png' }),
                pos.productGroups.list(shop),
                pos.productGroups.get(id),
                pos.productGroups.create({ ...shop, name: 'Köýnek', option_1_name: 'Razmer', variants: [{ option_1: 'M', price_minor: 1 }] }),
                pos.productGroups.update(id, { name: 'Köýnek' }),
                pos.productGroups.delete(id),
                pos.productGroups.photo(id),
                pos.productGroups.addVariants(id, { variants: [{ option_1: 'L', price_minor: 1 }] }),
                pos.categories.list(shop),
                pos.categories.get(id),
                pos.categories.create({ ...shop, name: 'Içgiler' }),
                pos.categories.update(id, { sort_order: 2 }),
                pos.categories.delete(id),
                pos.customers.list({ phone: '+99361234567' }),
                pos.customers.get(id),
                pos.customers.create({ ...shop, name: 'Aman' }),
                pos.customers.update(id, { phone: null }),
                pos.customers.delete(id),
                pos.stock.list({ ids: ['1', '2'] }),
                pos.stock.get(id),
                pos.stock.move({ ...shop, product_id: 'p', qty_milli: 1000, reason: 'found' }),
                pos.sales.list({ from: '2026-12-01T00:00:00Z', newest: true }),
                pos.sales.get(id),
                pos.refunds.list({ sale_id: 's' }),
                pos.refunds.get(id),
                pos.orders.list({ external_ref: '7' }),
                pos.orders.get(id),
                pos.orders.create({ ...shop, external_ref: '7', lines: [{ product_id: 'p', qty_milli: 1000 }] }),
                pos.orders.cancel(id, { reason: 'Gerek däl' }),
                pos.changes.list({ cursor: 'c' }),
                pos.commands.list({ waiting: true }),
                pos.commands.get(id, { wait: 5 }),
                pos.links.list({ resource: 'product', external_id: '7' }),
                pos.links.put({ ...shop, resource: 'product', external_id: '7', id: 'p' }),
                pos.links.delete('product', id, shop),
                pos.webhooks.list(),
                pos.webhooks.get(id),
                pos.webhooks.create({ url: 'https://example.com', events: ['order.changed'] }),
                pos.webhooks.update(id, { active: false }),
                pos.webhooks.delete(id),
                pos.webhooks.test(id),
                pos.webhooks.deliveries(id, { limit: 5 }),
                pos.sandbox.till(),
                pos.sandbox.setTill({ is_online: true, orders: 'accept' }),
                pos.sandbox.sale({ ...shop, lines: [{ product_id: 'p', qty_milli: 1000 }] }),
                pos.sandbox.reset(),
            ];
        }));

    it('gives every write its own key, or yours, and keeps it when it tries again', async () => {
        vi.useFakeTimers();
        try {
            const busy = () => Response.json({ error: 'busy', code: 'unavailable' }, { status: 503 });
            const { seen, pos } = serve(busy, command('waiting'));
            const deleting = pos.products.delete('p');
            await vi.runAllTimersAsync();
            await deleting;
            await pos.products.update('p', { price_minor: 1 });
            await pos.products.setPhoto('p', png, { contentType: 'image/png', idempotencyKey: 'photo-7' });
            expect(seen[0]?.key).toMatch(/^[0-9a-f-]{36}$/);
            expect(seen[1]?.key).toBe(seen[0]?.key);
            expect(seen[2]?.key).not.toBe(seen[0]?.key);
            expect(seen[3]?.key).toBe('photo-7');
            const photo = new Headers(seen[3]?.init.headers);
            expect([photo.get('content-type'), photo.get('user-agent'), seen[3]?.init.body]).toEqual(['image/png', `hyzmat-pos-js/${pkg.version}`, png]);
        } finally {
            vi.useRealTimers();
        }
    });

    it('makes a key for an empty one and refuses one that cannot be sent', async () => {
        const { seen, pos } = serve(command('waiting'));
        await pos.products.delete('p', { idempotencyKey: ' ' });
        expect(seen[0]?.key).toMatch(/^[0-9a-f-]{36}$/);
        for (const idempotencyKey of ['sargyt-№7', 'k'.repeat(129)]) {
            await expect(pos.products.delete('p', { idempotencyKey })).rejects.toMatchObject({ status: 0, code: 'invalid_argument' });
            await expect(pos.products.setPhoto('p', png, { contentType: 'image/png', idempotencyKey })).rejects.toMatchObject({ code: 'invalid_argument' });
        }
        expect(seen).toHaveLength(1);
    });

    it('gives a question that stays open more time', async () => {
        const limits = vi.spyOn(AbortSignal, 'timeout');
        try {
            const { fetch } = pages({ id: 'c1', status: 'done' });
            const pos = new HyzmatPos({ apiKey: 'k', fetch, timeout: 5000 });
            await pos.commands.get('c1', { wait: 20 });
            await pos.commands.get('c1', { wait: 20 }, { timeout: 7000 });
            expect(limits.mock.calls).toEqual([[25_000], [7000]]);
        } finally {
            limits.mockRestore();
        }
    });

    it('walks through all pages', async () => {
        const { urls, fetch } = pages({ data: [{ id: '1' }, { id: '2' }], next_cursor: 'n' }, { data: [{ id: '3' }], next_cursor: null });
        const all = await collect(new HyzmatPos({ apiKey: 'k', fetch }).products.iterate({ shop_id: 's' }));
        expect(all.map((product) => product.id)).toEqual(['1', '2', '3']);
        expect(urls).toEqual(['?shop_id=s', '?shop_id=s&cursor=n']);
    });

    it('waits for the till', async () => {
        vi.useFakeTimers();
        try {
            const { seen, pos } = serve(command('waiting'), command('rejected'));
            const waiting = pos.commands.waitFor('c1', { timeout: 21_500 });
            await vi.runAllTimersAsync();
            expect((await waiting).status).toBe('rejected');
            expect(seen.map(({ url }) => url.search)).toEqual(['?wait=20', '?wait=20']);
        } finally {
            vi.useRealTimers();
        }
    });

    it('gives the waiting command back when the time is over', async () => {
        vi.useFakeTimers();
        try {
            const { seen, pos } = serve(command('waiting'));
            const waiting = pos.commands.waitFor({ id: 'c1' } as never, { timeout: 2500 });
            await vi.runAllTimersAsync();
            expect((await waiting).status).toBe('waiting');
            expect(seen.map(({ url }) => url.search)).toEqual(['?wait=3', '?wait=2', '?wait=1', '?wait=0']);
        } finally {
            vi.useRealTimers();
        }
    });

    it('gives the picture as it is, and says what is missing', async () => {
        const missing = { error: 'too few', code: 'out_of_stock', items: [{ product_id: 'p', available_milli: 0 }], request_id: 'r' };
        const { pos } = serve(
            () => new Response(png),
            () => Response.json(missing, { status: 409 }),
        );
        expect(await pos.products.photo('p')).toEqual(png);
        const error = await pos.orders.create({ shop_id: 's', external_ref: '7', lines: [] }).catch((error: unknown) => error);
        expect(error).toMatchObject({ status: 409, code: 'out_of_stock', message: 'too few', body: missing });
    });

    it('never shows the key', () => {
        const pos = new HyzmatPos({ apiKey: 'top-secret' });
        expect(inspect(pos, { depth: 9, showHidden: true }) + JSON.stringify(pos)).not.toContain('top-secret');
    });

    it('checks webhooks', async () => {
        const good = vectors.vectors.find((v) => v.valid);
        if (!good) throw new Error('no valid vector');
        const headers = { [vectors.header_names.timestamp]: String(good.timestamp), [vectors.header_names.signature]: good.signature };
        const forever = 1e12;
        expect(await verifyWebhook(good.body, headers, good.secret, forever)).toEqual(JSON.parse(good.body));
        await expect(verifyWebhook(`${good.body} `, headers, good.secret, forever)).rejects.toMatchObject({ code: 'invalid_signature' });
    });
});
