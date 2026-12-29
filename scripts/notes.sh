#!/usr/bin/env bash
# Text of a release: the section of the version in CHANGELOG.md, then the install notes.
#   scripts/notes.sh 0.1.0
set -euo pipefail
cd "$(dirname "$0")/.."
version=${1:?version, such as 0.1.0}

section=$(awk -v title="## $version" '
  /^## / { inside = ($0 == title); next }
  inside' CHANGELOG.md)
if [[ -z ${section//[[:space:]]/} ]]; then
  echo "CHANGELOG.md has no text for version $version" >&2
  exit 1
fi
printf '%s\n\n' "$section"
cat scripts/release-notes.md
