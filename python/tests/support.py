"""One set of tests runs against both clients: these helpers hide the difference."""

import inspect
import json
from pathlib import Path
from typing import Any

import httpx

SPEC = Path(__file__).resolve().parents[2] / "spec"

MODES = ("sync", "async")


def load_spec(name: str) -> dict[str, Any]:
    return json.loads((SPEC / f"{name}.json").read_text("utf-8"))


class Server:
    """A fake server: gives the answers in order (the last one repeats) and remembers requests."""

    def __init__(self, *answers: Any) -> None:
        self.answers = answers or (reply(200, {}),)
        self.requests: list[httpx.Request] = []

    def __call__(self, request: httpx.Request) -> httpx.Response:
        self.requests.append(request)
        answer = self.answers[min(len(self.requests), len(self.answers)) - 1]
        return answer(request)

    def sent(self, index: int = -1) -> Any:
        """The JSON body of a request."""
        return json.loads(self.requests[index].content)


def reply(status: int = 200, body: Any = None, **kwargs: Any) -> Any:
    def answer(request: httpx.Request) -> httpx.Response:
        if body is None:
            return httpx.Response(status, **kwargs)
        return httpx.Response(status, json=body, **kwargs)

    return answer


def fail(error: type[httpx.RequestError]) -> Any:
    def answer(request: httpx.Request) -> httpx.Response:
        raise error("broken", request=request)

    return answer


def http_client(mode: str, server: Server) -> Any:
    transport = httpx.MockTransport(server)
    if mode == "sync":
        return httpx.Client(transport=transport)
    return httpx.AsyncClient(transport=transport)


def make(mode: str, classes: tuple[type, type], server: Server, **options: Any) -> Any:
    """`classes` are the sync and the async client of one service."""
    cls = classes[0] if mode == "sync" else classes[1]
    options.setdefault("key", "secret-key")
    return cls(http_client=http_client(mode, server), **options)


async def result(value: Any) -> Any:
    """The answer of a call, of either client."""
    return await value if inspect.isawaitable(value) else value


async def collect(items: Any) -> list[Any]:
    """Every item of an `iterate`, of either client."""
    if hasattr(items, "__aiter__"):
        return [item async for item in items]
    return list(items)
