import { type ClientOptions, Core, type RequestOptions, verifyWebhook as verify } from '@hyzmat/core';
import {
    Categories,
    Changes,
    Commands,
    Customers,
    Links,
    Orders,
    ProductGroups,
    Products,
    Refunds,
    Sales,
    Sandbox,
    Shops,
    Stock,
    Webhooks,
} from './resources.js';
import type { Key } from './schema.js';
import type { WebhookEvent } from './types.js';

/** The same as in package.json. */
const VERSION = '1.0.0';

export { type ClientOptions, HyzmatError, type RequestOptions } from '@hyzmat/core';
export type {
    Barcode,
    BarcodeInput,
    Category,
    CategoryCreate,
    CategoryUpdate,
    Change,
    Changes,
    Command,
    Customer,
    CustomerCreate,
    CustomerUpdate,
    Delivery,
    Gone,
    Key,
    Link,
    LinkPut,
    Order,
    OrderCancel,
    OrderCreate,
    OrderLine,
    OrderLineCreate,
    OrderShortage,
    Origin,
    Problem,
    Product,
    ProductCreate,
    ProductGroup,
    ProductGroupCreate,
    ProductGroupUpdate,
    ProductUpdate,
    Refund,
    RefundLine,
    RefundPayout,
    Resync,
    Sale,
    SaleLine,
    SalePayment,
    SandboxSaleCreate,
    SandboxSaleLine,
    SandboxTill,
    Shop,
    ShopUpdate,
    Stock,
    StockMoveCreate,
    Target,
    TestEvent,
    VariantInput,
    VariantsAdd,
    Webhook,
    WebhookCreate,
    WebhookUpdate,
} from './schema.js';
export type * from './types.js';

/** The client for Hyzmat POS. Use it on your server only: the key can change the shop. */
export class HyzmatPos {
    readonly #core: Core;
    readonly shops: Shops;
    readonly products: Products;
    readonly productGroups: ProductGroups;
    readonly categories: Categories;
    readonly customers: Customers;
    readonly stock: Stock;
    readonly sales: Sales;
    readonly refunds: Refunds;
    readonly orders: Orders;
    readonly changes: Changes;
    readonly commands: Commands;
    readonly links: Links;
    readonly webhooks: Webhooks;
    readonly sandbox: Sandbox;

    constructor(options: ClientOptions = {}) {
        const core = new Core({ service: 'pos', version: VERSION, baseUrl: 'https://pos.hyzmat.biz/api/v1', env: 'HYZMAT_POS_KEY' }, options);
        this.#core = core;
        this.shops = new Shops(core);
        this.products = new Products(core);
        this.productGroups = new ProductGroups(core);
        this.categories = new Categories(core);
        this.customers = new Customers(core);
        this.stock = new Stock(core);
        this.sales = new Sales(core);
        this.refunds = new Refunds(core);
        this.orders = new Orders(core);
        this.changes = new Changes(core);
        this.commands = new Commands(core);
        this.links = new Links(core);
        this.webhooks = new Webhooks(core);
        this.sandbox = new Sandbox(core);
    }

    /** What this key is and may do. */
    me(options?: RequestOptions): Promise<Key> {
        return this.#core.call('GET', '/me', { ...options });
    }
}

/**
 * Checks that a webhook really comes from Hyzmat POS and returns its event. Pass the body exactly as it arrived,
 * not parsed JSON. Throws a `HyzmatError` with code `invalid_signature` otherwise.
 */
export const verifyWebhook = (
    rawBody: string | Uint8Array,
    headers: Parameters<typeof verify>[1],
    secret: string,
    toleranceSeconds?: number,
): Promise<WebhookEvent> => verify<WebhookEvent>(rawBody, headers, secret, toleranceSeconds);
