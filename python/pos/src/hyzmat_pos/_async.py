from __future__ import annotations

import builtins
from asyncio import sleep
from collections.abc import AsyncIterator, Mapping
from math import ceil
from time import monotonic
from types import TracebackType
from typing import Any, Literal
from uuid import uuid4

import httpx
from hyzmat_core import AsyncCore, HyzmatError, Settings, compact, seg
from typing_extensions import Unpack

from ._version import __version__
from .types import (
    Category,
    CategoryCreate,
    CategoryPage,
    CategoryUpdate,
    ChangePage,
    Command,
    CommandPage,
    Customer,
    CustomerCreate,
    CustomerPage,
    CustomerUpdate,
    Delivery,
    Key,
    Link,
    LinkPage,
    LinkPut,
    LinkResource,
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
    Order,
    OrderCancel,
    OrderCreate,
    OrderPage,
    Product,
    ProductCreate,
    ProductGroup,
    ProductGroupCreate,
    ProductGroupPage,
    ProductGroupUpdate,
    ProductPage,
    ProductUpdate,
    Refund,
    RefundPage,
    Sale,
    SalePage,
    SandboxSaleCreate,
    SandboxTill,
    Shop,
    ShopUpdate,
    StockLevel,
    StockLevelPage,
    StockMoveCreate,
    VariantsAdd,
    Webhook,
    WebhookCreate,
    WebhookUpdate,
)

BASE_URL = "https://pos.hyzmat.biz/api/v1"
LONGEST_WAIT = 20
"""The longest the server keeps one question open, in seconds."""


def _query(params: Mapping[str, Any]) -> dict[str, Any]:
    """`from` is a word of Python, so the argument is `from_`."""
    return {name.rstrip("_"): value for name, value in params.items()}


def _key(own: str | None) -> str:
    """The key of a write: yours, or a new one when there is none."""
    if own is None or not own.strip():
        return str(uuid4())
    if len(own) > 128 or not (own.isascii() and own.isprintable()):
        text = "idempotency_key must be up to 128 printable ASCII characters."
        raise HyzmatError(0, "invalid_argument", text)
    return own


class _Resource:
    def __init__(self, core: AsyncCore) -> None:
        self._core = core

    async def _write(
        self, method: str, path: str, key: str | None, body: Mapping[str, Any] | None = None
    ) -> Command:
        """A change that a till carries out. Its key makes it safe to send again."""
        headers = {"Idempotency-Key": _key(key)}
        return await self._core.call(method, path, body=body, headers=headers)

    async def _pages(self, path: str, params: Mapping[str, Any]) -> AsyncIterator[Any]:
        query = _query(params)
        while True:
            page = await self._core.call("GET", path, query=query)
            for item in page["data"]:
                yield item
            if not page["next_cursor"]:
                return
            query["cursor"] = page["next_cursor"]


class AsyncShops(_Resource):
    """The shops of the company."""

    async def list(self) -> builtins.list[Shop]:
        """The shops this key sees."""
        return (await self._core.call("GET", "/shops"))["data"]

    async def get(self, id: str) -> Shop:
        """One shop."""
        return await self._core.call("GET", f"/shops/{seg(id)}")

    async def update(self, id: str, **changes: Unpack[ShopUpdate]) -> Shop:
        """Sets how much of each product is never offered online."""
        return await self._core.call("PATCH", f"/shops/{seg(id)}", body=changes)


