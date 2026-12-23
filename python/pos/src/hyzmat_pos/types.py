"""What the API of Hyzmat POS takes and answers. Every type is a plain `dict` at run time.

Times are RFC 3339 strings, money is in 1/100 manat (`*_minor`), quantities in 1/1000 (`*_milli`).
"""

from collections.abc import Mapping, Sequence
from typing import Any, Literal, TypeAlias

from typing_extensions import NotRequired, TypedDict

KeyMode: TypeAlias = Literal["live", "test"]
"""Which world a key talks to: a real company or the sandbox."""
CommandStatus: TypeAlias = Literal["waiting", "done", "rejected", "expired"]
"""How far a change is. `waiting`: the till has not answered yet. `expired`: it did not come in
time.
"""
LinkResource: TypeAlias = Literal["product", "product_group", "category"]
"""What a link points to."""
SandboxOrders: TypeAlias = Literal["accept", "reject", "wait"]
"""What the simulated till does with a new order."""
ProductKind: TypeAlias = Literal["goods", "service"]
"""What is sold."""
Unit: TypeAlias = Literal["pcs", "kg", "l", "m", "pack"]
"""How a product is counted."""
StockMoveReason: TypeAlias = Literal[
    "correction", "found", "damaged", "expired", "own_use", "theft", "supplier_return", "other"
]
"""Why goods came in or went out. `found` only comes in, `supplier_return` only goes out,
`other` needs a note.
"""
DeliveryStatus: TypeAlias = Literal["pending", "ok", "failed"]
"""Whether a webhook delivery arrived."""
OrderState: TypeAlias = Literal["new", "accepted", "ready", "handed_over", "cancelled"]
"""How far an order is."""


class Key(TypedDict):
    """The key of this request."""

    id: str
    """Its id."""
    name: str
    """Its name."""
    app: str
    """The connected program. It is the `origin` of its orders and changes, and owns its links."""
    mode: KeyMode
    """`test` keys talk to the sandbox."""
    scopes: list[str]
    """What the key may do."""
    shop_ids: list[str] | None
    """None: every shop of the company."""
    company_name: str
    """The company."""
    currency: str
    """The currency of all amounts."""
    created_at: str
    """When it was made."""


class Shop(TypedDict):
    """One shop of the company."""

    id: str
    """Its id."""
    name: str
    """Its name."""
    business_type: str
    """`market`, `restaurant`, `cafe`, `clothes`, `pharmacy` or another one."""
    last_seen_at: str | None
    """When the till last sent something. What the API shows is as old as this."""
    online_buffer_milli: int
    """How much of each product is never offered online."""
    created_at: str
    """When it was made."""


class Barcode(TypedDict):
    """Part of a Product."""

    code: str
    """The code to scan."""
    kind: str
    """`ean13`, `ean8`, `upca`, `code128` or `internal`."""
    pack_qty_milli: int
    """How much one scan sells: 1000 for one piece, 12000 for a box of 12."""
    pack_price_minor: int | None
    """Price of the pack; none: the quantity times the price."""


class Product(TypedDict):
    """One thing a shop sells. A size or colour of a group is a product of its own."""

    id: str
    """Its id."""
    shop_id: str
    """The shop it belongs to."""
    name: str
    """The name in the shop's own language."""
    name_ru: str | None
    """The Russian name."""
    name_en: str | None
    """The English name."""
    kind: str
    """`goods` or `service`."""
    sku: str | None
    """The shop's own code."""
    unit: str
    """`pcs`, `kg`, `l`, `m` or `pack`."""
    category_id: str | None
    """The category."""
    group_id: str | None
    """The group this variant belongs to."""
    option_1: str | None
    """Value of the group's first option, such as `M`."""
    option_2: str | None
    """Value of the second option."""
    option_3: str | None
    """Value of the third option."""
    price_minor: int
    """The price that is charged for one unit."""
    cost_minor: NotRequired[int | None]
    """What the shop pays for one unit. Only with `costs:read`."""
    is_sellable: bool
    """Off: hidden from sale."""
    is_stock_tracked: bool
    """The shop counts it."""
    is_batch_tracked: bool
    """Kept in batches with an expiry date."""
    is_serial_tracked: bool
    """Every piece has its own number."""
    duration_minutes: int | None
    """Of a service."""
    photo_sha256: str | None
    """Changes when the photo does; get it with `GET /products/{id}/photo`."""
    brand: str | None
    """The brand."""
    detail: str | None
    """One free line."""
    full_price_minor: int | None
    """The price before a markdown."""
    is_prescription: bool
    """Sold only against a prescription."""
    shelf_place: str | None
    """Where it stands."""
    barcodes: list[Barcode]
    """The codes to scan."""
    created_at: str
    """When it was made."""
    updated_at: str
    """When it last changed."""


