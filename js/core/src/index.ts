// The HTTP core of every Hyzmat SDK for TypeScript. It is bundled into each package, never published by itself.
// Copies live in ota.hyzmat.biz and hyzmat-track (scripts/sync-core.sh): edit this file only.

export interface ClientOptions {
    /** The API key. Without it, the environment variable of the service is used. */
    apiKey?: string;
    /** Another server address, for example in tests. */
    baseUrl?: string;
    /** Time limit of one attempt in milliseconds. Default 30000. */
    timeout?: number;
    /** How often a safe request is tried again. Default 2. */
    maxRetries?: number;
    /** Another `fetch`, for example in tests. */
    fetch?: typeof globalThis.fetch;
}

export interface RequestOptions {
    /** Stops the request. */
    signal?: AbortSignal;
    /** Another time limit for this request, in milliseconds. */
    timeout?: number;
}

/** Everything that can go wrong. `code` is stable and made for your code, `message` is for people. */
export class HyzmatError extends Error {
    override readonly name = 'HyzmatError';
    /** The HTTP status, 0 when no answer came. */
    readonly status: number;
    /** For example `quota_exceeded`, `not_found`, `network`, `timeout`, `invalid_argument`, `invalid_signature`. */
    readonly code: string;
    /** The whole JSON of an error answer, for fields that only some errors have. Undefined when there was none. */
    readonly body: Record<string, unknown> | undefined;

    constructor(status: number, code: string, message: string, options?: { cause?: unknown; body?: Record<string, unknown> }) {
        super(message, options);
        this.status = status;
        this.code = code;
        this.body = options?.body;
    }
}

type Query = Record<string, string | number | boolean | readonly (string | number)[] | null | undefined>;

export interface Call extends RequestOptions {
    query?: Query;
    /** Sent as JSON. */
    json?: unknown;
    /** Sent as it is. */
    body?: NonNullable<RequestInit['body']>;
    headers?: Record<string, string | undefined>;
    /** What to do with the answer. Default `json`. */
    as?: 'json' | 'text' | 'response' | 'bytes';
}

export interface CoreConfig {
    /** For the User-Agent and the texts, for example `sms`. */
    service: string;
    version: string;
    baseUrl: string;
    /** The environment variable with the key. */
    env: string;
    /** False for clients that also work without a key. Default true. */
    keyRequired?: boolean;
}

const RETRY_STATUS = new Set([408, 429, 500, 502, 503, 504]);
const MAX_RETRY_AFTER = 60_000;

const env = (name: string): string | undefined =>
    (globalThis as { process?: { env?: Record<string, string | undefined> } }).process?.env?.[name] || undefined;

export class Core {
    readonly baseUrl: string;
    readonly #key: string | undefined;
    readonly #agent: string;
    /** The limit of one attempt in milliseconds. */
    readonly timeout: number;
    readonly #maxRetries: number;
    readonly #fetch: typeof globalThis.fetch;

    constructor(config: CoreConfig, options: ClientOptions = {}) {
        this.#key = (options.apiKey ?? env(config.env))?.trim();
        if (!this.#key && config.keyRequired !== false) {
            throw new HyzmatError(0, 'missing_key', `No API key: pass { apiKey } or set ${config.env}.`);
        }
        if (this.#key && !/^[\x20-\x7e]+$/.test(this.#key)) {
            throw new HyzmatError(0, 'invalid_key', 'The API key has characters that cannot be sent.');
        }
        this.baseUrl = (options.baseUrl ?? config.baseUrl).replace(/\/+$/, '');
        this.#agent = `hyzmat-${config.service}-js/${config.version}`;
        this.timeout = options.timeout ?? 30_000;
        this.#maxRetries = Math.max(0, options.maxRetries ?? 2);
        const fetcher = options.fetch ?? globalThis.fetch;
        this.#fetch = (input, init) => fetcher(input, init);
    }

