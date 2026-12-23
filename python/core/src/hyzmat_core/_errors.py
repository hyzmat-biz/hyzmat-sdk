from typing import Any


class HyzmatError(Exception):
    """Everything that can go wrong.

    `status` is the HTTP status, 0 when no answer came. `code` is stable and made for your code
    (for example `quota_exceeded`, `not_found`, `network`, `timeout`, `invalid_argument`,
    `invalid_signature`),
    `message` is for people. `body` is the whole JSON of an error answer, for fields that only some
    errors have, or `None`.
    """

    status: int
    code: str
    message: str
    body: dict[str, Any] | None

    def __init__(
        self, status: int, code: str, message: str, body: dict[str, Any] | None = None
    ) -> None:
        super().__init__(status, code, message)
        self.status = status
        self.code = code
        self.message = message
        self.body = body

    def __str__(self) -> str:
        return self.message

    def __repr__(self) -> str:
        return f"HyzmatError(status={self.status}, code={self.code!r}, message={self.message!r})"