class AsyncProducts(_Resource):
    """The products of the shops."""

    async def list(self, **params: Unpack[ListProducts]) -> ProductPage:
        """One page."""
        return await self._core.call("GET", "/products", query=_query(params))

    def iterate(self, **params: Unpack[ListProducts]) -> AsyncIterator[Product]:
        """Everything of `list`, page by page. `limit` is the page size."""
        return self._pages("/products", params)

    async def get(self, id: str) -> Product:
        """One product."""
        return await self._core.call("GET", f"/products/{seg(id)}")

    async def create(
        self, *, idempotency_key: str | None = None, **product: Unpack[ProductCreate]
    ) -> Command:
        """Asks the till to make a new product.

        `target` of the answer holds its id, known at once.
        """
        return await self._write("POST", "/products", idempotency_key, compact(product))

    async def update(
        self, id: str, *, idempotency_key: str | None = None, **changes: Unpack[ProductUpdate]
    ) -> Command:
        """Asks the till to change the given fields. `None` takes a value away.

        `expected` holds the values you saw: the till refuses the change when one is different by
        now.
        """
        return await self._write("PATCH", f"/products/{seg(id)}", idempotency_key, changes)

    async def delete(self, id: str, *, idempotency_key: str | None = None) -> Command:
        """Asks the till to delete a product."""
        return await self._write("DELETE", f"/products/{seg(id)}", idempotency_key)

    async def photo(self, id: str) -> bytes:
        """The picture. `photo_sha256` of the product says when it is another one."""
        return await self._core.call(
            "GET", f"/products/{seg(id)}/photo", headers={"accept": "*/*"}, read="bytes"
        )

    async def set_photo(
        self,
        id: str,
        photo: bytes,
        *,
        content_type: Literal["image/jpeg", "image/png"],
        idempotency_key: str | None = None,
    ) -> Command:
        """Gives the product a picture of up to 2 MB."""
        headers = {
            "Content-Type": content_type,
            "Idempotency-Key": _key(idempotency_key),
        }
        return await self._core.call(
            "PUT", f"/products/{seg(id)}/photo", content=photo, headers=headers
        )


class AsyncProductGroups(_Resource):
    """Models in several sizes, colours or packs. Their variants are products."""

    async def list(self, **params: Unpack[ListProductGroups]) -> ProductGroupPage:
        """One page."""
        return await self._core.call("GET", "/product-groups", query=_query(params))

    def iterate(self, **params: Unpack[ListProductGroups]) -> AsyncIterator[ProductGroup]:
        """Everything of `list`, page by page. `limit` is the page size."""
        return self._pages("/product-groups", params)

    async def get(self, id: str) -> ProductGroup:
        """One product group."""
        return await self._core.call("GET", f"/product-groups/{seg(id)}")

    async def create(
        self, *, idempotency_key: str | None = None, **group: Unpack[ProductGroupCreate]
    ) -> Command:
        """Asks the till to make a new product group.

        `target` of the answer holds its id, known at once.
        """
        return await self._write("POST", "/product-groups", idempotency_key, compact(group))

    async def update(
        self, id: str, *, idempotency_key: str | None = None, **changes: Unpack[ProductGroupUpdate]
    ) -> Command:
        """Asks the till to change the given fields. `None` takes a value away.

        `expected` holds the values you saw: the till refuses the change when one is different by
        now.
        """
        return await self._write("PATCH", f"/product-groups/{seg(id)}", idempotency_key, changes)

    async def delete(self, id: str, *, idempotency_key: str | None = None) -> Command:
        """Asks the till to delete a product group."""
        return await self._write("DELETE", f"/product-groups/{seg(id)}", idempotency_key)

    async def photo(self, id: str) -> bytes:
        """The picture of the group."""
        return await self._core.call(
            "GET", f"/product-groups/{seg(id)}/photo", headers={"accept": "*/*"}, read="bytes"
        )

    async def add_variants(
        self, id: str, *, idempotency_key: str | None = None, **body: Unpack[VariantsAdd]
    ) -> Command:
        """Asks the till for more sizes, colours or packs of the group."""
        path = f"/product-groups/{seg(id)}/variants"
        return await self._write("POST", path, idempotency_key, body)


class AsyncCategories(_Resource):
    """The categories of the products."""

    async def list(self, **params: Unpack[ListCategories]) -> CategoryPage:
        """One page."""
        return await self._core.call("GET", "/categories", query=_query(params))

    def iterate(self, **params: Unpack[ListCategories]) -> AsyncIterator[Category]:
        """Everything of `list`, page by page. `limit` is the page size."""
        return self._pages("/categories", params)

    async def get(self, id: str) -> Category:
        """One category."""
        return await self._core.call("GET", f"/categories/{seg(id)}")

    async def create(
        self, *, idempotency_key: str | None = None, **category: Unpack[CategoryCreate]
    ) -> Command:
        """Asks the till to make a new category.

        `target` of the answer holds its id, known at once.
        """
        return await self._write("POST", "/categories", idempotency_key, compact(category))

    async def update(
        self, id: str, *, idempotency_key: str | None = None, **changes: Unpack[CategoryUpdate]
    ) -> Command:
        """Asks the till to change the given fields. `None` takes a value away.

        `expected` holds the values you saw: the till refuses the change when one is different by
        now.
        """
        return await self._write("PATCH", f"/categories/{seg(id)}", idempotency_key, changes)

    async def delete(self, id: str, *, idempotency_key: str | None = None) -> Command:
        """Asks the till to delete a category."""
        return await self._write("DELETE", f"/categories/{seg(id)}", idempotency_key)