    async call<T>(method: string, path: string, call: Call = {}): Promise<T> {
        // An empty id or `..` would end up at another address.
        if (/\/(\.{0,2})(\/|$)/.test(path)) throw new HyzmatError(0, 'invalid_argument', 'An id is empty or is not a valid id.');
        const url = this.baseUrl + path + queryString(call.query);
        const headers: Record<string, string> = { accept: call.as === 'bytes' ? '*/*' : 'application/json' };
        // Browsers do not let a page set User-Agent, and an extra header would cost a preflight.
        if (typeof (globalThis as { document?: unknown }).document === 'undefined') headers['user-agent'] = this.#agent;
        if (this.#key) headers.authorization = `Bearer ${this.#key}`;
        if (call.json !== undefined) headers['content-type'] = 'application/json';
        for (const [name, value] of Object.entries(call.headers ?? {})) {
            if (value !== undefined) headers[name.toLowerCase()] = value;
        }
        const body = call.json !== undefined ? JSON.stringify(call.json) : call.body;
        // A stream can be sent only once.
        const repeatable = !(typeof ReadableStream !== 'undefined' && body instanceof ReadableStream);
        const safe = repeatable && ((method !== 'POST' && method !== 'PATCH') || headers['idempotency-key'] !== undefined);

        for (let attempt = 0; ; attempt++) {
            const last = !safe || attempt >= this.#maxRetries;
            let response: Response;
            try {
                response = await this.#attempt(url, { method, headers, body }, call);
                if (response.ok) return (await read(response, call.as ?? 'json')) as T;
            } catch (cause) {
                if (cause instanceof HyzmatError) throw cause;
                if (call.signal?.aborted) throw call.signal.reason ?? cause;
                if (!last) {
                    await sleep(backoff(attempt), call.signal);
                    continue;
                }
                const timedOut = (cause as { name?: string } | null)?.name === 'TimeoutError';
                throw new HyzmatError(
                    0,
                    timedOut ? 'timeout' : 'network',
                    timedOut ? 'The server did not answer in time.' : 'The server could not be reached.',
                    { cause },
                );
            }
            const wait = retryAfter(response) ?? backoff(attempt);
            // A longer wait is a used-up quota, not a busy moment.
            if (!last && RETRY_STATUS.has(response.status) && wait <= MAX_RETRY_AFTER) {
                await response.body?.cancel().catch(() => undefined);
                await sleep(wait, call.signal);
                continue;
            }
            throw await toError(response);
        }
    }

    async #attempt(url: string, init: RequestInit, call: Call): Promise<Response> {
        const limit = AbortSignal.timeout(call.timeout ?? this.timeout);
        return this.#fetch(url, { ...init, signal: call.signal ? AbortSignal.any([call.signal, limit]) : limit });
    }
}

function queryString(query: Query | undefined): string {
    const params = new URLSearchParams();
    for (const [name, value] of Object.entries(query ?? {})) {
        if (value === undefined || value === null) continue;
        params.set(name, Array.isArray(value) ? value.join(',') : String(value));
    }
    const text = params.toString();
    return text ? `?${text}` : '';
}

async function read(response: Response, as: NonNullable<Call['as']>): Promise<unknown> {
    if (as === 'response') return response;
    if (as === 'bytes') return new Uint8Array(await response.arrayBuffer());
    const text = await response.text();
    if (as === 'text') return text;
    if (text === '') return undefined;
    try {
        return JSON.parse(text);
    } catch (cause) {
        throw new HyzmatError(response.status, 'invalid_response', 'The server sent an answer that is not JSON.', { cause });
    }
}

async function toError(response: Response): Promise<HyzmatError> {
    const text = await response.text().catch(() => '');
    let parsed: unknown;
    try {
        parsed = JSON.parse(text);
    } catch {
        // Not JSON: a proxy or an old server answered.
    }
    const whole = typeof parsed === 'object' && parsed !== null && !Array.isArray(parsed) ? (parsed as Record<string, unknown>) : undefined;
    const body: { message?: unknown; error?: unknown; code?: unknown } = whole ?? {};
    // Track puts its text in `message` and repeats the code in `error`.
    const message = [body.message, body.error].find((text) => typeof text === 'string') ?? `The server answered ${response.status}.`;
    const code = typeof body.code === 'string' ? body.code : `http_${response.status}`;
    return new HyzmatError(response.status, code, message, { body: whole });
}

