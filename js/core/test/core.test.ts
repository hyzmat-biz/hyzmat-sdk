import { createServer, type IncomingMessage, type Server, type ServerResponse } from 'node:http';
import type { AddressInfo } from 'node:net';
import { inspect } from 'node:util';

import { afterEach, describe, expect, it, vi } from 'vitest';

import vectors from '../../../spec/webhook-vectors.json';
import { Core, HyzmatError, verifyWebhook } from '../src/index';

const CONFIG = { service: 'test', version: '1.2.3', baseUrl: 'https://test.invalid', env: 'HYZMAT_TEST_KEY' };

let server: Server | undefined;
afterEach(async () => {
    vi.unstubAllEnvs();
    await new Promise<void>((done) => (server ? server.close(() => done()) : done()));
    server = undefined;
});

/** A server that gives the answers in order (the last one repeats) and remembers what it got. */
async function serve(...answers: ((request: IncomingMessage, response: ServerResponse) => void)[]) {
    const seen: { method?: string; url?: string; headers: IncomingMessage['headers']; body: string }[] = [];
    server = createServer((request, response) => {
        let body = '';
        request.on('data', (chunk) => (body += chunk));
        request.on('end', () => {
            seen.push({ method: request.method, url: request.url, headers: request.headers, body });
            answers[Math.min(seen.length, answers.length) - 1]?.(request, response);
        });
    });
    await new Promise<void>((done) => server?.listen(0, '127.0.0.1', done));
    const baseUrl = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
    return { seen, core: (options = {}) => new Core(CONFIG, { apiKey: 'secret-key', baseUrl, ...options }) };
}

const json =
    (status: number, body: unknown, headers: Record<string, string> = {}) =>
    (_: IncomingMessage, response: ServerResponse) => {
        response.writeHead(status, { 'content-type': 'application/json', ...headers }).end(JSON.stringify(body));
    };

const failure = (promise: Promise<unknown>) =>
    promise.then(
        () => expect.unreachable('it should fail'),
        (error: unknown) => error as HyzmatError,
    );