class AsyncCustomers(_Resource):
    """The customers of the shops."""

    async def list(self, **params: Unpack[ListCustomers]) -> CustomerPage:
        """One page."""
        return await self._core.call("GET", "/customers", query=_query(params))

    def iterate(self, **params: Unpack[ListCustomers]) -> AsyncIterator[Customer]:
        """Everything of `list`, page by page. `limit` is the page size."""
        return self._pages("/customers", params)

    async def get(self, id: str) -> Customer:
        """One customer."""
        return await self._core.call("GET", f"/customers/{seg(id)}")

    async def create(
        self, *, idempotency_key: str | None = None, **customer: Unpack[CustomerCreate]
    ) -> Command:
        """Asks the till to make a new customer.

        `target` of the answer holds its id, known at once.
        """
        return await self._write("POST", "/customers", idempotency_key, compact(customer))

    async def update(
        self, id: str, *, idempotency_key: str | None = None, **changes: Unpack[CustomerUpdate]
    ) -> Command:
        """Asks the till to change the given fields. `None` takes a value away.

        `expected` holds the values you saw: the till refuses the change when one is different by
        now.
        """
        return await self._write("PATCH", f"/customers/{seg(id)}", idempotency_key, changes)

    async def delete(self, id: str, *, idempotency_key: str | None = None) -> Command:
        """Asks the till to delete a customer."""
        return await self._write("DELETE", f"/customers/{seg(id)}", idempotency_key)


class AsyncStock(_Resource):
    """How much the shops have."""

    async def list(self, **params: Unpack[ListStock]) -> StockLevelPage:
        """One page."""
        return await self._core.call("GET", "/stock", query=_query(params))

    def iterate(self, **params: Unpack[ListStock]) -> AsyncIterator[StockLevel]:
        """Everything of `list`, page by page. `limit` is the page size."""
        return self._pages("/stock", params)

    async def get(self, product_id: str) -> StockLevel:
        """The stock of one product."""
        return await self._core.call("GET", f"/stock/{seg(product_id)}")

    async def move(
        self, *, idempotency_key: str | None = None, **goods: Unpack[StockMoveCreate]
    ) -> Command:
        """Goods that came in or went out beside a sale: an amount, not a new level."""
        return await self._write("POST", "/stock-moves", idempotency_key, compact(goods))


class AsyncSales(_Resource):
    """What was sold."""

    async def list(self, **params: Unpack[ListSales]) -> SalePage:
        """One page."""
        return await self._core.call("GET", "/sales", query=_query(params))

    def iterate(self, **params: Unpack[ListSales]) -> AsyncIterator[Sale]:
        """Everything of `list`, page by page. `limit` is the page size."""
        return self._pages("/sales", params)

    async def get(self, id: str) -> Sale:
        """One sale."""
        return await self._core.call("GET", f"/sales/{seg(id)}")


class AsyncRefunds(_Resource):
    """What was given back."""

    async def list(self, **params: Unpack[ListRefunds]) -> RefundPage:
        """One page."""
        return await self._core.call("GET", "/refunds", query=_query(params))

    def iterate(self, **params: Unpack[ListRefunds]) -> AsyncIterator[Refund]:
        """Everything of `list`, page by page. `limit` is the page size."""
        return self._pages("/refunds", params)

    async def get(self, id: str) -> Refund:
        """One refund."""
        return await self._core.call("GET", f"/refunds/{seg(id)}")


