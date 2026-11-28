"""Shared pytest session fixtures for ModernFltk GUI tests."""

from __future__ import annotations

import pytest
from modernfltk import App


@pytest.fixture(scope="session")
def gui_app() -> App:
    app = App(theme="zinc-dark")
    return app
