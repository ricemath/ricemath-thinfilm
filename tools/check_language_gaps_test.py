"""Test the gap files of tools/check_language_functions.py in a temporary tree."""

import importlib.util
import os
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
    """Write the gap file of a language."""
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{language}.txt").write_text(HEAD + "".join(n + "\n" for n in names))


def git(repo: Path, *args: str) -> None:
    """Run git in repo with a fixed identity."""
    env = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_COMMITTER_NAME": "t"}
    env |= {"GIT_AUTHOR_EMAIL": "t@example.com", "GIT_COMMITTER_EMAIL": "t@example.com"}
    env["GAP_TEST_GIT_ARGS"] = " ".join(args)
    subprocess.run(
        ["/usr/bin/env", "bash", "-c", "git $GAP_TEST_GIT_ARGS"],
        cwd=repo,
        env=env,
        capture_output=True,
        check=True,
    )


def merge_test(root: Path) -> None:
    """Two branches that take the same function out of different languages merge cleanly."""
    if shutil.which("git") is None:
        print("git absent: merge test skipped")
        return
    repo = root / "repo"
    repo.mkdir()
    git(repo, "init", "-q", "-b", "base")
    put(repo / "gaps", "go", ["alpha", "beta"])
    put(repo / "gaps", "java", ["alpha", "beta"])
    git(repo, "add", "-A")
    git(repo, "commit", "-q", "-m", "base")
    for branch, language in (("one", "go"), ("two", "java")):
        git(repo, "checkout", "-q", "-b", branch, "base")
        put(repo / "gaps", language, ["beta"])
        git(repo, "commit", "-q", "-am", branch)
    git(repo, "checkout", "-q", "one")
    git(repo, "merge", "-q", "-m", "m", "two")
    assert cl.read_gaps(repo / "gaps") == {("go", "beta"), ("java", "beta")}


def main() -> None:
    """Run all gap tests."""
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
        assert errors, errors
        assert "--write" in errors[0], errors
        (folder / "klingon.txt").unlink()
        (root / "tools" / "language_gaps.txt").write_text("x: go\n")
        errors = cl.gaps_of(folder)[1]
        assert errors, errors
        assert "language_gaps.txt" in errors[0], errors
        assert "git rm" in errors[0], errors
        (root / "tools" / "language_gaps.txt").unlink()
        merge_test(root)
    print("language gap tests: good")


if __name__ == "__main__":
    main()
