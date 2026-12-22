import { type ClientOptions, Core, type RequestOptions, seg, verifyWebhook as verify } from '@hyzmat/core';
import type { Delivery, Device, Message, MessagePage, operations, Queue, Stats, Webhook, webhooks } from './schema.js';

/** The same as in package.json. */
const VERSION = '1.0.0';

export { type ClientOptions, HyzmatError, type RequestOptions } from '@hyzmat/core';
export type { Delivery, Device, Message, MessagePage, Queue, Stats, Webhook };

type Body<K extends keyof operations> = operations[K] extends { requestBody: { content: { 'application/json': infer B } } } ? B : never;
type Query<K extends keyof operations> = NonNullable<operations[K]['parameters']['query']>;

export type SendMessage = Body<'sendMessage'>;
export type ListMessages = Query<'listMessages'>;
export type CreateWebhook = Body<'createWebhook'>;
export type UpdateWebhook = Body<'updateWebhook'>;
/** Everything Hyzmat SMS can send to your webhook. Switch on `event`. */
export type WebhookEvent = {
    [K in keyof webhooks]: webhooks[K] extends { post: { requestBody: { content: { 'application/json': infer B } } } } ? B : never;
}[keyof webhooks];

export interface SendOptions extends RequestOptions {
    /** The same key sends the message only once. By default each call gets its own. */
    idempotencyKey?: string;
}

/** The client for Hyzmat SMS. Use it on your server only: the key can send messages. */
export class HyzmatSms {
    readonly #core: Core;
    readonly messages: Messages;
    readonly devices: Devices;
    readonly webhooks: Webhooks;

    constructor(options: ClientOptions = {}) {
        this.#core = new Core(
            { service: 'sms', version: VERSION, baseUrl: 'https://sms.hyzmat.biz/api/v1', env: 'HYZMAT_SMS_KEY' },
            options,
        );
        this.messages = new Messages(this.#core);
        this.devices = new Devices(this.#core);
        this.webhooks = new Webhooks(this.#core);
    }

    /** What is waiting right now, and whether a phone is online to send it. */
    queue(options?: RequestOptions): Promise<Queue> {
        return this.#core.call('GET', '/queue', { ...options });
    }

    /** Sent, delivered and failed messages of the last days. */
    stats(query?: Query<'getStats'>, options?: RequestOptions): Promise<Stats> {
        return this.#core.call('GET', '/stats', { ...options, query });
    }
}

class Messages {
    readonly #core: Core;
    constructor(core: Core) {
        this.#core = core;
    }

    /** Sends one SMS. It returns at once; the message goes out through your phone a moment later. */
    send(message: SendMessage, { idempotencyKey = crypto.randomUUID(), ...options }: SendOptions = {}): Promise<Message> {
        return this.#core.call('POST', '/messages', {
            ...options,
            json: message,
            headers: { 'idempotency-key': idempotencyKey },
        });
    }

    /** One page, newest first. With `after` it reads forward from that message: the way to poll for new texts. */
    list(query?: ListMessages, options?: RequestOptions): Promise<MessagePage> {
        return this.#core.call('GET', '/messages', { ...options, query });
    }

    /** All matching messages, page by page. With `after` it stops when there is nothing newer. */
    async *iterate(query: ListMessages = {}, options?: RequestOptions): AsyncGenerator<Message, void, undefined> {
        for (let page = query; ; ) {
            const { messages, next_before, next_after } = await this.list(page, options);
            yield* messages;
            if (query.after !== undefined) {
                if (messages.length === 0 || !next_after || next_after === page.after) return;
                page = { ...query, after: next_after };
            } else {
                if (!next_before) return;
                page = { ...query, before: next_before };
            }
        }
    }

    get(id: string, options?: RequestOptions): Promise<Message> {
        return this.#core.call('GET', `/messages/${seg(id)}`, { ...options });
    }

    /** Stops a message that has not left the phone yet. */
    cancel(id: string, options?: RequestOptions): Promise<Message> {
        return this.#core.call('POST', `/messages/${seg(id)}/cancel`, { ...options });
    }

    /** Queues a failed or expired message again. */
    retry(id: string, options?: RequestOptions): Promise<Message> {
        return this.#core.call('POST', `/messages/${seg(id)}/retry`, { ...options });
    }
}

class Devices {
    readonly #core: Core;
    constructor(core: Core) {
        this.#core = core;
    }

    /** The phones linked to this project. */
    list(query?: { limit?: number }, options?: RequestOptions): Promise<Device[]> {
        return this.#core.call('GET', '/devices', { ...options, query });
    }

    get(id: number, options?: RequestOptions): Promise<Device> {
        return this.#core.call('GET', `/devices/${seg(id)}`, { ...options });
    }
}

class Webhooks {
    readonly #core: Core;
    constructor(core: Core) {
        this.#core = core;
    }

    list(query?: { limit?: number }, options?: RequestOptions): Promise<Webhook[]> {
        return this.#core.call('GET', '/webhooks', { ...options, query });
    }

    /** The answer holds the `secret` for `verifyWebhook`. */
    create(webhook: CreateWebhook, options?: RequestOptions): Promise<Webhook> {
        return this.#core.call('POST', '/webhooks', { ...options, json: webhook });
    }

    update(id: number, changes: UpdateWebhook, options?: RequestOptions): Promise<Webhook> {
        return this.#core.call('PATCH', `/webhooks/${seg(id)}`, { ...options, json: changes });
    }

    delete(id: number, options?: RequestOptions): Promise<void> {
        return this.#core.call('DELETE', `/webhooks/${seg(id)}`, { ...options });
    }

    /** Sends a `webhook.test` event to the address. */
    test(id: number, options?: RequestOptions): Promise<void> {
        return this.#core.call('POST', `/webhooks/${seg(id)}/test`, { ...options });
    }

    /** The latest deliveries with the answers of your server: 50, or up to 200 with `limit`. */
    deliveries(id: number, query?: { limit?: number }, options?: RequestOptions): Promise<Delivery[]> {
        return this.#core.call('GET', `/webhooks/${seg(id)}/deliveries`, { ...options, query });
    }
}

/**
 * Checks that a webhook really comes from Hyzmat SMS and returns its event. Pass the body exactly as it arrived,
 * not parsed JSON. Throws a `HyzmatError` with code `invalid_signature` otherwise.
 */
export const verifyWebhook = (
    rawBody: string | Uint8Array,
    headers: Parameters<typeof verify>[1],
    secret: string,
    toleranceSeconds?: number,
): Promise<WebhookEvent> => verify<WebhookEvent>(rawBody, headers, secret, toleranceSeconds);
