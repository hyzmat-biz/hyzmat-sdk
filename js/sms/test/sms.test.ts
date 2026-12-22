import { inspect } from 'node:util';
import { describe, expect, it } from 'vitest';

import spec from '../../../spec/sms.json';
import vectors from '../../../spec/webhook-vectors.json';
import { collect, covers, pages } from '../../core/test/covers';
import pkg from '../package.json';
import { HyzmatSms, verifyWebhook } from '../src/index';

const id = 'a/b';

describe('HyzmatSms', () => {
    it('has a method for every operation, on its real path', () =>
        covers(spec, ['pairDevice'], (fetch) => {
            const sms = new HyzmatSms({ apiKey: 'k', fetch });
            return [
                sms.messages.send({ to: '+99361234567', body: 'Hi' }),
                sms.messages.list({ limit: 10, direction: 'in' }),
                sms.messages.get(id),
                sms.messages.cancel(id),
                sms.messages.retry(id),
                sms.devices.list(),
                sms.devices.get(1),
                sms.webhooks.list(),
                sms.webhooks.create({ url: 'https://example.com', events: ['message.received'] }),
                sms.webhooks.update(1, { active: false }),
                sms.webhooks.delete(1),
                sms.webhooks.test(1),
                sms.webhooks.deliveries(1),
                sms.queue(),
                sms.stats({ days: 7 }),
            ];
        }));

    it('gives every message its own key, or yours', async () => {
        const keys: (string | null)[] = [];
        const agents: (string | null)[] = [];
        const fetch = (async (_: string, init: RequestInit) => {
            keys.push(new Headers(init.headers).get('idempotency-key'));
            agents.push(new Headers(init.headers).get('user-agent'));
            return new Response('{}');
        }) as unknown as typeof globalThis.fetch;
        const sms = new HyzmatSms({ apiKey: 'k', fetch });
        await sms.messages.send({ to: '+99361234567', body: '1' });
        await sms.messages.send({ to: '+99361234567', body: '2' });
        await sms.messages.send({ to: '+99361234567', body: '3' }, { idempotencyKey: 'order-7' });
        expect(keys[0]).toMatch(/^[0-9a-f-]{36}$/);
        expect(keys[1]).not.toBe(keys[0]);
        expect(keys[2]).toBe('order-7');
        expect(agents[0]).toBe(`hyzmat-sms-js/${pkg.version}`);
    });

    it('walks back through all pages', async () => {
        const { urls, fetch } = pages(
            { messages: [{ id: '3' }, { id: '2' }], next_before: '2' },
            { messages: [{ id: '1' }], next_before: null },
        );
        const all = await collect(new HyzmatSms({ apiKey: 'k', fetch }).messages.iterate({ direction: 'in' }));
        expect(all.map((m) => m.id)).toEqual(['3', '2', '1']);
        expect(urls).toEqual(['?direction=in', '?direction=in&before=2']);
    });

    it('reads forward from a message and stops when nothing is newer', async () => {
        const { urls, fetch } = pages(
            { messages: [{ id: '2' }], next_before: null, next_after: '2' },
            { messages: [], next_before: null, next_after: '2' },
        );
        const all = await collect(new HyzmatSms({ apiKey: 'k', fetch }).messages.iterate({ after: '1' }));
        expect(all.map((m) => m.id)).toEqual(['2']);
        expect(urls).toEqual(['?after=1', '?after=2']);
    });

    it('never shows the key', () => {
        const sms = new HyzmatSms({ apiKey: 'top-secret' });
        expect(inspect(sms, { depth: 9, showHidden: true }) + JSON.stringify(sms)).not.toContain('top-secret');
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
