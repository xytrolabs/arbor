#!/usr/bin/env bash
# Publish built artifacts to the website's download directory.
#
#   scripts/publish-dist.sh [DIST_DIR] [SITE_DL_DIR]
#
# Defaults: DIST_DIR=dist-ci (as downloaded by `gh run download`), and
# SITE_DL_DIR=$HOME/Desktop/XytroLabs/arbor-site/dl.
#
# Only versioned files are copied. Version-less aliases must never be hosted:
# their contents change under a stable URL, so a CDN can serve an old archive
# while handing over a fresh checksum (that is exactly what broke installs once
# already). The installer resolves the version from latest.txt instead.
set -euo pipefail

cd "$(dirname "$0")/.."

DIST="${1:-dist-ci}"
SITE_DL="${2:-$HOME/Desktop/XytroLabs/arbor-site/dl}"

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
[ -n "$VERSION" ] || { echo "error: no version in Cargo.toml" >&2; exit 1; }
[ -d "$DIST" ] || { echo "error: no such directory: $DIST" >&2; exit 1; }
[ -d "$SITE_DL" ] || { echo "error: no such directory: $SITE_DL" >&2; exit 1; }

echo "==> publishing $VERSION from $DIST"

copied=0
while IFS= read -r -d '' file; do
    name="$(basename "$file")"
    case "$name" in
        "arbor-$VERSION-"*.tar.gz | "arbor-$VERSION-"*.zip | \
        "arbor-$VERSION-"*.tar.gz.sha256 | "arbor-$VERSION-"*.zip.sha256)
            cp -f "$file" "$SITE_DL/$name"
            echo "    $name"
            copied=$((copied + 1))
            ;;
    esac
done < <(find "$DIST" -type f -print0)

[ "$copied" -gt 0 ] || { echo "error: found no arbor-$VERSION-* artifacts" >&2; exit 1; }

printf '%s\n' "$VERSION" > "$SITE_DL/latest.txt"
echo "==> latest.txt -> $VERSION"

# Every advertised archive must have a checksum next to it.
missing=0
for archive in "$SITE_DL"/arbor-"$VERSION"-*.tar.gz "$SITE_DL"/arbor-"$VERSION"-*.zip; do
    [ -e "$archive" ] || continue
    if [ ! -f "$archive.sha256" ]; then
        echo "    MISSING checksum: $(basename "$archive").sha256" >&2
        missing=$((missing + 1))
    fi
done
[ "$missing" -eq 0 ] || { echo "error: $missing archive(s) without checksums" >&2; exit 1; }

echo
echo "==> published archives"
ls -la "$SITE_DL"/arbor-"$VERSION"-* | awk '{printf "  %10s  %s\n", $5, $9}'
echo
echo "Remember to update the download table in arbor-site/index.html to $VERSION."
