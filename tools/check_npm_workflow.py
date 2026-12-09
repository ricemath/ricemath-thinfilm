#!/usr/bin/env python3
"""Check the npm publish workflow: a publish runs only on a tag, from environment npm.

Standard library only. Usage:
  python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml
  python3 -I tools/check_npm_workflow.py --self-test

The check reads the file line by line. It fails, with the file and line, when:
  - a step that runs `npm publish` without `--dry-run` can run on workflow_dispatch;
  - the job that publishes has no `environment: npm`;
  - the push tag pattern is not `npm-v*`;
  - the tag/version check (tag == npm-v + wasm/js/package.json version) is missing;
  - an action is not pinned by a 40-character commit sha.
"""

import re
import sys
from pathlib import Path

JOB_HEADER = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP_START = re.compile(r"^(\s*)-\s+(name|run|uses|id|if|working-directory|with|env):")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
SHA_PIN = re.compile(r"@[0-9a-f]{40}(?:\s|$)")
TAG_LINE = re.compile(r"^\s*tags:\s*\[(.*)\]\s*$")
TAG_GATE = "github.ref_type == 'tag'"


def job_bounds(lines, index):
    """Return (header_index, end_index) of the job that contains line index, or (None, None)."""
    header = None
    for pos in range(index, -1, -1):
        if JOB_HEADER.match(lines[pos]) and lines[pos].strip() != "jobs:":
            header = pos
            break
    if header is None:
        return None, None
    end = len(lines)
    for pos in range(header + 1, len(lines)):
        if JOB_HEADER.match(lines[pos]):
            end = pos
            break
    return header, end


def job_value(lines, header, end, key):
    for pos in range(header + 1, end):
        match = re.match(r"^    " + key + r":\s*(.*?)\s*$", lines[pos])
        if match:
            return match.group(1).strip().strip("'\"")
    return None


def step_if(lines, index):
    """Return the step-level if: text governing line index, or ''."""
    start = None
    indent = 0
    for pos in range(index, -1, -1):
        match = STEP_START.match(lines[pos])
        if match:
            start = pos
            indent = len(match.group(1)) + 2
            break
    if start is None:
        return ""
    for pos in range(start, index + 1):
        match = re.match(r"^\s{%d}if:\s*(.*?)\s*$" % indent, lines[pos])
        if match:
            return match.group(1)
    return ""


def check_text(text, name):
    """Return a list of (line, rule, message) failures for the workflow text."""
    lines = text.split("\n")
    failures = []
    publish_lines = []
    dry_run_lines = []

    tag_seen = False
    tag_ok = False
    for number, line in enumerate(lines, start=1):
        if line.lstrip().startswith("#"):
            continue
        tag = TAG_LINE.match(line)
        if tag:
            tag_seen = True
            items = [item.strip().strip("'\"") for item in tag.group(1).split(",") if item.strip()]
            if items != ["npm-v*"]:
                failures.append((number, "tag pattern", "the push tag pattern must be npm-v*"))
        if "npm-v$version" in line or 'npm-v$version"' in line:
            tag_ok = True
        if "npm publish" in line and not line.lstrip().startswith("#"):
            if "--dry-run" in line:
                dry_run_lines.append(number)
            else:
                publish_lines.append(number - 1)

    if not tag_seen:
        failures.append((1, "tag pattern", "no push tag pattern npm-v* found"))
    if not tag_ok or "package.json" not in text:
        failures.append((1, "tag/version check", "no check that the tag is npm-v + the wasm/js/package.json version"))
    if not dry_run_lines:
        failures.append((1, "dry run", "no npm publish --dry-run step for a manual run"))

    for index in publish_lines:
        header, end = job_bounds(lines, index)
        governing = step_if(lines, index)
        job_if = job_value(lines, header, end, "if") if header is not None else None
        gate = governing + " " + (job_if or "")
        if TAG_GATE not in gate:
            failures.append((index + 1, "dispatch",
                             "npm publish without --dry-run can run on workflow_dispatch"))
        environment = job_value(lines, header, end, "environment") if header is not None else None
        if environment != "npm":
            failures.append((index + 1, "environment",
                             "the job that publishes must have environment: npm"))

    for number, line in enumerate(lines, start=1):
        uses = USES.match(line)
        if uses and not SHA_PIN.search(uses.group(1) + " "):
            failures.append((number, "action pin",
                             "action must be pinned by a 40-character commit sha"))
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


def self_test():
    cases = [
        ("good file passes", GOOD, None),
        ("publish without dry run can run on dispatch",
         GOOD.replace("        if: github.event_name == 'workflow_dispatch'\n        working-directory: wasm/js\n"
                      "        run: npm publish --dry-run --access public",
                      "        working-directory: wasm/js\n        run: npm publish --access public"),
         "dispatch"),
        ("publish job has no environment",
         GOOD.replace("    environment: npm\n", ""), "environment"),
        ("tag pattern is not npm-v*",
         GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "tag pattern"),
        ("tag/version check missing",
         GOOD.replace('"npm-v$version"', '"x"'), "tag/version check"),
        ("action not pinned by sha",
         GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                      "actions/checkout@v4"), "action pin"),
    ]
    for title, text, expected in cases:
        failures = check_text(text, "self-test")
        if expected is None:
            if failures:
                print("self-test FAILED: %s: %r" % (title, failures))
                return 1
            continue
        matches = [item for item in failures if item[1].startswith(expected)]
        if not matches or any(item[0] < 1 for item in matches):
            print("self-test FAILED: %s: %r" % (title, failures))
            return 1
    print("npm workflow self-test: OK")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    if len(argv) != 2:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = Path(argv[1])
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as error:
        print("npm workflow: %s" % error, file=sys.stderr)
        return 1
    failures = check_text(text, str(path))
    for number, rule, message in failures:
        print("%s:%d: %s: %s" % (path, number, rule, message), file=sys.stderr)
    if failures:
        return 1
    print("npm workflow: OK (%s)" % path)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
