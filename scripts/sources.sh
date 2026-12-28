#!/usr/bin/env bash
# Fetch the Lean files of the samples: their code and their comments.
# Only the folders that the samples use, at the commit each sample was extracted from.
#
# Usage: scripts/sources.sh DIR
#   Then: OPENAI_MATH=DIR/openai-math/lean ABC_LEAN=DIR/abc-lean/src MATHLIB=DIR/mathlib scripts/dist.sh
set -euo pipefail
mkdir -p "$1"
dir=$(realpath "$1")
cd "$(dirname "$0")/.."

# files MODULES ROOT SAMPLE...: paths of the modules of these samples.
files() {
    local modules=$1 root=$2
    shift 2
    gzip -dc "${@/#/samples/}" | grep -oE "\"m\":\"($modules)(\.[^\"]*)?\"" | sort -u |
        sed -e 's/^"m":"//' -e 's/"$//' -e 's|\.|/|g' -e "s|^|$root|" -e 's/$/.lean/'
}

# fetch NAME URL COMMIT: the files listed on the input.
fetch() {
    local repo=$dir/$1 url=$2 commit=$3 list
    list=$(cat)
    git init -q "$repo"
    git -C "$repo" config remote.origin.url "$url"
    git -C "$repo" config remote.origin.promisor true
    git -C "$repo" config remote.origin.partialclonefilter blob:none
    git -C "$repo" fetch -q --depth 1 --filter=blob:none origin "$commit"
    xargs -n 1 dirname <<<"$list" | sort -u | git -C "$repo" sparse-checkout set --cone --stdin
    git -C "$repo" switch -q --detach "$commit"
    while read -r file; do
        [[ -f $repo/$file ]] || { echo "$1: $file is missing" >&2; exit 1; }
    done <<<"$list"
    echo "$1: $(wc -l <<<"$list") files"
}

files OAI lean/ {seven-colours,nine-circle,triangular-covering,abc,beal,riemann}.jsonl.gz |
    fetch openai-math https://github.com/openai/math 25d68c071b4859f800ddbe07a3d51f37830104d2
files 'Theorems|New|Lib|Definitions' src/ {abc,riemann}-short.jsonl.gz |
    fetch abc-lean https://github.com/lsernau/abc-lean 6b1a33c1a32933e35fb9584b09ac00f74f4eea16
files Mathlib '' infinite-primes.jsonl.gz |
    fetch mathlib https://github.com/leanprover-community/mathlib4 d13f23b723b8a846827a245b89c10fc7d3f11612