class AsyncOrders(_Resource):
    """Goods somebody asked for, online or at the till."""

    async def list(self, **params: Unpack[ListOrders]) -> OrderPage:
        """One page."""
        return await self._core.call("GET", "/orders", query=_query(params))

    def iterate(self, **params: Unpack[ListOrders]) -> AsyncIterator[Order]:
        """Everything of `list`, page by page. `limit` is the page size."""
        return self._pages("/orders", params)

    async def get(self, id: str) -> Order:
        """One order."""
        return await self._core.call("GET", f"/orders/{seg(id)}")

    async def create(
        self, *, idempotency_key: str | None = None, **order: Unpack[OrderCreate]
    ) -> Command:
        """Places an order. The goods are kept at once; the shop accepts or refuses.

        When too little is left the error has the code `out_of_stock`, and `error.body["items"]`
        says how much is free.
        """
        return await self._write("POST", "/orders", idempotency_key, compact(order))

    async def cancel(
        self, id: str, *, idempotency_key: str | None = None, **body: Unpack[OrderCancel]
    ) -> Command:
        """Asks the till to cancel an order."""
        return await self._write("POST", f"/orders/{seg(id)}/cancel", idempotency_key, body)


class AsyncChanges(_Resource):
    """What changed in the shops."""

    async def list(self, **params: Unpack[ListChanges]) -> ChangePage:
        """What changed since the cursor, oldest first.

        Without a cursor the answer is empty and `next_cursor` is now. Keep `next_cursor` after you
        worked off a page and ask with it next time; with `has_more` ask at once. With `resync` some
        changes are missing: read the lists again, then go on.
        """
        return await self._core.call("GET", "/changes", query=_query(params))


class AsyncCommands(_Resource):
    """Changes on their way to the tills."""

    async def list(self, **params: Unpack[ListCommands]) -> CommandPage:
        """One page."""
        return await self._core.call("GET", "/commands", query=_query(params))

    def iterate(self, **params: Unpack[ListCommands]) -> AsyncIterator[Command]:
        """Everything of `list`, page by page. `limit` is the page size."""
        return self._pages("/commands", params)

    async def get(self, id: str, *, wait: int = 0) -> Command:
        """How far a command is. `wait`: seconds (up to 20) to wait for the till."""
        # The question stays open for a while, so it needs more time than other requests.
        return await self._core.call(
            "GET",
            f"/commands/{seg(id)}",
            query={"wait": wait} if wait else None,
            timeout=wait + self._core.settings.timeout if wait else None,
        )

    async def wait_for(self, command: Command | str, *, timeout: float = 60.0) -> Command:
        """Waits until the till has answered and gives the command back.

        It is then `done`, `rejected` (see `problem`) or `expired`. When the time (in seconds) is
        over it is still `waiting`: the till is off or has no internet, and does it later. When
        Hyzmat itself does not answer, the usual retries come on top of the time.
        """
        id = command if isinstance(command, str) else command["id"]
        end = monotonic() + timeout
        while True:
            asked = monotonic()
            wait = ceil(min(LONGEST_WAIT, max(0.0, end - asked)))
            now = await self.get(id, wait=wait)
            left = end - monotonic()
            if now["status"] != "waiting" or left <= 0:
                return now
            await sleep(max(0.0, min(left, asked + 1 - monotonic())))


class AsyncLinks(_Resource):
    """Your ids for the things of the shops."""

    async def list(self, **params: Unpack[ListLinks]) -> LinkPage:
        """One page."""
        return await self._core.call("GET", "/links", query=_query(params))

    def iterate(self, **params: Unpack[ListLinks]) -> AsyncIterator[Link]:
        """Everything of `list`, page by page. `limit` is the page size."""
        return self._pages("/links", params)

    async def put(self, **link: Unpack[LinkPut]) -> Link:
        """Ties your id to a thing of a shop. The same link again changes nothing."""
        return await self._core.call("PUT", "/links", body=link)

    async def delete(self, resource: LinkResource, external_id: str, *, shop_id: str) -> None:
        """Takes a link away. The thing itself stays."""
        path = f"/links/{seg(resource)}/{seg(external_id)}"
        await self._core.call("DELETE", path, query={"shop_id": shop_id})


