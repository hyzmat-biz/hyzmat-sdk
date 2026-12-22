from __future__ import annotations

import builtins
from collections.abc import AsyncIterator, Sequence
from types import TracebackType
from uuid import uuid4

import httpx
from hyzmat_core import AsyncCore, Settings, compact, seg

from ._version import __version__
from .types import (
    Delivery,
    Device,
    Direction,
    EventName,
    Message,
    MessagePage,
    MessageStatus,
    Queue,
    SendRoute,
    Stats,
    Webhook,
)

BASE_URL = "https://sms.hyzmat.biz/api/v1"


class AsyncMessages:
    """Send and read SMS."""

    def __init__(self, core: AsyncCore) -> None:
        self._core = core

    async def send(
        self,
        *,
        to: str,
        body: str,
        route: SendRoute | None = None,
        ttl_seconds: int | None = None,
        idempotency_key: str | None = None,
    ) -> Message:
        """Queue an SMS. It returns at once; a phone sends it.

        `to` is the international number with `+`. `route` `auto` uses the project's own phones
        when it has any, else the pool. `ttl_seconds` is when to give up.

        An `Idempotency-Key` is created for you, so a retry never sends twice. Pass your own
        `idempotency_key` to stay safe across restarts of your program.
        """
        return await self._core.call(
            "POST",
            "/messages",
            body=compact({"to": to, "body": body, "route": route, "ttl_seconds": ttl_seconds}),
            headers={"Idempotency-Key": idempotency_key or str(uuid4())},
        )

    async def list(
        self,
        *,
        limit: int | None = None,
        before: str | None = None,
        after: str | None = None,
        status: MessageStatus | None = None,
        direction: Direction | None = None,
        from_: str | None = None,
        q: str | None = None,
    ) -> MessagePage:
        """List sent and received messages, one page.

        Newest first, paged with `before`. To read new messages as they arrive, send `after`
        (empty, then the returned `next_after`): the list is then oldest first. `before` and
        `after` cannot be used together. `from_` is the sender, `q` a part of the number or text.
        """
        return await self._core.call(
            "GET",
            "/messages",
            query={
                "limit": limit,
                "before": before,
                "after": after,
                "status": status,
                "direction": direction,
                "from": from_,
                "q": q,
            },
        )

    async def iterate(
        self,
        *,
        limit: int | None = None,
        before: str | None = None,
        after: str | None = None,
        status: MessageStatus | None = None,
        direction: Direction | None = None,
        from_: str | None = None,
        q: str | None = None,
    ) -> AsyncIterator[Message]:
        """Every message of all pages. `limit` is the page size.

        Newest first; with `after`, oldest first until there is nothing new.
        """
        while True:
            page = await self.list(
                limit=limit,
                before=before,
                after=after,
                status=status,
                direction=direction,
                from_=from_,
                q=q,
            )
            for message in page["messages"]:
                yield message
            if after is None:
                before = page.get("next_before")
                if not before:
                    return
            else:
                following = page.get("next_after")
                if not page["messages"] or not following or following == after:
                    return
                after = following

    async def get(self, id: str) -> Message:
        """Get one message with its current status."""
        return await self._core.call("GET", f"/messages/{seg(id)}")

    async def cancel(self, id: str) -> Message:
        """Cancel a message that is still waiting in the queue."""
        return await self._core.call("POST", f"/messages/{seg(id)}/cancel")

    async def retry(self, id: str) -> Message:
        """Queue a failed or expired message again."""
        return await self._core.call("POST", f"/messages/{seg(id)}/retry")


class AsyncDevices:
    """The phones linked to the project."""

    def __init__(self, core: AsyncCore) -> None:
        self._core = core

    async def list(self, *, limit: int | None = None) -> builtins.list[Device]:
        """Phones linked to this project, highest priority first."""
        return await self._core.call("GET", "/devices", query={"limit": limit})

    async def get(self, id: int) -> Device:
        """One phone linked to this project."""
        return await self._core.call("GET", f"/devices/{seg(id)}")


class AsyncWebhooks:
    """Where Hyzmat tells your server what happened."""

    def __init__(self, core: AsyncCore) -> None:
        self._core = core

    async def list(self, *, limit: int | None = None) -> builtins.list[Webhook]:
        """The project's webhooks, oldest first, without their secrets."""
        return await self._core.call("GET", "/webhooks", query={"limit": limit})

    async def create(self, *, url: str, events: Sequence[EventName] | None = None) -> Webhook:
        """Add a webhook. The answer is the only place its signing `secret` appears: store it.

        Without `events` (or with an empty list) it gets every message event. A project can have
        up to 5 webhooks.
        """
        return await self._core.call(
            "POST", "/webhooks", body=compact({"url": url, "events": events})
        )

    async def update(
        self,
        id: int,
        *,
        url: str | None = None,
        events: Sequence[EventName] | None = None,
        active: bool | None = None,
    ) -> Webhook:
        """Change a webhook: send only what changes. `active=False` pauses deliveries."""
        return await self._core.call(
            "PATCH",
            f"/webhooks/{seg(id)}",
            body=compact({"url": url, "events": events, "active": active}),
        )

    async def delete(self, id: int) -> None:
        """Delete a webhook and its delivery history."""
        await self._core.call("DELETE", f"/webhooks/{seg(id)}")

    async def test(self, id: int) -> None:
        """Send a test event, to check your address and signature code."""
        await self._core.call("POST", f"/webhooks/{seg(id)}/test")

    async def deliveries(self, id: int, *, limit: int | None = None) -> builtins.list[Delivery]:
        """What was sent to a webhook, newest first."""
        return await self._core.call(
            "GET", f"/webhooks/{seg(id)}/deliveries", query={"limit": limit}
        )


class AsyncHyzmatSms:
    """The Hyzmat SMS client.

    `key` is your API key; without it `HYZMAT_SMS_KEY` is read. `timeout` is in seconds,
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
            service="sms",
            version=__version__,
            env="HYZMAT_SMS_KEY",
            key=key,
            base_url=base_url,
            timeout=timeout,
            max_retries=max_retries,
        )
        self._core = AsyncCore(settings, http_client)
        self.messages = AsyncMessages(self._core)
        self.devices = AsyncDevices(self._core)
        self.webhooks = AsyncWebhooks(self._core)

    async def queue(self) -> Queue:
        """How many messages are waiting, and how fast the phones can clear them."""
        return await self._core.call("GET", "/queue")

    async def stats(self, *, days: int | None = None) -> Stats:
        """Sent, failed and received messages per UTC day. `days` includes today."""
        return await self._core.call("GET", "/stats", query={"days": days})

    async def close(self) -> None:
        """Closes the connections, unless you passed your own `http_client`."""
        await self._core.close()

    async def __aenter__(self) -> AsyncHyzmatSms:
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
