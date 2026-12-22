import hyzmat_core._async_core
import hyzmat_core._sync_core
import pytest
from support import MODES


@pytest.fixture
def anyio_backend() -> str:
    return "asyncio"


@pytest.fixture(params=MODES)
def mode(request: pytest.FixtureRequest) -> str:
    return request.param


@pytest.fixture(autouse=True)
def waits(monkeypatch: pytest.MonkeyPatch) -> list[float]:
    """Nothing really sleeps; the pauses are recorded."""
    seen: list[float] = []

    async def pause(seconds: float) -> None:
        seen.append(seconds)

    monkeypatch.setattr(hyzmat_core._sync_core, "sleep", seen.append)
    monkeypatch.setattr(hyzmat_core._async_core, "sleep", pause)
    return seen


@pytest.fixture(autouse=True)
def clean_environment(monkeypatch: pytest.MonkeyPatch) -> None:
    for name in (
        "HYZMAT_SMS_KEY",
        "HYZMAT_MAP_KEY",
        "HYZMAT_MAP_PROJECT",
        "HYZMAT_OTA_TOKEN",
        "HYZMAT_OTA_APP",
        "HYZMAT_TRACK_KEY",
    ):
        monkeypatch.delenv(name, raising=False)