class ProductGroup(TypedDict):
    """One model in several sizes, colours or packs. Its variants are products with this
    `group_id`.
    """

    id: str
    """Its id."""
    shop_id: str
    """The shop it belongs to."""
    name: str
    """Its name."""
    name_ru: str | None
    """The Russian name."""
    name_en: str | None
    """The English name."""
    category_id: str | None
    """The category."""
    option_1_name: str | None
    """Name of the first option, such as `Size`."""
    option_2_name: str | None
    """Name of the second option."""
    option_3_name: str | None
    """Name of the third option."""
    photo_sha256: str | None
    """Changes when the photo does."""
    article: str | None
    """The maker's number of the model."""
    detail: str | None
    """One free line."""
    created_at: str
    """When it was made."""
    updated_at: str
    """When it last changed."""


class Category(TypedDict):
    """A category of products."""

    id: str
    """Its id."""
    shop_id: str
    """The shop it belongs to."""
    name: str
    """Its name."""
    name_ru: str | None
    """The Russian name."""
    name_en: str | None
    """The English name."""
    parent_id: str | None
    """The category above it."""
    sort_order: int
    """Small numbers come first."""
    created_at: str
    """When it was made."""
    updated_at: str
    """When it last changed."""


class Customer(TypedDict):
    """A customer of a shop."""

    id: str
    """Its id."""
    shop_id: str
    """The shop it belongs to."""
    name: str
    """Its name."""
    phone: str | None
    """The phone number."""
    note: str | None
    """A note."""
    is_active: bool
    """Off: no longer used."""
    created_at: str
    """When it was made."""
    updated_at: str
    """When it last changed."""


class StockLevel(TypedDict):
    """How much of a product a shop has."""

    product_id: str
    """The product."""
    shop_id: str
    """The shop it belongs to."""
    on_hand_milli: int
    """In the shop. Below 0 when more was sold than counted in."""
    reserved_milli: int
    """Set aside at the till for orders."""
    held_milli: int
    """Ordered online; the till has not seen it yet."""
    available_milli: int | None
    """Free to order online: on hand, less reserved, held and the buffer of the shop; never
    below 0. None: the shop does not count this product.
    """
    updated_at: str
    """When it last changed."""


class SaleLine(TypedDict):
    """Part of a Sale."""

    id: str
    """Its id."""
    product_id: str
    """The product."""
    name: str
    """As printed."""
    unit: str
    """`pcs`, `kg`, `l`, `m` or `pack`."""
    qty_milli: int
    """How much: 1000 is one piece or one kilogram."""
    unit_price_minor: int
    """The price of one unit."""
    total_minor: int
    """After discounts."""
    unit_cost_minor: NotRequired[int | None]
    """Only with `costs:read`."""


class SalePayment(TypedDict):
    """Part of a Sale."""

    method: str
    """`cash`, `card`, `debt` or another one."""
    amount_minor: int
    """How much money."""


class Sale(TypedDict):
    """A finished sale. Its values never change; goods that come back are a refund."""

    id: str
    """Its id."""
    shop_id: str
    """The shop it belongs to."""
    number: str
    """The receipt number."""
    kind: str
    """`market`, `restaurant`, or another way of selling; new ones may come."""
    source_id: str | None
    """The order, table or booking it came from."""
    customer_id: str | None
    """The customer."""
    staff_id: str
    """The cashier."""
    completed_at: str
    """When it was sold."""
    business_date: str
    """The day of the shop it counts for."""
    gross_minor: int
    """Before discounts."""
    line_discount_minor: int
    """Discounts on lines."""
    bill_discount_minor: int
    """Discount on the whole receipt."""
    surcharge_minor: int
    """Service charge."""
    total_minor: int
    """What the customer paid."""
    lines: list[SaleLine]
    """The lines."""
    payments: list[SalePayment]
    """How it was paid."""
    created_at: str
    """When it was made."""
    updated_at: str
    """When it last changed."""


class RefundLine(TypedDict):
    """Part of a Refund."""

    id: str
    """Its id."""
    sale_line_id: str | None
    """The `id` of the sale's line. None: taken back without a receipt."""
    product_id: str
    """The product."""
    name: str
    """Its name."""
    qty_milli: int
    """How much: 1000 is one piece or one kilogram."""
    amount_minor: int
    """How much money."""
    is_restocked: bool
    """The goods went back to the shelf."""


class RefundPayout(TypedDict):
    """Part of a Refund."""

    method: str
    """How the money went back."""
    amount_minor: int
    """How much money."""


class Refund(TypedDict):
    """Goods or money given back for a sale."""

    id: str
    """Its id."""
    shop_id: str
    """The shop it belongs to."""
    number: str
    """The shop's number."""
    sale_id: str | None
    """None: taken back without a receipt."""
    refunded_at: str
    """When it was given back."""
    business_date: str
    """The day of the shop it counts for."""
    amount_minor: int
    """How much money."""
    reason: str | None
    """Why."""
    lines: list[RefundLine]
    """The lines."""
    payouts: list[RefundPayout]
    """How the money went back."""
    created_at: str
    """When it was made."""
    updated_at: str
    """When it last changed."""


