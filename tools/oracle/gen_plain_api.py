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
    # Pack eight records per line; the separator cannot occur in normalized signatures.
    lines = data.splitlines()
    comments = [line for line in lines if line.startswith("#")]
    records = [line for line in lines if not line.startswith("#")]
    packed = ["\t|\t".join(records[i : i + 8]) for i in range(0, len(records), 8)]
    (ROOT / "tests/data/plain_api.txt").write_text(
        "\n".join(comments + packed) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    main()
