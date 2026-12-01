"""Shared pytest session fixtures for ModernFltk GUI tests."""

from __future__ import annotations

import pytest
from modernfltk import App


def pytest_collection_modifyitems(items: list[pytest.Item]) -> None:
    """Automatically tag any test requesting `gui_app` with `@pytest.mark.gui`."""
    for item in items:
        fixture_names = getattr(item, "fixturenames", ())
        if "gui_app" in fixture_names:
            item.add_marker(pytest.mark.gui)


@pytest.fixture(scope="session")
def gui_app() -> App:
    app = App(theme="zinc-dark")
    return app
