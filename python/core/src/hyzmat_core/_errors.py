class HyzmatError(Exception):
    """Everything that can go wrong.

    `status` is the HTTP status, 0 when no answer came. `code` is stable and made for your code
    (for example `quota_exceeded`, `not_found`, `network`, `timeout`, `invalid_argument`,
    `invalid_signature`),
    `message` is for people.
    """

    status: int
    code: str
    message: str

    def __init__(self, status: int, code: str, message: str) -> None:
        super().__init__(status, code, message)
        self.status = status
        self.code = code
        self.message = message

    def __str__(self) -> str:
        return self.message

    def __repr__(self) -> str:
        return f"HyzmatError(status={self.status}, code={self.code!r}, message={self.message!r})"
