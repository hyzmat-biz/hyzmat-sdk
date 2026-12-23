from __future__ import annotations

from asyncio import sleep
from collections.abc import Mapping
from typing import Any

import httpx

from ._shared import (
    MAX_RETRY_AFTER,
    RETRY_STATUS,
    Read,
    Settings,
    read_answer,
    retry_delay,
    to_error,
    transport_error,
)


class AsyncCore:
    """Sends the requests of one client: key, timeout, retries and errors."""

    def __init__(self, settings: Settings, http_client: httpx.AsyncClient | None = None) -> None:
        self.settings = settings
        self._owned = http_client is None
        self._http = http_client if http_client is not None else httpx.AsyncClient()

    async def call(
        self,
        method: str,
        path: str,
        *,
        query: Mapping[str, Any] | None = None,
        body: Any = None,
        content: bytes | None = None,
        headers: Mapping[str, str] | None = None,
        read: Read = "json",
        timeout: float | None = None,
    ) -> Any:
        """One request. A safe one is tried again after network errors and 408, 429, 5xx.

        `timeout` is another time limit for this request, in seconds.
        """
        request = self.settings.prepare(
            method, path, query=query, body=body, content=content, headers=headers
        )
        attempt = 0
        while True:
            last = not request.safe or attempt >= self.settings.max_retries
            try:
                response = await self._http.request(
                    request.method,
                    request.url,
                    headers=request.headers,
                    content=request.content,
                    timeout=self.settings.timeout if timeout is None else timeout,
                    follow_redirects=True,
                )
            except httpx.RequestError as cause:
                if last:
                    raise transport_error(cause) from cause
                await sleep(retry_delay(attempt))
            else:
                if response.is_success:
                    return read_answer(response, read)
                wait = retry_delay(attempt, response)
                # A longer wait is a used-up quota, not a busy moment.
                if last or response.status_code not in RETRY_STATUS or wait > MAX_RETRY_AFTER:
                    raise to_error(response)
                await sleep(wait)
            attempt += 1

    async def close(self) -> None:
        """Closes the HTTP client, unless you passed your own."""
        if self._owned:
            await self._http.aclose()