class OrderLine(TypedDict):
    """Part of an Order."""

    id: str
    """Its id."""
    product_id: str | None
    """None: something without a product, such as delivery."""
    name: str
    """Its name."""
    unit: str
    """`pcs`, `kg`, `l`, `m` or `pack`."""
    qty_milli: int
    """How much: 1000 is one piece or one kilogram."""
    unit_price_minor: int
    """The price of one unit."""
    total_minor: int
    """What it costs all together."""


class Order(TypedDict):
    """Goods somebody asked for: placed through the API or taken at the till."""

    id: str
    """Its id."""
    shop_id: str
    """The shop it belongs to."""
    number: str
    """The shop's number."""
    kind: str
    """`online`, `hold`, `special_order` or `takeaway`."""
    state: OrderState
    """`new`, `accepted`, `ready`, `handed_over` or `cancelled`."""
    origin: str
    """Who placed it: the app of a key, or `till`."""
    external_ref: str | None
    """Your own number."""
    customer_id: str | None
    """The customer."""
    customer_name: str | None
    """Name of the customer."""
    customer_phone: str | None
    """Phone of the customer."""
    ordered_at: str
    """When it was ordered."""
    promised_at: str | None
    """When the customer wants it."""
    expires_at: str | None
    """How long a new order waits for the shop. After it the goods are free again; the shop can
    still accept. None: the goods are kept until the order is closed.
    """
    accepted_at: str | None
    """When the shop accepted it."""
    ready_at: str | None
    """When it was ready."""
    closed_at: str | None
    """When it was handed over or cancelled."""
    cancel_reason: str | None
    """Why it was cancelled."""
    total_minor: int
    """What it costs all together."""
    paid_externally_minor: int
    """What comes to the shop through the app and not at the till."""
    sale_id: str | None
    """The sale it became."""
    note: str | None
    """A note."""
    lines: list[OrderLine]
    """The lines."""
    is_expired: bool
    """`expires_at` passed before the shop finished it: the goods are no longer kept."""
    created_at: str
    """When it was made."""
    updated_at: str
    """When it last changed."""


class OrderShortage(TypedDict):
    """A product of which less is free."""

    product_id: str
    """The product."""
    available_milli: int
    """How much is free to order."""


class Target(TypedDict):
    """The thing a command is about."""

    resource: str
    """What it is, such as `product`."""
    id: str
    """Its id."""


class Problem(TypedDict):
    """Why the till refused a command."""

    code: str
    """A code of the till in small letters, such as `catalog_edit_conflict`,
    `catalog_barcode_taken` or `stock_would_go_negative`.
    """
    error: str
    """English words for a person."""
    field: str | None
    """The field it is about, when the till names one."""


class Command(TypedDict):
    """A change on its way to the till. The till decides; ask again (with `wait` the answer
    comes when it is there) or let a webhook tell you: `command.finished`.
    """

    id: str
    """Its id."""
    shop_id: str
    """The shop it belongs to."""
    action: str
    """What was asked, such as `product.update`."""
    status: CommandStatus
    """`waiting`: the till has not answered yet. `expired`: it did not come in time. A late
    answer of the till can still turn it into `done` or `rejected`.
    """
    target: Target
    """What it changes. Known at once, also for a new thing."""
    problem: Problem | None
    """Why the till refused."""
    created_at: str
    """When it was made."""
    expires_at: str
    """Until when the till can do it."""
    finished_at: str | None
    """When the till answered."""


class Origin(TypedDict):
    """Which program asked for a change through the API. `None`: a person did it, or several
    changes came together. Skip what only your own app did.
    """

    app: str
    """The program: the app of a key."""
    command_id: str
    """Its command."""


class Change(TypedDict):
    """Something is new, different or gone. It carries no values: read them by id."""

    event: str
    """The name of the event, such as `product.changed`."""
    resource: str
    """What it is, such as `product`."""
    id: str
    """Its id."""
    shop_id: str
    """The shop it belongs to."""
    at: str
    """When it happened."""
    origin: Origin | None
    """Which program asked for it. `None`: a person did it, or several changes came together."""


class ChangePage(TypedDict):
    """A page of changes."""

    data: list[Change]
    """Oldest first."""
    next_cursor: str
    """Keep it after you worked off the page, and ask with it next time. It is always there."""
    has_more: bool
    """Ask again at once."""
    resync: bool
    """Changes are missing here. Read the lists again, then go on from `next_cursor`."""
    resync_shop_ids: list[str]
    """The shops it is about; empty: every shop."""


