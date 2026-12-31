#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
tag="${1:?Expected a version tag}"
[[ "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || exit 1
awk -v version="${tag#v}" '
  /^## / { active = ($0 == "## " version); if (active) found++; next }
  active {
    if (/^### /) {
      if (/New features$/) feature++
      if (/Improvements$/) improvement++
      if (/Bug fixes$/) fix++
    }
    print
  }
  END {
    if (found != 1 || feature != 1 || improvement != 1 || fix != 1) {
      print "Expected one version with New features, Improvements and Bug fixes" > "/dev/stderr"
      exit 1
    }
  }
' CHANGELOG.md
