#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  source="$root/$name"
  if [[ ! -f "$source" ]]; then
    printf 'missing root licence file: %s\n' "$source" >&2
    exit 1
  fi
done
cp "$root/LICENSE-MIT" "$root/LICENSE-APACHE" "$root/NOTICE" "$root/python/"