class Link(TypedDict):
    """Your id for a thing of a shop. Links belong to the app of the key."""

    resource: LinkResource
    """What it is, such as `product`."""
    external_id: str
    """Your id. One per app, resource and shop: the same id may name one product in each shop."""
    shop_id: str
    """The shop it belongs to."""
    id: str
    """Our id."""
    created_at: str
    """When it was made."""


class Webhook(TypedDict):
    """An address that gets the events of this key."""

    id: str
    """Its id."""
    url: str
    """Public https address, port 443 or 8443."""
    events: NotRequired[list[str]]
    """Empty or left out: every event the key may see."""
    active: bool
    """Off: nothing is sent."""
    off_reason: str | None
    """Why we turned it off: nothing arrived for 3 days."""
    secret: NotRequired[str]
    """Signs every delivery. Only in the answer to create."""
    created_at: str
    """When it was made."""


class Delivery(TypedDict):
    """One event on its way to a webhook."""

    id: str
    """The value of the `X-Hyzmat-Delivery` header."""
    event: str
    """The name of the event, such as `product.changed`."""
    status: DeliveryStatus
    """How far it is."""
    attempts: int
    """How often we tried."""
    last_status: int | None
    """HTTP status of the last attempt."""
    last_error: str | None
    """What went wrong last."""
    created_at: str
    """When it was made."""
    delivered_at: str | None
    """When it arrived."""


class Gone(TypedDict):
    """What was deleted."""

    id: str
    """Its id."""
    shop_id: str
    """The shop it belongs to."""


class Resync(TypedDict):
    """Which shops to read again."""

    shop_ids: list[str]
    """Empty: every shop."""


class TestEvent(TypedDict):
    """Nothing happened; only a test."""

    message: str
    """A test text."""


class ShopUpdate(TypedDict):
    """The only setting of a shop the API changes."""

    online_buffer_milli: int
    """How much of each product is never offered online, for goods that are sold at the till
    meanwhile.
    """


class BarcodeInput(TypedDict):
    """A code to scan."""

    code: str
    """EAN and UPC codes need a right check digit."""
    pack_qty_milli: NotRequired[int]
    """How much one scan sells."""
    pack_price_minor: NotRequired[int | None]
    """Price of the pack."""


class ProductCreate(TypedDict):
    """A new product."""

    shop_id: str
    """The shop it belongs to."""
    name: str
    """Its name."""
    name_ru: NotRequired[str | None]
    """The Russian name."""
    name_en: NotRequired[str | None]
    """The English name."""
    sku: NotRequired[str | None]
    """The shop's own code."""
    category_id: NotRequired[str | None]
    """The category."""
    cost_minor: NotRequired[int | None]
    """Needs `costs:write`."""
    full_price_minor: NotRequired[int | None]
    """The price before a markdown."""
    brand: NotRequired[str | None]
    """The brand."""
    detail: NotRequired[str | None]
    """One free line."""
    shelf_place: NotRequired[str | None]
    """Where it stands."""
    duration_minutes: NotRequired[int | None]
    """Of a service."""
    is_prescription: NotRequired[bool]
    """Sold only against a prescription."""
    kind: NotRequired[ProductKind]
    """What it is."""
    unit: NotRequired[Unit]
    """`pcs`, `kg`, `l`, `m` or `pack`."""
    price_minor: int
    """The price of one unit."""
    is_stock_tracked: NotRequired[bool]
    """Default: on for goods, off for services."""
    is_batch_tracked: NotRequired[bool]
    """Kept in batches with an expiry date."""
    is_serial_tracked: NotRequired[bool]
    """Every piece has its own number."""
    barcodes: NotRequired[Sequence[BarcodeInput]]
    """The codes to scan."""
    external_id: NotRequired[str]
    """Your own id of it: makes a link for the app of this key. Used again while the first one
    waits or lives, it is `conflict`.
    """


class ProductUpdate(TypedDict, total=False):
    """The fields to change; the others stay."""

    name: str
    """Its name."""
    name_ru: str | None
    """The Russian name."""
    name_en: str | None
    """The English name."""
    sku: str | None
    """The shop's own code."""
    category_id: str | None
    """The category."""
    cost_minor: int | None
    """Needs `costs:write`."""
    full_price_minor: int | None
    """The price before a markdown."""
    brand: str | None
    """The brand."""
    detail: str | None
    """One free line."""
    shelf_place: str | None
    """Where it stands."""
    duration_minutes: int | None
    """Of a service."""
    is_prescription: bool
    """Sold only against a prescription."""
    price_minor: int
    """The price of one unit."""
    is_sellable: bool
    """Off: hidden from sale."""
    is_stock_tracked: bool
    """The shop counts it."""
    barcodes_add: Sequence[str]
    """Codes to add."""
    barcodes_remove: Sequence[str]
    """Codes to take away."""
    expected: Mapping[str, Any]
    """The values you saw, by field. The till refuses the change with an edit conflict when one
    is different by now. Left out: the values our cloud has, with the waiting changes on
    top.
    """


