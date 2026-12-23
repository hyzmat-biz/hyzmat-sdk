import { type Core, HyzmatError, type RequestOptions, seg, sleep } from '@hyzmat/core';
import type {
    Category,
    CategoryCreate,
    CategoryUpdate,
    Changes as ChangePage,
    Command,
    Customer,
    CustomerCreate,
    CustomerUpdate,
    Delivery,
    Link,
    LinkPut,
    Order,
    OrderCancel,
    OrderCreate,
    Product,
    ProductCreate,
    ProductGroup,
    ProductGroupCreate,
    ProductGroupUpdate,
    ProductUpdate,
    Refund,
    Sale,
    SandboxSaleCreate,
    SandboxTill,
    Shop,
    ShopUpdate,
    Stock as StockLevel,
    StockMoveCreate,
    VariantsAdd,
    Webhook,
    WebhookCreate,
    WebhookUpdate,
} from './schema.js';
import type {
    ListCategories,
    ListChanges,
    ListCommands,
    ListCustomers,
    ListLinks,
    ListOrders,
    ListProductGroups,
    ListProducts,
    ListRefunds,
    ListSales,
    ListStock,
    Page,
    PhotoOptions,
    WaitOptions,
    WriteOptions,
} from './types.js';

/** The longest the server keeps one question open, in seconds. */
const LONGEST_WAIT = 20;

/** The key of a write: yours, or a new one when there is none. */
const keyOf = (own: string | undefined): string => {
    if (!own?.trim()) return crypto.randomUUID();
    if (/^[\x20-\x7e]{1,128}$/.test(own)) return own;
    throw new HyzmatError(0, 'invalid_argument', 'idempotencyKey must be up to 128 printable ASCII characters.');
};

/** A write that a till carries out. Its key makes it safe to send again. */
const write = async (core: Core, method: string, path: string, { idempotencyKey, ...options }: WriteOptions = {}, json?: unknown) =>
    core.call<Command>(method, path, { ...options, json, headers: { 'idempotency-key': keyOf(idempotencyKey) } });

/** What every list and its single things have in common. */
class Reads<T, Q extends { cursor?: string }> {
    readonly #core: Core;
    readonly #path: string;
    constructor(core: Core, path: string) {
        this.#core = core;
        this.#path = path;
    }

    /** One page. Go on with `cursor: page.next_cursor`. */
    list(query?: Q, options?: RequestOptions): Promise<Page<T>> {
        return this.#core.call('GET', this.#path, { ...options, query });
    }

    /** Everything that matches, page by page. */
    async *iterate(query?: Q, options?: RequestOptions): AsyncGenerator<T, void, undefined> {
        for (let page = query; ; ) {
            const { data, next_cursor } = await this.list(page, options);
            yield* data;
            if (!next_cursor) return;
            page = { ...query, cursor: next_cursor } as Q;
        }
    }
}

class Things<T, Q extends { cursor?: string }> extends Reads<T, Q> {
    readonly #core: Core;
    readonly #path: string;
    constructor(core: Core, path: string) {
        super(core, path);
        this.#core = core;
        this.#path = path;
    }

    get(id: string, options?: RequestOptions): Promise<T> {
        return this.#core.call('GET', `${this.#path}/${seg(id)}`, { ...options });
    }
}

/** Things a till makes, changes and deletes. Each write answers with a `Command`: the till decides. */
class Catalog<T, Q extends { cursor?: string }, New, Update> extends Things<T, Q> {
    readonly #core: Core;
    readonly #path: string;
    constructor(core: Core, path: string) {
        super(core, path);
        this.#core = core;
        this.#path = path;
    }

