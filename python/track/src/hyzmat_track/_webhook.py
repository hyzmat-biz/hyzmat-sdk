from typing import cast

from hyzmat_core import Headers
from hyzmat_core import verify_webhook as _verify

from .types import WebhookEvent


def verify_webhook(
    raw_body: bytes | str, headers: Headers, secret: str, tolerance_seconds: int = 300
) -> WebhookEvent:
    """Checks that a webhook really comes from Hyzmat Track and returns its event.

    `secret` is the monitor's `alert_webhook_secret`. Pass the body exactly as it arrived (bytes
    or text, not parsed JSON) and the headers of the request. Raises `HyzmatError` with the code
    `invalid_signature` otherwise.
    """
    return cast(WebhookEvent, _verify(raw_body, headers, secret, tolerance_seconds))
