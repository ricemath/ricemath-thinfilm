"""Regenerate plain API compatibility observations, without changing accuracy fixtures."""

import pathlib
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[2]


def main() -> None:
    """Capture the explicitly requested Rust stdout emitter; tests never write data."""
    result = subprocess.run(
        [
            "/usr/bin/nice",
            "-n",
            "10",
            "cargo",
            "test",
            "--offline",
            "--locked",
            "-j",
            "2",
            "--test",
            "plain_api_unchanged",
            "emit_plain_api",
            "--",
            "--ignored",
            "--nocapture",
        ],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    )
    data = result.stdout.split("BEGIN PLAIN API\n", 1)[1].split("END PLAIN API\n", 1)[0]
    (ROOT / "tests/data/plain_api.txt").write_text(data, encoding="utf-8")


if __name__ == "__main__":
    main()