class VariantInput(TypedDict):
    """One size, colour or pack of a group."""

    option_1: NotRequired[str]
    """Value of the first option."""
    option_2: NotRequired[str]
    """Value of the second option."""
    option_3: NotRequired[str]
    """Value of the third option."""
    sku: NotRequired[str | None]
    """The shop's own code."""
    price_minor: int
    """The price of one unit."""
    cost_minor: NotRequired[int | None]
    """Needs `costs:write`."""
    barcode: NotRequired[str]
    """The code to scan."""
    external_id: NotRequired[str]
    """Your own id of it: makes a link for the app of this key. Used again while the first one
    waits or lives, it is `conflict`.
    """


class ProductGroupCreate(TypedDict):
    """A new group with its variants."""

    shop_id: str
    """The shop it belongs to."""
    name: str
    """Its name."""
    name_ru: NotRequired[str | None]
    """The Russian name."""
    name_en: NotRequired[str | None]
    """The English name."""
    category_id: NotRequired[str | None]
    """The category."""
    option_1_name: str
    """Name of the first option, such as `Size`."""
    option_2_name: NotRequired[str | None]
    """Name of the second option."""
    option_3_name: NotRequired[str | None]
    """Name of the third option."""
    article: NotRequired[str | None]
    """The maker's number of the model."""
    detail: NotRequired[str | None]
    """One free line."""
    unit: NotRequired[Unit]
    """`pcs`, `kg`, `l`, `m` or `pack`."""
    is_stock_tracked: NotRequired[bool]
    """The shop counts it."""
    variants: Sequence[VariantInput]
    """The sizes, colours or packs."""
    external_id: NotRequired[str]
    """Your own id of it: makes a link for the app of this key. Used again while the first one
    waits or lives, it is `conflict`.
    """


class ProductGroupUpdate(TypedDict, total=False):
    """The fields to change; the others stay."""

    name: str
    """Its name."""
    name_ru: str | None
    """The Russian name."""
    name_en: str | None
    """The English name."""
    category_id: str | None
    """The category."""
    option_1_name: str
    """Name of the first option, such as `Size`."""
    option_2_name: str | None
    """Name of the second option."""
    option_3_name: str | None
    """Name of the third option."""
    article: str | None
    """The maker's number of the model."""
    detail: str | None
    """One free line."""
    expected: Mapping[str, Any]
    """The values you saw, by field. The till refuses the change with an edit conflict when one
    is different by now. Left out: the values our cloud has, with the waiting changes on
    top.
    """


class VariantsAdd(TypedDict):
    """More variants for a group."""

    variants: Sequence[VariantInput]
    """The sizes, colours or packs."""


class CategoryCreate(TypedDict):
    """A new category."""

    shop_id: str
    """The shop it belongs to."""
    name: str
    """Its name."""
    name_ru: NotRequired[str | None]
    """The Russian name."""
    name_en: NotRequired[str | None]
    """The English name."""
    parent_id: NotRequired[str | None]
    """The category above it."""
    sort_order: NotRequired[int]
    """Small numbers come first."""
    external_id: NotRequired[str]
    """Your own id of it: makes a link for the app of this key. Used again while the first one
    waits or lives, it is `conflict`.
    """


class CategoryUpdate(TypedDict, total=False):
    """The fields to change; the others stay."""

    name: str
    """Its name."""
    name_ru: str | None
    """The Russian name."""
    name_en: str | None
    """The English name."""
    parent_id: str | None
    """The category above it."""
    sort_order: int
    """Small numbers come first."""
    expected: Mapping[str, Any]
    """The values you saw, by field. The till refuses the change with an edit conflict when one
    is different by now. Left out: the values our cloud has, with the waiting changes on
    top.
    """


class CustomerCreate(TypedDict):
    """A new customer."""

    shop_id: str
    """The shop it belongs to."""
    name: str
    """Its name."""
    phone: NotRequired[str]
    """The phone number."""
    note: NotRequired[str]
    """A note."""


class CustomerUpdate(TypedDict, total=False):
    """The fields to change; the others stay."""

    name: str
    """Its name."""
    phone: str | None
    """The phone number."""
    note: str | None
    """A note."""
    is_active: bool
    """Off: no longer used."""
    expected: Mapping[str, Any]
    """The values you saw, by field. The till refuses the change with an edit conflict when one
    is different by now. Left out: the values our cloud has, with the waiting changes on
    top.
    """