    /** Makes a new one. `target.id` of the answer is its id, known at once. */
    create(body: New, options?: WriteOptions): Promise<Command> {
        return write(this.#core, 'POST', this.#path, options, body);
    }

    /** Changes the given fields. With `expected` the till refuses when a value is another one by now. */
    update(id: string, changes: Update, options?: WriteOptions): Promise<Command> {
        return write(this.#core, 'PATCH', `${this.#path}/${seg(id)}`, options, changes);
    }

    delete(id: string, options?: WriteOptions): Promise<Command> {
        return write(this.#core, 'DELETE', `${this.#path}/${seg(id)}`, options);
    }
}

export class Shops {
    readonly #core: Core;
    constructor(core: Core) {
        this.#core = core;
    }

    /** The shops this key sees. */
    async list(options?: RequestOptions): Promise<Shop[]> {
        return (await this.#core.call<Page<Shop>>('GET', '/shops', { ...options })).data;
    }

    get(id: string, options?: RequestOptions): Promise<Shop> {
        return this.#core.call('GET', `/shops/${seg(id)}`, { ...options });
    }

    /** Sets how much of each product is never offered online. */
    update(id: string, changes: ShopUpdate, options?: RequestOptions): Promise<Shop> {
        return this.#core.call('PATCH', `/shops/${seg(id)}`, { ...options, json: changes });
    }
}

export class Products extends Catalog<Product, ListProducts, ProductCreate, ProductUpdate> {
    readonly #core: Core;
    constructor(core: Core) {
        super(core, '/products');
        this.#core = core;
    }

    /** The picture. `photo_sha256` of the product says when it is another one. */
    photo(id: string, options?: RequestOptions): Promise<Uint8Array> {
        return this.#core.call('GET', `/products/${seg(id)}/photo`, { ...options, as: 'bytes' });
    }

    /** Gives the product a picture: JPEG or PNG, up to 2 MB. */
    async setPhoto(
        id: string,
        photo: Uint8Array | ArrayBuffer | Blob,
        { contentType, idempotencyKey, ...options }: PhotoOptions,
    ): Promise<Command> {
        return this.#core.call('PUT', `/products/${seg(id)}/photo`, {
            ...options,
            body: photo as Blob,
            headers: { 'content-type': contentType, 'idempotency-key': keyOf(idempotencyKey) },
        });
    }
}

export class ProductGroups extends Catalog<ProductGroup, ListProductGroups, ProductGroupCreate, ProductGroupUpdate> {
    readonly #core: Core;
    constructor(core: Core) {
        super(core, '/product-groups');
        this.#core = core;
    }

    photo(id: string, options?: RequestOptions): Promise<Uint8Array> {
        return this.#core.call('GET', `/product-groups/${seg(id)}/photo`, { ...options, as: 'bytes' });
    }

    /** More sizes, colours or packs of the group. */
    addVariants(id: string, body: VariantsAdd, options?: WriteOptions): Promise<Command> {
        return write(this.#core, 'POST', `/product-groups/${seg(id)}/variants`, options, body);
    }
}

export class Categories extends Catalog<Category, ListCategories, CategoryCreate, CategoryUpdate> {
    constructor(core: Core) {
        super(core, '/categories');
    }
}

export class Customers extends Catalog<Customer, ListCustomers, CustomerCreate, CustomerUpdate> {
    constructor(core: Core) {
        super(core, '/customers');
    }
}

export class Sales extends Things<Sale, ListSales> {
    constructor(core: Core) {
        super(core, '/sales');
    }
}

export class Refunds extends Things<Refund, ListRefunds> {
    constructor(core: Core) {
        super(core, '/refunds');
    }
}

export class Stock extends Reads<StockLevel, ListStock> {
    readonly #core: Core;
    constructor(core: Core) {
        super(core, '/stock');
        this.#core = core;
    }

    get(productId: string, options?: RequestOptions): Promise<StockLevel> {
        return this.#core.call('GET', `/stock/${seg(productId)}`, { ...options });
    }

    /** Goods that came in or went out beside a sale: an amount, not a new level. */
    move(body: StockMoveCreate, options?: WriteOptions): Promise<Command> {
        return write(this.#core, 'POST', '/stock-moves', options, body);
    }
}

export class Orders extends Things<Order, ListOrders> {
    readonly #core: Core;
    constructor(core: Core) {
        super(core, '/orders');
        this.#core = core;
    }

    /** Places an order. The goods are kept at once; the shop accepts or refuses. Too few left is `out_of_stock`. */
    create(order: OrderCreate, options?: WriteOptions): Promise<Command> {
        return write(this.#core, 'POST', '/orders', options, order);
    }

    cancel(id: string, body: OrderCancel, options?: WriteOptions): Promise<Command> {
        return write(this.#core, 'POST', `/orders/${seg(id)}/cancel`, options, body);
    }
}

export class Changes {
    readonly #core: Core;
    constructor(core: Core) {
        this.#core = core;
    }

    /**
     * What changed since the cursor, oldest first. Without a cursor the answer is empty and `next_cursor` is now.
     * Keep `next_cursor` after you worked off a page and ask with it next time; with `has_more` ask at once.
     * With `resync` some changes are missing: read the lists again, then go on.
     */
    list(query?: ListChanges, options?: RequestOptions): Promise<ChangePage> {
        return this.#core.call('GET', '/changes', { ...options, query });
    }
}

export class Commands extends Reads<Command, ListCommands> {
    readonly #core: Core;
    constructor(core: Core) {
        super(core, '/commands');
        this.#core = core;
    }

    /** With `wait` (up to 20 seconds) the answer comes as soon as the till is done. */
    get(id: string, query?: { wait?: number }, options?: RequestOptions): Promise<Command> {
        // The question stays open for a while, so it needs more time than other requests.
        const timeout = options?.timeout ?? (query?.wait ? this.#core.timeout + query.wait * 1000 : undefined);
        return this.#core.call('GET', `/commands/${seg(id)}`, { ...options, timeout, query });
    }

    /**
     * Waits until the till has answered and gives the command back: `done`, `rejected` (see `problem`) or `expired`.
     * When the time is over it is still `waiting`: the till is off or has no internet, and does it later.
     * When Hyzmat itself does not answer, the usual retries come on top of the time.
     */
    async waitFor(command: Command | string, { timeout = 60_000, signal }: WaitOptions = {}): Promise<Command> {
        const id = typeof command === 'string' ? command : command.id;
        const end = Date.now() + timeout;
        for (;;) {
            const asked = Date.now();
            const wait = Math.min(LONGEST_WAIT, Math.max(0, Math.ceil((end - asked) / 1000)));
            const now = await this.get(id, { wait }, { signal });
            if (now.status !== 'waiting' || Date.now() >= end) return now;
            await sleep(Math.max(0, Math.min(1000 - (Date.now() - asked), end - Date.now())), signal);
        }
    }
}

export class Links extends Reads<Link, ListLinks> {
    readonly #core: Core;
    constructor(core: Core) {
        super(core, '/links');
        this.#core = core;
    }

    /** Ties your id to a thing of a shop. The same link again changes nothing. */
    put(link: LinkPut, options?: RequestOptions): Promise<Link> {
        return this.#core.call('PUT', '/links', { ...options, json: link });
    }

    delete(resource: Link['resource'], externalId: string, query: { shop_id: string }, options?: RequestOptions): Promise<void> {
        return this.#core.call('DELETE', `/links/${resource}/${seg(externalId)}`, { ...options, query });
    }
}

export class Webhooks {
    readonly #core: Core;
    constructor(core: Core) {
        this.#core = core;
    }

    list(options?: RequestOptions): Promise<Webhook[]> {
        return this.#core.call('GET', '/webhooks', { ...options });
    }

    /** Only this answer holds the `secret` for `verifyWebhook`. */
    create(webhook: WebhookCreate, options?: RequestOptions): Promise<Webhook> {
        return this.#core.call('POST', '/webhooks', { ...options, json: webhook });
    }

    get(id: string, options?: RequestOptions): Promise<Webhook> {
        return this.#core.call('GET', `/webhooks/${seg(id)}`, { ...options });
    }

    update(id: string, changes: WebhookUpdate, options?: RequestOptions): Promise<Webhook> {
        return this.#core.call('PATCH', `/webhooks/${seg(id)}`, { ...options, json: changes });
    }

    delete(id: string, options?: RequestOptions): Promise<void> {
        return this.#core.call('DELETE', `/webhooks/${seg(id)}`, { ...options });
    }

    /** Sends a `webhook.test` event to the address. */
    test(id: string, options?: RequestOptions): Promise<void> {
        return this.#core.call('POST', `/webhooks/${seg(id)}/test`, { ...options });
    }

    /** What was sent in the last 30 days, newest first. */
    deliveries(id: string, query?: { limit?: number }, options?: RequestOptions): Promise<Delivery[]> {
        return this.#core.call('GET', `/webhooks/${seg(id)}/deliveries`, { ...options, query });
    }
}

/** A simulated till to try things with. Only for keys that start with `hzp_test_`. */
export class Sandbox {
    readonly #core: Core;
    constructor(core: Core) {
        this.#core = core;
    }

    till(options?: RequestOptions): Promise<SandboxTill> {
        return this.#core.call('GET', '/sandbox/till', { ...options });
    }

    /** Turns the till off and on, and says what it does with new orders. */
    setTill(till: SandboxTill, options?: RequestOptions): Promise<SandboxTill> {
        return this.#core.call('PUT', '/sandbox/till', { ...options, json: till });
    }

    /** Sells something at the till, as a cashier would. */
    sale(body: SandboxSaleCreate, options?: RequestOptions): Promise<Sale> {
        return this.#core.call('POST', '/sandbox/sales', { ...options, json: body });
    }

    /** Puts the sandbox back to how it began. */
    reset(options?: RequestOptions): Promise<void> {
        return this.#core.call('POST', '/sandbox/reset', { ...options });
    }
}