describe('Core', () => {
    it('sends the key, the agent, the query and the JSON body', async () => {
        const { seen, core } = await serve(json(200, { ok: true }));
        const call = { query: { a: 1, list: ['x', 'y'], skip: undefined }, json: { name: 'Aý' } };
        expect(await core().call('POST', '/things', call)).toEqual({ ok: true });
        expect(seen[0]).toMatchObject({ method: 'POST', url: '/things?a=1&list=x%2Cy', body: '{"name":"Aý"}' });
        expect(seen[0]?.headers).toMatchObject({ authorization: 'Bearer secret-key', 'user-agent': 'hyzmat-test-js/1.2.3' });
    });

    it('reads the key from the environment and says so when there is none', () => {
        expect(() => new Core(CONFIG)).toThrow('HYZMAT_TEST_KEY');
        vi.stubEnv('HYZMAT_TEST_KEY', 'from-env');
        expect(() => new Core(CONFIG)).not.toThrow();
    });

    it('refuses a key that cannot be sent, without showing it', () => {
        for (const apiKey of ['two\nlines', 'ключ']) {
            const build = () => new Core(CONFIG, { apiKey });
            expect(build).toThrow(expect.objectContaining({ status: 0, code: 'invalid_key' }));
            expect(build).not.toThrow(apiKey);
        }
        expect(() => new Core(CONFIG, { apiKey: 'from-a-file\n' })).not.toThrow();
    });

    it('turns an error answer into a HyzmatError', async () => {
        const { core } = await serve(json(404, { error: 'No such thing', code: 'not_found' }));
        const error = await failure(core().call('GET', '/x'));
        expect(error).toBeInstanceOf(HyzmatError);
        expect(error).toMatchObject({ status: 404, code: 'not_found', message: 'No such thing' });
    });

    it('prefers the text for people when the answer has one', async () => {
        const { core } = await serve(json(400, { error: 'invalid_body', code: 'invalid_body', message: 'Send a list of events' }));
        await expect(core().call('GET', '/x')).rejects.toMatchObject({ code: 'invalid_body', message: 'Send a list of events' });
    });

    it('survives an error page that is not JSON', async () => {
        const { core } = await serve((_, response) => void response.writeHead(413).end('<html>'));
        expect(await failure(core().call('GET', '/x'))).toMatchObject({ status: 413, code: 'http_413' });
    });

    it('keeps the whole JSON of an error answer', async () => {
        const answer = { error: 'Not enough', code: 'out_of_stock', items: [{ product_id: 'p', available_milli: 0 }], request_id: 'r' };
        const { core } = await serve(json(409, answer));
        expect((await failure(core().call('GET', '/x'))).body).toEqual(answer);
    });

    it('has no body for an error that is not a JSON object', async () => {
        const { core } = await serve((_, response) => void response.writeHead(413).end('<html>'), json(400, ['no']));
        expect((await failure(core().call('GET', '/x'))).body).toBeUndefined();
        expect((await failure(core().call('GET', '/x'))).body).toBeUndefined();
    });

    it('answers bytes as they are and asks for any type', async () => {
        const picture = Uint8Array.of(0xff, 0xd8, 0x00, 0x80);
        const { seen, core } = await serve((_, response) => void response.writeHead(200, { 'content-type': 'image/jpeg' }).end(picture));
        expect(await core().call('GET', '/x', { as: 'bytes' })).toEqual(picture);
        expect(seen[0]?.headers.accept).toBe('*/*');
    });

    it('answers undefined for 204', async () => {
        const { core } = await serve((_, response) => void response.writeHead(204).end());
        expect(await core().call('DELETE', '/x')).toBeUndefined();
    });

    it('tries a safe request again after Retry-After', async () => {
        const { seen, core } = await serve(json(429, {}, { 'retry-after': '0' }), json(503, {}, { 'retry-after': '0' }), json(200, 1));
        expect(await core().call('GET', '/x')).toBe(1);
        expect(seen).toHaveLength(3);
    });

    it('fails at once when the wait is long', async () => {
        const { seen, core } = await serve(json(429, { error: 'Used up', code: 'quota_exceeded' }, { 'retry-after': '3600' }));
        expect(await failure(core().call('GET', '/x'))).toMatchObject({ status: 429, code: 'quota_exceeded' });
        expect(seen).toHaveLength(1);
    });

    it('stops after maxRetries', async () => {
        const { seen, core } = await serve(json(503, { error: 'Busy', code: 'busy' }, { 'retry-after': '0' }));
        expect(await failure(core({ maxRetries: 1 }).call('GET', '/x'))).toMatchObject({ status: 503, code: 'busy' });
        expect(seen).toHaveLength(2);
    });

    it('never repeats a POST without an idempotency key', async () => {
        const { seen, core } = await serve(json(503, {}, { 'retry-after': '0' }), json(200, 1));
        await failure(core().call('POST', '/x', { json: {} }));
        expect(seen).toHaveLength(1);
    });

    it('repeats a POST with an idempotency key, with the same key', async () => {
        const { seen, core } = await serve(json(503, {}, { 'retry-after': '0' }), json(200, 1));
        await core().call('POST', '/x', { json: {}, headers: { 'Idempotency-Key': 'k1' } });
        expect(seen.map((request) => request.headers['idempotency-key'])).toEqual(['k1', 'k1']);
    });

    it('gives up in time', async () => {
        const { core } = await serve(() => undefined);
        const error = await failure(core({ timeout: 30, maxRetries: 0 }).call('GET', '/x'));
        expect(error).toMatchObject({ status: 0, code: 'timeout' });
        server?.closeAllConnections();
    });

    it('reports a server that cannot be reached', async () => {
        const core = new Core(CONFIG, { apiKey: 'k', baseUrl: 'http://127.0.0.1:1', maxRetries: 0 });
        expect(await failure(core.call('GET', '/x'))).toMatchObject({ status: 0, code: 'network' });
    });

    it("passes the caller's own abort on", async () => {
        const { core } = await serve(() => undefined);
        const stop = new AbortController();
        const call = failure(core().call('GET', '/x', { signal: stop.signal }));
        stop.abort(new Error('mine'));
        expect((await call).message).toBe('mine');
        server?.closeAllConnections();
    });

    it.each(['/x/', '/x/..', '/x/../y', '/x/.'])('refuses the path %s', async (path) => {
        const { core } = await serve(json(200, {}));
        expect(await failure(core().call('DELETE', path))).toMatchObject({ status: 0, code: 'invalid_argument' });
    });

    it('never shows the key', async () => {
        const { core } = await serve(json(401, { error: 'Bad key', code: 'unauthorized' }));
        const client = core();
        const error = await failure(client.call('GET', '/x'));
        expect(inspect(client, { showHidden: true, depth: 9 }) + JSON.stringify(client) + inspect(error)).not.toContain('secret-key');
    });
});

describe('verifyWebhook', () => {
    afterEach(() => vi.useRealTimers());

    it.each(vectors.vectors)('$name', async ({ body, secret, timestamp, signature, now, valid }) => {
        vi.useFakeTimers({ now: now * 1000, toFake: ['Date'] });
        const names = vectors.header_names;
        const result = verifyWebhook(body, { [names.timestamp]: timestamp, [names.signature]: signature }, secret);
        if (valid) expect(await result).toEqual(JSON.parse(body));
        else expect(await failure(result)).toMatchObject({ status: 0, code: 'invalid_signature' });
    });
});
