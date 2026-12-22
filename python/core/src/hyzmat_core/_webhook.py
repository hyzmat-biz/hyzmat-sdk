import hashlib
import hmac
import json
import re
import time
from collections.abc import Iterable
from typing import Any, Protocol

from ._errors import HyzmatError


class Headers(Protocol):
    """A `dict`, or the headers object of your web framework."""

    def items(self) -> Iterable[tuple[str, Any]]: ...


def _header(headers: Headers, name: str) -> str | None:
    for key, value in headers.items():
        if key.lower() == name:
            if isinstance(value, (list, tuple)):
                value = value[0] if value else None
            return value if isinstance(value, str) else None
    return None


def _invalid(why: str) -> HyzmatError:
    return HyzmatError(0, "invalid_signature", why)


def verify_webhook(
    raw_body: bytes | str, headers: Headers, secret: str, tolerance_seconds: int = 300
) -> Any:
    """Checks that a webhook really comes from Hyzmat and returns its event.

    Pass the body exactly as it arrived (bytes or text, not parsed JSON). Raises `HyzmatError`
    with the code `invalid_signature` otherwise.
    """
    if not secret:
        # With an empty secret anybody could sign.
        raise _invalid("The webhook secret is empty.")
    timestamp = _header(headers, "x-hyzmat-timestamp")
    signature = _header(headers, "x-hyzmat-signature")
    if not timestamp or not signature:
        raise _invalid("The signature headers are missing.")
    if (
        not re.fullmatch(r"[0-9]{1,12}", timestamp)
        or abs(time.time() - int(timestamp)) > tolerance_seconds
    ):
        raise _invalid("The webhook is too old, or the clock of this server is wrong.")
    body = raw_body.encode() if isinstance(raw_body, str) else raw_body
    digest = hmac.new(secret.encode(), timestamp.encode() + b"." + body, hashlib.sha256)
    if not hmac.compare_digest(f"sha256={digest.hexdigest()}".encode(), signature.encode()):
        raise _invalid(
            "The signature does not match. Check the webhook secret and pass the raw body."
        )
    try:
        return json.loads(body)
    except ValueError as cause:
        raise HyzmatError(0, "invalid_payload", "The webhook body is not JSON.") from cause
