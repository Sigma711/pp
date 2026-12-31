#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
tag="${1:?Expected a version tag}"
[[ "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || exit 1

section() {
    awk -v version="${tag#v}" '
      /^## / { active = ($0 == "## " version); if (active) found++; next }
      active {
        if (/^### ✨ /) features++
        if (/^### 🛠 /) improvements++
        if (/^### 🩹 /) fixes++
        print
      }
      END {
        if (found != 1 || features != 1 || improvements != 1 || fixes != 1) {
          print FILENAME ": missing or duplicate release section for " version > "/dev/stderr"
          exit 1
        }
      }
    ' "$1"
}

while IFS='|' read -r code name; do
    file=CHANGELOG.md
    if [[ "$code" != en ]]; then
        file="docs/i18n/$code/CHANGELOG.md"
        printf '\n<details><summary>%s</summary>\n\n' "$name"
    fi
    printf '<!-- pp:%s -->\n' "$code"
    section "$file"
    printf '\n<!-- /pp -->\n'
    if [[ "$code" != en ]]; then printf '\n</details>\n'; fi
done < docs/languages.txt
