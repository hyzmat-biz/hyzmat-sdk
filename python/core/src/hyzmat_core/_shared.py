"""The parts of the core that do no input or output, used by the sync and the async client."""

import enum
import json
import math
import os
import random
from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any, Final, Literal
from urllib.parse import quote, urlencode

import httpx

from ._errors import HyzmatError

RETRY_STATUS: Final = frozenset({408, 429, 500, 502, 503, 504})
MAX_RETRY_AFTER: Final = 60.0

Read = Literal["json", "text", "bytes"]


class Unset(enum.Enum):
    """The type of `UNSET`."""

    UNSET = "UNSET"

    def __repr__(self) -> str:
        return "UNSET"


UNSET: Final = Unset.UNSET
"""Leave a field as it is. Used where `None` means "clear the value"."""


def compact(values: Mapping[str, Any]) -> dict[str, Any]:
    """The values without the ones the caller did not give."""
    return {
        name: value for name, value in values.items() if value is not None and value is not UNSET
    }


def seg(value: str | int) -> str:
    """A part of a path, safely encoded."""
    return quote(str(value), safe="")


def _query_value(value: Any) -> str:
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (list, tuple)):
        return ",".join(str(item) for item in value)
    return str(value)


@dataclass(frozen=True)
class Prepared:
    """One request, ready to be sent."""

    method: str
    url: str
    headers: dict[str, str]
    content: bytes | None
    safe: bool
    """True when it may be sent again."""


class Settings:
    """The options of a client. Its `repr` never shows the key."""

    def __init__(
        self,
        *,
        service: str,
        version: str,
        env: str,
        key: str | None,
        base_url: str,
        timeout: float,
        max_retries: int,
    ) -> None:
        key = (key or os.environ.get(env) or "").strip()
        if not key:
            raise HyzmatError(0, "missing_key", f"No API key: pass key=... or set {env}.")
        if not (key.isascii() and key.isprintable()):
            raise HyzmatError(0, "invalid_key", "The API key has characters that cannot be sent.")
        self._key = key
        self.base_url = base_url.rstrip("/")
        self.agent = f"hyzmat-{service}-python/{version}"
        self.timeout = timeout
        self.max_retries = max(0, max_retries)

    def __repr__(self) -> str:
        return f"Settings(base_url={self.base_url!r})"

    def prepare(
        self,
        method: str,
        path: str,
        *,
        query: Mapping[str, Any] | None = None,
        body: Any = None,
        content: bytes | None = None,
        headers: Mapping[str, str] | None = None,
    ) -> Prepared:
        """`body` is sent as JSON, `content` as it is."""
        # An empty id or `..` would end up at another address.
        if any(part in {"", ".", ".."} for part in path.split("/")[1:]):
            raise HyzmatError(0, "invalid_argument", "An id is empty or is not a valid id.")
        url = self.base_url + path
        pairs = [(name, _query_value(value)) for name, value in compact(query or {}).items()]
        if pairs:
            url += "?" + urlencode(pairs)
        sent = {
            "accept": "application/json",
            "user-agent": self.agent,
            "authorization": f"Bearer {self._key}",
        }
        if body is not None:
            content = json.dumps(body, ensure_ascii=False, separators=(",", ":")).encode()
            sent["content-type"] = "application/json"
        for name, value in (headers or {}).items():
            sent[name.lower()] = value
        safe = method not in ("POST", "PATCH") or "idempotency-key" in sent
        return Prepared(method, url, sent, content, safe)


def retry_delay(attempt: int, response: httpx.Response | None = None) -> float:
    """Seconds to wait before the next attempt: `Retry-After`, or a growing pause with jitter."""
    if response is not None:
        try:
            seconds = float(response.headers.get("retry-after", ""))
        except ValueError:
            seconds = -1.0
        if math.isfinite(seconds) and seconds >= 0:
            return seconds
    return 0.5 * float(2**attempt) * (0.75 + random.random() * 0.5)


def read_answer(response: httpx.Response, read: Read) -> Any:
    if read == "text":
        return response.text
    if read == "bytes":
        return response.content
    if not response.content:
        return None
    try:
        return response.json()
    except ValueError as cause:
        raise HyzmatError(
            response.status_code, "invalid_response", "The server sent an answer that is not JSON."
        ) from cause


def to_error(response: httpx.Response) -> HyzmatError:
    try:
        body = response.json()
    except ValueError:
        body = None  # Not JSON: a proxy or an old server answered.
    if not isinstance(body, dict):
        body = None
    fields = body or {}
    # Track puts its text in `message` and repeats the code in `error`.
    message, code = fields.get("message", fields.get("error")), fields.get("code")
    return HyzmatError(
        response.status_code,
        code if isinstance(code, str) else f"http_{response.status_code}",
        message if isinstance(message, str) else f"The server answered {response.status_code}.",
        body,
    )


def transport_error(cause: httpx.RequestError) -> HyzmatError:
    if isinstance(cause, httpx.TimeoutException):
        return HyzmatError(0, "timeout", "The server did not answer in time.")
    return HyzmatError(0, "network", "The server could not be reached.")
