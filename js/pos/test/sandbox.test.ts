import { randomUUID } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { deflateSync, crc32 } from 'node:zlib';
import { describe, expect, it } from 'vitest';

import { collect } from '../../core/test/covers';
import { type Command, HyzmatPos } from '../src/index';

// A folder with `pos.json`: the real server of Hyzmat POS on this computer, started there by TestServeTheSandbox.
const folder = process.env.HYZMAT_POS_SERVE;

/** A small red picture. */
function picture(): Uint8Array {
    const part = (name: string, data: Buffer) => {
        const body = Buffer.concat([Buffer.from(name), data]);
        const size = Buffer.alloc(4);
        size.writeUInt32BE(data.length);
        const sum = Buffer.alloc(4);
        sum.writeUInt32BE(crc32(body));
        return Buffer.concat([size, body, sum]);
    };
    const head = Buffer.from([0, 0, 0, 8, 0, 0, 0, 8, 8, 2, 0, 0, 0]);
    const row = Buffer.concat([Buffer.from([0]), Buffer.alloc(24, Buffer.from([200, 20, 20]))]);
    const rows = deflateSync(Buffer.concat(Array.from({ length: 8 }, () => row)));
    return Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), part('IHDR', head), part('IDAT', rows), part('IEND', Buffer.alloc(0))]);
}

describe.skipIf(!folder)('against the real server', () => {
    it('runs a small web shop', { timeout: 60_000 }, async () => {
        const { url, key } = JSON.parse(readFileSync(join(folder ?? '', 'pos.json'), 'utf8')) as { url: string; key: string };
        const pos = new HyzmatPos({ apiKey: key, baseUrl: url });
        const run = randomUUID().slice(0, 8);
        const done = async (command: Command) => {
            const now = await pos.commands.waitFor(command);
            expect(now).toMatchObject({ status: 'done', problem: null });
            return now;
        };

        expect(await pos.me()).toMatchObject({ mode: 'test', app: 'mi' });
        const shop = (await pos.shops.list())[0];
        if (!shop) throw new Error('no shop');
        const shop_id = shop.id;
        await pos.sandbox.setTill({ is_online: true, orders: 'accept' });
        const { next_cursor: start } = await pos.changes.list();

        // A product, found again by our own id.
        const made = await done(await pos.products.create({ shop_id, name: `Çaý ${run}`, sku: `TS-${run}`, price_minor: 2500, external_id: `ts-${run}` }));
        const id = made.target.id;
        expect(await pos.products.get(id)).toMatchObject({ name: `Çaý ${run}`, price_minor: 2500 });
        const links = await collect(pos.links.iterate({ resource: 'product', external_id: `ts-${run}` }));
        expect(links.map((link) => link.id)).toEqual([id]);

        // A price, and one that somebody else changed first.
        await done(await pos.products.update(id, { price_minor: 2600, expected: { price_minor: 2500 } }));
        const late = await pos.commands.waitFor(await pos.products.update(id, { price_minor: 2700, expected: { price_minor: 2500 } }));
        expect(late).toMatchObject({ status: 'rejected', problem: { code: 'catalog_edit_conflict' } });
        expect((await pos.products.get(id)).price_minor).toBe(2600);

        // Goods come in, one is ordered, more than there is cannot be.
        await done(await pos.stock.move({ shop_id, product_id: id, qty_milli: 3000, reason: 'found' }));
        const order = await done(await pos.orders.create({ shop_id, external_ref: `ts-${run}`, lines: [{ product_id: id, qty_milli: 1000 }] }));
        expect(await pos.orders.get(order.target.id)).toMatchObject({ state: 'accepted', total_minor: 2600 });
        expect(await pos.stock.get(id)).toMatchObject({ on_hand_milli: 3000, available_milli: 2000 });
        const tooMany = { shop_id, external_ref: `ts-${run}-2`, lines: [{ product_id: id, qty_milli: 9000 }] };
        await expect(pos.orders.create(tooMany)).rejects.toMatchObject({
            status: 409,
            code: 'out_of_stock',
            body: { items: [{ product_id: id, available_milli: 2000 }] },
        });
        await done(await pos.orders.cancel(order.target.id, { reason: 'Gerek däl' }));
        expect((await pos.stock.get(id)).available_milli).toBe(3000);

        // The till is off for a while.
        await pos.sandbox.setTill({ is_online: false, orders: 'accept' });
        const waiting = await pos.commands.waitFor(await pos.products.update(id, { detail: 'Täze' }), { timeout: 1000 });
        expect(waiting.status).toBe('waiting');
        await pos.sandbox.setTill({ is_online: true, orders: 'accept' });
        await done(waiting);

        // A picture, and a sale at the till.
        await done(await pos.products.setPhoto(id, picture(), { contentType: 'image/png' }));
        expect((await pos.products.photo(id)).length).toBeGreaterThan(100);
        const sale = await pos.sandbox.sale({ shop_id, lines: [{ product_id: id, qty_milli: 1000 }] });
        expect((await collect(pos.sales.iterate({ shop_id, newest: true, limit: 1, ids: [sale.id] }))).map((one) => one.total_minor)).toEqual([2600]);

        // Everything of it is in the changes, with who asked for it.
        const events: string[] = [];
        for (let cursor = start; ; ) {
            const page = await pos.changes.list({ cursor, limit: 2 });
            for (const change of page.data) if (change.id === id || change.id === sale.id) events.push(`${change.event} ${change.origin?.app}`);
            cursor = page.next_cursor;
            if (!page.has_more) break;
        }
        expect(events).toContain('sale.created undefined');
        expect(events.some((event) => event.startsWith('product.') && event.endsWith(' mi'))).toBe(true);

        await done(await pos.products.create({ shop_id, name: `Kofe ${run}`, price_minor: 100 }));
        const { data, next_cursor } = await pos.products.list({ limit: 1 });
        expect([data.length, typeof next_cursor]).toEqual([1, 'string']);
        const all = await collect(pos.products.iterate({ limit: 5 }));
        expect(new Set(all.map((product) => product.id)).size).toBe(all.length);
        expect(all.length).toBeGreaterThan(1);

        await expect(new HyzmatPos({ apiKey: 'hzp_test_wrong', baseUrl: url }).me()).rejects.toMatchObject({ status: 401 });
        await expect(pos.products.get(randomUUID())).rejects.toMatchObject({ status: 404, code: 'not_found' });
    });
});