class StockMoveCreate(TypedDict):
    """Goods that came in or went out beside a sale. An amount, not a new level: two changes at
    once add up.
    """

    shop_id: str
    """The shop it belongs to."""
    product_id: str
    """The product."""
    qty_milli: int
    """Above 0: comes in. Below 0: goes out. Never 0."""
    reason: StockMoveReason
    """`found` only comes in, `supplier_return` only goes out; `other` needs a note."""
    note: NotRequired[str]
    """A note."""


class OrderLineCreate(TypedDict):
    """One product. Delivery is one too: a product of the kind `service`."""

    product_id: str
    """The product."""
    name: NotRequired[str]
    """Default: the name of the product."""
    qty_milli: int
    """How much: 1000 is one piece or one kilogram."""
    unit_price_minor: NotRequired[int]
    """Default: today's price in the shop."""
    discount_minor: NotRequired[int]
    """Off the whole line, for whole pieces. The shop sees the price after it; when that does
    not divide, the last piece is a line of its own.
    """


class OrderCreate(TypedDict):
    """An order for a shop. The goods are held at once; the shop accepts or refuses."""

    shop_id: str
    """The shop it belongs to."""
    external_ref: str
    """Your own number of the order. In one shop the same number is the same order; a try that
    ended `rejected` or `expired` frees it.
    """
    lines: Sequence[OrderLineCreate]
    """The lines."""
    customer_name: NotRequired[str]
    """Name of the customer."""
    customer_phone: NotRequired[str]
    """Phone of the customer."""
    customer_id: NotRequired[str]
    """The customer."""
    note: NotRequired[str]
    """A note."""
    promised_at: NotRequired[str]
    """When the customer wants it."""
    expires_at: NotRequired[str]
    """Until when the shop can answer and the goods are held. Default 24 hours, at most 7 days.
    An order the till did not see by then never arrives.
    """
    paid_externally_minor: NotRequired[int]
    """What comes to the shop through you and not at the till: paid by card in your app, or
    cash your courier collects. At most what the order costs.
    """


class OrderCancel(TypedDict):
    """Why."""

    reason: str
    """The shop reads it."""


class LinkPut(TypedDict):
    """Your id for a thing of a shop."""

    resource: LinkResource
    """What it is, such as `product`."""
    external_id: str
    """Your id. One per app, resource and shop: the same id may name one product in each shop."""
    shop_id: str
    """The shop it belongs to."""
    id: str
    """Our id."""


class WebhookCreate(TypedDict):
    """A new webhook."""

    url: str
    """Public https address, port 443 or 8443."""
    events: NotRequired[Sequence[str]]
    """Empty or left out: every event the key may see."""


class WebhookUpdate(TypedDict, total=False):
    """The fields to change."""

    url: str
    """Public https address, port 443 or 8443."""
    events: Sequence[str]
    """Empty: every event the key may see. Left out: stays as it is."""
    active: bool
    """Turn it off or on again. Turned on, it goes on where it stopped."""


class SandboxTill(TypedDict):
    """How the simulated till behaves."""

    is_online: bool
    """Off: commands wait, as when a shop has no internet."""
    orders: SandboxOrders
    """What it does with a new order."""


class SandboxSaleLine(TypedDict):
    """One product of a simulated sale."""

    product_id: str
    """The product."""
    qty_milli: int
    """How much: 1000 is one piece or one kilogram."""


class SandboxSaleCreate(TypedDict):
    """What the simulated till sells."""

    shop_id: str
    """The shop it belongs to."""
    lines: Sequence[SandboxSaleLine]
    """The lines."""


class ProductPage(TypedDict):
    """One page of products."""

    data: list[Product]
    next_cursor: str | None
    """Send it as `cursor` for the next page; `None` on the last one."""


class ProductGroupPage(TypedDict):
    """One page of product groups."""

    data: list[ProductGroup]
    next_cursor: str | None
    """Send it as `cursor` for the next page; `None` on the last one."""


class CategoryPage(TypedDict):
    """One page of categories."""

    data: list[Category]
    next_cursor: str | None
    """Send it as `cursor` for the next page; `None` on the last one."""


class CustomerPage(TypedDict):
    """One page of customers."""

    data: list[Customer]
    next_cursor: str | None
    """Send it as `cursor` for the next page; `None` on the last one."""


class StockLevelPage(TypedDict):
    """One page of stock levels."""

    data: list[StockLevel]
    next_cursor: str | None
    """Send it as `cursor` for the next page; `None` on the last one."""


class SalePage(TypedDict):
    """One page of sales."""

    data: list[Sale]
    next_cursor: str | None
    """Send it as `cursor` for the next page; `None` on the last one."""


class RefundPage(TypedDict):
    """One page of refunds."""

    data: list[Refund]
    next_cursor: str | None
    """Send it as `cursor` for the next page; `None` on the last one."""


class OrderPage(TypedDict):
    """One page of orders."""

    data: list[Order]
    next_cursor: str | None
    """Send it as `cursor` for the next page; `None` on the last one."""


