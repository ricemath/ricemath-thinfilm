"""Add the overloads for uncertain numbers to python/pyrmaththinfilm/__init__.pyi.

Run: python3 -I tools/gen_uncertain_stub.py   (rewrites the stub; the plain signature stays first)
The list of functions comes from the C library: a `_propagate` export and no array input.
"""

from __future__ import annotations

import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
os.environ.setdefault(
    "RICEMATH_THINFILM_LIB", str(ROOT / "target/release/libricemath_thinfilm_capi.so")
)
sys.path.insert(0, str(ROOT / "python"))
from pyrmaththinfilm import _native  # noqa: E402

STUB = ROOT / "python/pyrmaththinfilm/__init__.pyi"
HEADER = """
class UncertainNumber(Protocol):
    # An object with the attributes `nominal` and `std_dev` and the arithmetic operators.
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...
    def __add__(self, other: object) -> object: ...
    def __radd__(self, other: object) -> object: ...
    def __sub__(self, other: object) -> object: ...
    def __mul__(self, other: object) -> object: ...
    def __rmul__(self, other: object) -> object: ...

class NearLimitWarning(UserWarning): ...

class UncertainResult:
    # Fields with an uncertain number each, or None when `unavailable` names the reason.
    unavailable: dict[str, str]
    def __getattr__(self, name: str) -> object: ...

_N: TypeAlias = float | UncertainNumber
_UZ: TypeAlias = complex | Complex | UncertainNumber
_UL: TypeAlias = Layer | tuple[_UZ, _N]
"""
PATTERN = re.compile(r"^def (\w+)\((.*?)\) -> (.*?): \.\.\.$", re.MULTILINE | re.DOTALL)


def eligible(name: str) -> bool:
    """Tell whether the function takes uncertain numbers."""
    base = name.removesuffix("_f32")
    if base not in _native.PROTOTYPES:
        return False
    kinds = set(_native.PROTOTYPES[base][0].split())
    return hasattr(_native.lib, f"rm_thinfilm_{base}_propagate") and not kinds & set("AMVNI")


def rewrite(match: re.Match[str]) -> str:
    """Return the plain signature followed by the uncertain overload."""
    name, params, ret = match.groups()
    if not eligible(name):
        return match.group(0)
    new = re.sub(r"\bfloat\b", "_N", params)
    new = re.sub(r"\b_Z\b", "_UZ", new)
    new = re.sub(r"\b_L\b", "_UL", new)
    new_ret = "UncertainNumber" if ret == "float" else "UncertainResult"
    return (
        f"@overload\ndef {name}({params}) -> {ret}: ...\n"
        f"@overload\ndef {name}({new}) -> {new_ret}: ..."
    )


def main() -> None:
    """Rewrite the stub once."""
    text = STUB.read_text()
    if "UncertainNumber" in text:
        return
    text = text.replace(
        "from typing import Final, TypeAlias, overload",
        "from typing import Final, Protocol, TypeAlias, overload",
    )
    anchor = "_L: TypeAlias = Layer | tuple[complex, float]\n"
    text = text.replace(anchor, anchor + HEADER)
    STUB.write_text(PATTERN.sub(rewrite, text))


main()