class AsyncWebhooks(_Resource):
    """Where Hyzmat tells your server what happened."""

    async def list(self) -> builtins.list[Webhook]:
        """The webhooks of this key."""
        return await self._core.call("GET", "/webhooks")

    async def get(self, id: str) -> Webhook:
        """One webhook."""
        return await self._core.call("GET", f"/webhooks/{seg(id)}")

    async def create(self, **webhook: Unpack[WebhookCreate]) -> Webhook:
        """Adds a webhook. Only this answer holds the signing `secret`: store it."""
        return await self._core.call("POST", "/webhooks", body=compact(webhook))

    async def update(self, id: str, **changes: Unpack[WebhookUpdate]) -> Webhook:
        """Changes a webhook. `active=False` pauses it."""
        return await self._core.call("PATCH", f"/webhooks/{seg(id)}", body=changes)

    async def delete(self, id: str) -> None:
        """Deletes a webhook."""
        await self._core.call("DELETE", f"/webhooks/{seg(id)}")

    async def test(self, id: str) -> None:
        """Sends a `webhook.test` event to the address."""
        await self._core.call("POST", f"/webhooks/{seg(id)}/test")

    async def deliveries(self, id: str, *, limit: int | None = None) -> builtins.list[Delivery]:
        """What was sent in the last 30 days, newest first: up to 200, or 50 without a limit."""
        return await self._core.call(
            "GET", f"/webhooks/{seg(id)}/deliveries", query={"limit": limit}
        )


class AsyncSandbox(_Resource):
    """A simulated till to try things with. Only for keys that start with `hzp_test_`."""

    async def till(self) -> SandboxTill:
        """How the till behaves."""
        return await self._core.call("GET", "/sandbox/till")

    async def set_till(self, **till: Unpack[SandboxTill]) -> SandboxTill:
        """Turns the till off and on, and says what it does with new orders."""
        return await self._core.call("PUT", "/sandbox/till", body=till)

    async def sale(self, **sale: Unpack[SandboxSaleCreate]) -> Sale:
        """Sells something at the till, as a cashier would."""
        return await self._core.call("POST", "/sandbox/sales", body=sale)

    async def reset(self) -> None:
        """Puts the sandbox back to how it began."""
        await self._core.call("POST", "/sandbox/reset")


class AsyncHyzmatPos:
    """The Hyzmat POS client.

    `key` is your API key; without it `HYZMAT_POS_KEY` is read. `timeout` is in seconds,
    `max_retries` is how often a safe request is tried again. Pass `http_client` to set proxies
    or transports; you then close it yourself.
    """

    def __init__(
        self,
        key: str | None = None,
        *,
        base_url: str = BASE_URL,
        timeout: float = 30.0,
        max_retries: int = 2,
        http_client: httpx.AsyncClient | None = None,
    ) -> None:
        settings = Settings(
            service="pos",
            version=__version__,
            env="HYZMAT_POS_KEY",
            key=key,
            base_url=base_url,
            timeout=timeout,
            max_retries=max_retries,
        )
        self._core = AsyncCore(settings, http_client)
        self.shops = AsyncShops(self._core)
        self.products = AsyncProducts(self._core)
        self.product_groups = AsyncProductGroups(self._core)
        self.categories = AsyncCategories(self._core)
        self.customers = AsyncCustomers(self._core)
        self.stock = AsyncStock(self._core)
        self.sales = AsyncSales(self._core)
        self.refunds = AsyncRefunds(self._core)
        self.orders = AsyncOrders(self._core)
        self.changes = AsyncChanges(self._core)
        self.commands = AsyncCommands(self._core)
        self.links = AsyncLinks(self._core)
        self.webhooks = AsyncWebhooks(self._core)
        self.sandbox = AsyncSandbox(self._core)

    async def me(self) -> Key:
        """What this key is and may do."""
        return await self._core.call("GET", "/me")

    async def close(self) -> None:
        """Closes the connections, unless you passed your own `http_client`."""
        await self._core.close()

    async def __aenter__(self) -> AsyncHyzmatPos:
        return self

    async def __aexit__(
        self,
        exc_type: type[BaseException] | None,
        exc: BaseException | None,
        traceback: TracebackType | None,
    ) -> None:
        await self.close()

    def __repr__(self) -> str:
        return f"{type(self).__name__}(base_url={self._core.settings.base_url!r})"