class CommandPage(TypedDict):
    """One page of commands."""

    data: list[Command]
    next_cursor: str | None
    """Send it as `cursor` for the next page; `None` on the last one."""


class LinkPage(TypedDict):
    """One page of links."""

    data: list[Link]
    next_cursor: str | None
    """Send it as `cursor` for the next page; `None` on the last one."""


class ListProducts(TypedDict, total=False):
    """Which products to list."""

    shop_id: str
    """Only this shop."""
    ids: Sequence[str]
    """Only these, up to 100."""
    barcode: str
    """The product with this code."""
    sku: str
    """The product with the shop's own code."""
    group_id: str
    """The variants of a group."""
    category_id: str
    """The products of a category."""
    limit: int
    """How many on a page: 1 to 200, 100 when unset."""
    cursor: str
    """`next_cursor` of the page before."""


class ListProductGroups(TypedDict, total=False):
    """Which groups to list."""

    shop_id: str
    """Only this shop."""
    ids: Sequence[str]
    """Only these, up to 100."""
    limit: int
    """How many on a page: 1 to 200, 100 when unset."""
    cursor: str
    """`next_cursor` of the page before."""


class ListCategories(TypedDict, total=False):
    """Which categories to list."""

    shop_id: str
    """Only this shop."""
    ids: Sequence[str]
    """Only these, up to 100."""
    limit: int
    """How many on a page: 1 to 200, 100 when unset."""
    cursor: str
    """`next_cursor` of the page before."""


class ListCustomers(TypedDict, total=False):
    """Which customers to list."""

    shop_id: str
    """Only this shop."""
    ids: Sequence[str]
    """Only these, up to 100."""
    phone: str
    """The customer with this number."""
    limit: int
    """How many on a page: 1 to 200, 100 when unset."""
    cursor: str
    """`next_cursor` of the page before."""


class ListStock(TypedDict, total=False):
    """Which stock levels to list."""

    shop_id: str
    """Only this shop."""
    ids: Sequence[str]
    """Only these products, up to 100."""
    limit: int
    """How many on a page: 1 to 200, 100 when unset."""
    cursor: str
    """`next_cursor` of the page before."""


class ListSales(TypedDict, total=False):
    """Which sales to list."""

    shop_id: str
    """Only this shop."""
    ids: Sequence[str]
    """Only these, up to 100."""
    from_: str
    """Completed at this time or later."""
    to: str
    """Completed before this time."""
    newest: bool
    """The newest first."""
    limit: int
    """How many on a page: 1 to 200, 100 when unset."""
    cursor: str
    """`next_cursor` of the page before."""


class ListRefunds(TypedDict, total=False):
    """Which refunds to list."""

    shop_id: str
    """Only this shop."""
    ids: Sequence[str]
    """Only these, up to 100."""
    sale_id: str
    """The refunds of one sale."""
    from_: str
    """Given back at this time or later."""
    to: str
    """Given back before this time."""
    newest: bool
    """The newest first."""
    limit: int
    """How many on a page: 1 to 200, 100 when unset."""
    cursor: str
    """`next_cursor` of the page before."""


class ListOrders(TypedDict, total=False):
    """Which orders to list."""

    shop_id: str
    """Only this shop."""
    ids: Sequence[str]
    """Only these, up to 100."""
    state: OrderState
    """Only orders in this state."""
    external_ref: str
    """Your own number."""
    from_: str
    """Ordered at this time or later."""
    to: str
    """Ordered before this time."""
    newest: bool
    """The newest first."""
    limit: int
    """How many on a page: 1 to 200, 100 when unset."""
    cursor: str
    """`next_cursor` of the page before."""


class ListChanges(TypedDict, total=False):
    """Which changes to read."""

    cursor: str
    """`next_cursor` of the last answer."""
    shop_id: str
    """Only this shop."""
    limit: int
    """How many on a page: 1 to 200, 100 when unset."""


class ListCommands(TypedDict, total=False):
    """Which commands to list."""

    shop_id: str
    """Only this shop."""
    waiting: bool
    """Only those the till has not answered."""
    limit: int
    """How many on a page: 1 to 200, 100 when unset."""
    cursor: str
    """`next_cursor` of the page before."""


class ListLinks(TypedDict, total=False):
    """Which links to list."""

    shop_id: str
    """Only this shop."""
    resource: LinkResource
    """Only links to this kind of thing."""
    external_id: str
    """The link of your own id."""
    id: str
    """The links of our id."""
    limit: int
    """How many on a page: 1 to 200, 100 when unset."""
    cursor: str
    """`next_cursor` of the page before."""


class ProductEvent(TypedDict):
    """A product is new or different."""

    event: Literal["product.created", "product.changed"]
    sequence: int
    """Grows with every try of this webhook. Keep the highest per thing and skip lower ones."""
    created_at: str
    shop_id: str | None
    origin: Origin | None
    """The program that asked for the change. `None`: a person did it. Skip your own."""
    data: Product


