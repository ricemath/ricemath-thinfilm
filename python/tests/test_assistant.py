"""The assistant catalogue is a package resource and describes the complete plain API."""

import importlib.resources
import json
from pathlib import Path

import pyrmaththinfilm

ROOT = Path(__file__).resolve().parents[2]


def test_assistant_resource() -> None:
    """Given the package, when its resource is opened, then it equals the documentation."""
    resource = importlib.resources.files("pyrmaththinfilm").joinpath("assistant.json")
    content = resource.read_bytes()
    assert content == (ROOT / "docs/assistant/functions.json").read_bytes()
    data = json.loads(content)
    assert data["library"] == "pyrmaththinfilm"
    assert all(hasattr(pyrmaththinfilm, entry["function"]) for entry in data["functions"])
