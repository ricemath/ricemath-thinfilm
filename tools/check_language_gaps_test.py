"""Test the gap files of tools/check_language_functions.py in a temporary tree."""

import importlib.util
import shutil
import subprocess
import tempfile
from pathlib import Path

spec = importlib.util.spec_from_file_location(
    "cl", Path(__file__).resolve().parent / "check_language_functions.py"
)
assert spec is not None
assert spec.loader is not None
cl = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cl)
HEAD = cl.HEAD


def put(folder: Path, language: str, names: list[str]) -> None:
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{language}.txt").write_text(HEAD + "".join(n + "\n" for n in names))


def main() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        folder = root / "tools" / "language_gaps"
        put(folder, "go", ["alpha", "beta"])
        put(folder, "java", ["alpha"])
        assert cl.read_gaps(folder) == {("go", "alpha"), ("go", "beta"), ("java", "alpha")}
        assert len(list(folder.glob("*.txt"))) == 2
        # a function that is there now is taken out of its own file only
        before_java = (folder / "java.txt").read_bytes()
        lost = {("go", "beta"), ("java", "alpha")}  # go has alpha now
        cl.write_gaps(folder, lost, [])
        assert cl.read_gaps(folder) == {("go", "beta"), ("java", "alpha")}
        assert (folder / "java.txt").read_bytes() == before_java
        assert "alpha" not in (folder / "go.txt").read_text()
        # --write adds no line
        cl.write_gaps(folder, lost | {("go", "gamma")}, [])
        assert ("go", "gamma") not in cl.read_gaps(folder)
        # an empty list removes the file
        cl.write_gaps(folder, set(), [])
        assert not list(folder.glob("*.txt"))
        # the folder is made when missing
        cl.write_gaps(root / "new" / "gaps", set(), [])
        assert (root / "new" / "gaps").is_dir()
        # a wrong file name and the old file are errors
        put(folder, "klingon", ["x"])
        errors = cl.gaps_of(folder)[1]
        assert errors and "--write" in errors[0], errors
        (folder / "klingon.txt").unlink()
        (root / "tools" / "language_gaps.txt").write_text("x: go\n")
        errors = cl.gaps_of(folder)[1]
        assert errors and "language_gaps.txt" in errors[0] and "git rm" in errors[0], errors
        (root / "tools" / "language_gaps.txt").unlink()
        # two branches that take the same function out of different languages merge cleanly
        if subprocess.run(["git", "--version"], capture_output=True, check=False).returncode != 0:
            print("git absent: merge test skipped")
            return
        repo = root / "repo"
        g = ["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "-C", str(repo)]
        repo.mkdir()
        subprocess.run([*g, "init", "-q", "-b", "base"], check=True)
        put(repo / "gaps", "go", ["alpha", "beta"])
        put(repo / "gaps", "java", ["alpha", "beta"])
        subprocess.run([*g, "add", "-A"], check=True)
        subprocess.run([*g, "commit", "-q", "-m", "base"], check=True)
        for branch, language in (("one", "go"), ("two", "java")):
            subprocess.run([*g, "checkout", "-q", "-b", branch, "base"], check=True)
            put(repo / "gaps", language, ["beta"])
            subprocess.run([*g, "commit", "-q", "-am", branch], check=True)
        subprocess.run([*g, "checkout", "-q", "one"], check=True)
        done = subprocess.run([*g, "merge", "-q", "-m", "m", "two"], capture_output=True, check=False)
        assert done.returncode == 0, done.stdout + done.stderr
        assert cl.read_gaps(repo / "gaps") == {("go", "beta"), ("java", "beta")}
    print("language gap tests: good")


if __name__ == "__main__":
    main()