class ProductGroupEvent(TypedDict):
    """A product group is new or different."""

    event: Literal["product_group.created", "product_group.changed"]
    sequence: int
    """Grows with every try of this webhook. Keep the highest per thing and skip lower ones."""
    created_at: str
    shop_id: str | None
    origin: Origin | None
    """The program that asked for the change. `None`: a person did it. Skip your own."""
    data: ProductGroup


class CategoryEvent(TypedDict):
    """A category is new or different."""

    event: Literal["category.created", "category.changed"]
    sequence: int
    """Grows with every try of this webhook. Keep the highest per thing and skip lower ones."""
    created_at: str
    shop_id: str | None
    origin: Origin | None
    """The program that asked for the change. `None`: a person did it. Skip your own."""
    data: Category


class CustomerEvent(TypedDict):
    """A customer is new or different."""

    event: Literal["customer.created", "customer.changed"]
    sequence: int
    """Grows with every try of this webhook. Keep the highest per thing and skip lower ones."""
    created_at: str
    shop_id: str | None
    origin: Origin | None
    """The program that asked for the change. `None`: a person did it. Skip your own."""
    data: Customer


class SaleEvent(TypedDict):
    """Something was sold, or a sale is different."""

    event: Literal["sale.created", "sale.changed"]
    sequence: int
    """Grows with every try of this webhook. Keep the highest per thing and skip lower ones."""
    created_at: str
    shop_id: str | None
    origin: Origin | None
    """The program that asked for the change. `None`: a person did it. Skip your own."""
    data: Sale


class RefundEvent(TypedDict):
    """Something was given back, or a refund is different."""

    event: Literal["refund.created", "refund.changed"]
    sequence: int
    """Grows with every try of this webhook. Keep the highest per thing and skip lower ones."""
    created_at: str
    shop_id: str | None
    origin: Origin | None
    """The program that asked for the change. `None`: a person did it. Skip your own."""
    data: Refund


class OrderEvent(TypedDict):
    """An order is new or different."""

    event: Literal["order.created", "order.changed"]
    sequence: int
    """Grows with every try of this webhook. Keep the highest per thing and skip lower ones."""
    created_at: str
    shop_id: str | None
    origin: Origin | None
    """The program that asked for the change. `None`: a person did it. Skip your own."""
    data: Order


class GoneEvent(TypedDict):
    """Something was deleted."""

    event: Literal[
        "product.deleted",
        "product_group.deleted",
        "category.deleted",
        "customer.deleted",
        "order.deleted",
    ]
    sequence: int
    """Grows with every try of this webhook. Keep the highest per thing and skip lower ones."""
    created_at: str
    shop_id: str | None
    origin: Origin | None
    """The program that asked for the change. `None`: a person did it. Skip your own."""
    data: Gone


class StockEvent(TypedDict):
    """The stock of a product is different."""

    event: Literal["stock.changed"]
    sequence: int
    """Grows with every try of this webhook. Keep the highest per thing and skip lower ones."""
    created_at: str
    shop_id: str | None
    origin: Origin | None
    """The program that asked for the change. `None`: a person did it. Skip your own."""
    data: StockLevel


class CommandEvent(TypedDict):
    """A till has answered, or a command expired."""

    event: Literal["command.finished"]
    sequence: int
    """Grows with every try of this webhook. Keep the highest per thing and skip lower ones."""
    created_at: str
    shop_id: str | None
    origin: Origin | None
    """The program that asked for the change. `None`: a person did it. Skip your own."""
    data: Command


class ResyncEvent(TypedDict):
    """Some events are missing. Read the lists again."""

    event: Literal["resync"]
    sequence: int
    """Grows with every try of this webhook. Keep the highest per thing and skip lower ones."""
    created_at: str
    shop_id: str | None
    origin: Origin | None
    """The program that asked for the change. `None`: a person did it. Skip your own."""
    data: Resync


class WebhookTestEvent(TypedDict):
    """The delivery of `webhooks.test`."""

    event: Literal["webhook.test"]
    sequence: int
    """Grows with every try of this webhook. Keep the highest per thing and skip lower ones."""
    created_at: str
    shop_id: str | None
    origin: Origin | None
    """The program that asked for the change. `None`: a person did it. Skip your own."""
    data: TestEvent


WebhookEvent: TypeAlias = (
    ProductEvent
    | ProductGroupEvent
    | CategoryEvent
    | CustomerEvent
    | SaleEvent
    | RefundEvent
    | OrderEvent
    | GoneEvent
    | StockEvent
    | CommandEvent
    | ResyncEvent
    | WebhookTestEvent
)
"""What Hyzmat posts to your webhook. Branch on `event["event"]`."""