const backoff = (attempt: number) => 500 * 2 ** attempt * (0.75 + Math.random() * 0.5);

function retryAfter(response: Response): number | undefined {
    const seconds = Number(response.headers.get('retry-after') ?? Number.NaN);
    return Number.isFinite(seconds) && seconds >= 0 ? seconds * 1000 : undefined;
}

/** Waits, and stops waiting when the signal says so. */
export function sleep(ms: number, signal?: AbortSignal): Promise<void> {
    return new Promise((resolve, reject) => {
        if (signal?.aborted) return reject(signal.reason);
        const stop = () => {
            clearTimeout(timer);
            reject(signal?.reason);
        };
        const timer = setTimeout(() => {
            signal?.removeEventListener('abort', stop);
            resolve();
        }, ms);
        signal?.addEventListener('abort', stop, { once: true });
    });
}

/** A part of a path, safely encoded. */
export const seg = (value: string | number): string => encodeURIComponent(String(value));

type HeaderSource = Headers | Record<string, string | string[] | undefined>;

function header(headers: HeaderSource, name: string): string | undefined {
    if (typeof (headers as Headers).get === 'function') return (headers as Headers).get(name) ?? undefined;
    for (const [key, value] of Object.entries(headers as Record<string, string | string[] | undefined>)) {
        if (key.toLowerCase() === name) return Array.isArray(value) ? value[0] : value;
    }
    return undefined;
}

const hex = (bytes: ArrayBuffer) => Array.from(new Uint8Array(bytes), (b) => b.toString(16).padStart(2, '0')).join('');

/**
 * Checks that a webhook really comes from Hyzmat and returns its event. Pass the body exactly as it arrived
 * (text or bytes, not parsed JSON). Throws a `HyzmatError` with code `invalid_signature` otherwise.
 */
export async function verifyWebhook<T>(
    rawBody: string | Uint8Array,
    headers: HeaderSource,
    secret: string,
    toleranceSeconds = 300,
): Promise<T> {
    const bad = (why: string) => new HyzmatError(0, 'invalid_signature', why);
    const timestamp = header(headers, 'x-hyzmat-timestamp');
    const signature = header(headers, 'x-hyzmat-signature');
    if (!secret) throw bad('The webhook secret is empty.');
    if (!timestamp || !signature) throw bad('The signature headers are missing.');
    if (!/^\d{1,12}$/.test(timestamp) || Math.abs(Date.now() / 1000 - Number(timestamp)) > toleranceSeconds) {
        throw bad('The webhook is too old, or the clock of this server is wrong.');
    }
    const encoder = new TextEncoder();
    const body = typeof rawBody === 'string' ? encoder.encode(rawBody) : rawBody;
    const prefix = encoder.encode(`${timestamp}.`);
    const signed = new Uint8Array(prefix.length + body.length);
    signed.set(prefix);
    signed.set(body, prefix.length);
    const key = await crypto.subtle.importKey('raw', encoder.encode(secret), { name: 'HMAC', hash: 'SHA-256' }, false, ['sign']);
    const expected = `sha256=${hex(await crypto.subtle.sign('HMAC', key, signed))}`;
    let different = expected.length ^ signature.length;
    for (let i = 0; i < expected.length; i++) different |= expected.charCodeAt(i) ^ (signature.charCodeAt(i) || 0);
    if (different !== 0) throw bad('The signature does not match. Check the webhook secret and pass the raw body.');
    try {
        return JSON.parse(new TextDecoder().decode(body)) as T;
    } catch (cause) {
        throw new HyzmatError(0, 'invalid_payload', 'The webhook body is not JSON.', { cause });
    }
}
