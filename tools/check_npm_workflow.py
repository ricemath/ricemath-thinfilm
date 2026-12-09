"""Check the npm publish workflow: a publish runs only on a tag, from environment npm.

Gate check, standard library only: python3 -I tools/check_npm_workflow.py FILE
and python3 -I tools/check_npm_workflow.py --self-test.

The check reads the file line by line. It fails, with the file and the line, when:
a step that runs npm publish without --dry-run can run on workflow_dispatch; the job that
publishes has no environment npm; the push tag pattern is not npm-v*; the tag/version check
(tag equals npm-v plus the wasm/js/package.json version) is missing; an action is not pinned
by a 40-character commit sha. A manual run must also contain a publish dry run.
"""

import re
import sys
from pathlib import Path

JOB_HEADER = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP_START = re.compile(r"^(\s*)-\s+(?:name|run|uses|id|if|working-directory|with|env):")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
SHA_PIN = re.compile(r"@[0-9a-f]{40}(?:\s|$)")
TAG_LINE = re.compile(r"^\s*tags:\s*\[(.*)\]\s*$")
TAG_GATE = "github.ref_type == 'tag'"
VERSION_CHECK = '"npm-v$version"'

Failure = tuple[int, str, str]


def job_bounds(lines: list[str], index: int) -> tuple[int, int]:
    """Return the header line and the end line of the job that contains line index."""
    header = 0
    for pos in range(index, -1, -1):
        if JOB_HEADER.match(lines[pos]):
            header = pos
            break
    end = len(lines)
    for pos in range(header + 1, len(lines)):
        if JOB_HEADER.match(lines[pos]):
            end = pos
            break
    return header, end


def job_value(lines: list[str], bounds: tuple[int, int], key: str) -> str:
    """Return the text of a job-level key (indent 4), or an empty string."""
    pattern = re.compile(r"^    " + key + r":\s*(.*?)\s*$")
    for pos in range(bounds[0] + 1, bounds[1]):
        match = pattern.match(lines[pos])
        if match:
            return match.group(1).strip().strip("'\"")
    return ""


def step_if(lines: list[str], index: int) -> str:
    """Return the step-level if text that governs line index, or an empty string."""
    for start in range(index, -1, -1):
        match = STEP_START.match(lines[start])
        if match:
            indent = len(match.group(1)) + 2
            key = re.compile(rf"^\s{{{indent}}}if:\s*(.*?)\s*$")
            for pos in range(start, index + 1):
                found = key.match(lines[pos])
                if found:
                    return found.group(1)
            return ""
    return ""


def tag_failures(lines: list[str]) -> list[Failure]:
    """Return the failures of the tag pattern and of the tag/version check."""
    failures: list[Failure] = []
    seen = False
    for number, line in enumerate(lines, start=1):
        tag = TAG_LINE.match(line)
        if tag:
            seen = True
            items = [item.strip().strip("'\"") for item in tag.group(1).split(",") if item.strip()]
            if items != ["npm-v*"]:
                failures.append((number, "tag pattern", "the push tag pattern must be npm-v*"))
    if not seen:
        failures.append((1, "tag pattern", "no push tag pattern npm-v* found"))
    text = "\n".join(lines)
    if VERSION_CHECK not in text or "package.json" not in text:
        failures.append((1, "tag/version check",
                         "no check that the tag is npm-v plus the wasm/js/package.json version"))
    return failures


def publish_failures(lines: list[str]) -> list[Failure]:
    """Return the failures of each real npm publish line (not a dry run)."""
    failures: list[Failure] = []
    for index, line in enumerate(lines):
        if "npm publish" not in line or "--dry-run" in line:
            continue
        bounds = job_bounds(lines, index)
        gate = step_if(lines, index) + " " + job_value(lines, bounds, "if")
        if TAG_GATE not in gate:
            failures.append((index + 1, "dispatch",
                             "npm publish without --dry-run can run on workflow_dispatch"))
        if job_value(lines, bounds, "environment") != "npm":
            failures.append((index + 1, "environment",
                             "the job that publishes must have environment: npm"))
    return failures


def pin_failures(lines: list[str]) -> list[Failure]:
    """Return the failures of each action that is not pinned by a 40-character sha."""
    failures: list[Failure] = []
    for number, line in enumerate(lines, start=1):
        uses = USES.match(line)
        if uses and not SHA_PIN.search(uses.group(1) + " "):
            failures.append((number, "action pin",
                             "action must be pinned by a 40-character commit sha"))
    return failures


def check_text(text: str) -> list[Failure]:
    """Return the failures of the workflow text, each as (line, rule, message)."""
    lines = text.split("\n")
    failures = tag_failures(lines) + publish_failures(lines) + pin_failures(lines)
    if not any("--dry-run" in line and "npm publish" in line for line in lines):
        failures.append((1, "dry run", "no npm publish --dry-run step for a manual run"))
    return failures


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag matches the package version
        if: github.ref_type == 'tag'
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$GITHUB_REF_NAME" != "npm-v$version" ]; then exit 1; fi
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag matches the package version
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$GITHUB_REF_NAME" != "npm-v$version" ]; then exit 1; fi
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""

DISPATCH_BAD = GOOD.replace(
    "        if: github.event_name == 'workflow_dispatch'\n        working-directory: wasm/js\n"
    "        run: npm publish --dry-run --access public",
    "        working-directory: wasm/js\n        run: npm publish --access public",
)

CASES: list[tuple[str, str, str]] = [
    ("publish without dry run can run on dispatch", DISPATCH_BAD, "dispatch"),
    ("publish job has no environment", GOOD.replace("    environment: npm\n", ""), "environment"),
    ("tag pattern is not npm-v*", GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
     "tag pattern"),
    ("tag/version check missing", GOOD.replace(VERSION_CHECK, '"x"'), "tag/version check"),
    ("action not pinned by sha",
     GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
                  "actions/checkout@v4"), "action pin"),
]


def self_test() -> int:
    """Run the built-in cases; return 0 when every case gives its expected result."""
    if check_text(GOOD):
        print(f"self-test FAILED: good file: {check_text(GOOD)}")
        return 1
    for title, text, expected in CASES:
        failures = check_text(text)
        if not any(rule.startswith(expected) and line > 0 for line, rule, _ in failures):
            print(f"self-test FAILED: {title}: {failures}")
            return 1
    print("npm workflow self-test: OK")
    return 0


def main(argv: list[str]) -> int:
    """Check the file named in argv, or run the self-test."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    if len(argv) != 2:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = Path(argv[1])
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as error:
        print(f"npm workflow: {error}", file=sys.stderr)
        return 1
    failures = check_text(text)
    for number, rule, message in failures:
        print(f"{path}:{number}: {rule}: {message}", file=sys.stderr)
    if failures:
        return 1
    print(f"npm workflow: OK ({path})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
