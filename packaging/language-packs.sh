#!/usr/bin/env bash
# Fetches the language packs of packaging/language-packs.txt, checks each against its SHA-256 and lays them out in a folder, one folder a language:
# `<locale>/pack.toml`, `spelling.aff`, `spelling.dic` and `LICENCES/`. The release workflow runs it once and hands the folder to every packaging job; the
# package scripts read it from `language-packs/` beside the built programs.
#
#   packaging/language-packs.sh fetch OUT_DIR    lay the packs out in OUT_DIR, which must not be there, or be empty, or hold these packs already
#   packaging/language-packs.sh check DIR        stop unless DIR holds exactly the packs of the table
#
# Environment (optional):
#   DIACRAFT_LANGUAGE_PACKS_TABLE   another table (the tests)
#   DIACRAFT_LANGUAGE_PACKS_CACHE   a folder that keeps the downloads between runs; each file is checked again before it is used
#
# The downloads are pinned by SHA-256: a file that changed, or is missing, stops the script with words, and the release fails rather than ship without a pack. No
# network is used for a file the cache already holds. Needs bash 3.2, curl, zstd, tar, awk and sha256sum or shasum.
set -euo pipefail

script=language-packs.sh
# shellcheck source=packaging/common.sh
source "$(dirname "$0")/common.sh"

usage() { die "usage: language-packs.sh fetch OUT_DIR | check DIR"; }

[ $# -eq 2 ] || usage
mode=$1
out=$2

case $mode in
check)
    check_language_packs "$out" "the folder"
    echo "language-packs.sh: $out holds the $(pack_rows | wc -l | tr -d ' ') packs of $(pack_table_file)"
    exit 0
    ;;
fetch) ;;
*) usage ;;
esac

if [ -d "$out" ] && [ -n "$(find "$out" -mindepth 1 -maxdepth 1 | sed -n 1p)" ]; then
    # A second run on the same folder is fine when the packs are there; anything else is not this script's to remove.
    (check_language_packs "$out" "the folder") >/dev/null 2>&1 || die "$out is not empty and does not hold the packs of the table: remove it, or name another folder"
    echo "language-packs.sh: $out holds the packs already"
    exit 0
fi

rows=$(pack_rows)
parent=$(dirname "$out")
mkdir -p "$parent"
work=$(mktemp -d "$parent/.language-packs.XXXXXX")
trap 'rm -rf "$work"' EXIT
cache=${DIACRAFT_LANGUAGE_PACKS_CACHE:-$work/cache}
mkdir -p "$cache"

# download URL SHA DEST_NAME: puts the file of the pinned SHA-256 at $cache/DEST_NAME. A cached file is used only when its digest is the pinned one.
download() {
    local url=$1 sha=$2 file=$cache/$3
    if [ -f "$file" ]; then
        if [ "$(pack_sums "$file" | awk '{ print $1 }')" = "$sha" ]; then
            return 0
        fi
        rm -f "$file"
    fi
    command -v curl >/dev/null 2>&1 || die "curl is not here: the language packs cannot be fetched"
    curl --proto '=https' --tlsv1.2 --fail --silent --show-error --location --retry 5 --retry-all-errors --output "$file.part" "$url" ||
        die "cannot fetch $url"
    local got
    got=$(pack_sums "$file.part" | awk '{ print $1 }')
    [ "$got" = "$sha" ] || die "the file at $url is not the pinned one: its SHA-256 is $got and the table says $sha"
    mv "$file.part" "$file"
}

mkdir "$work/packs"
while IFS=$'\t' read -r locale name licence upstream _ _ source sha files; do
    pack=$work/packs/$locale
    mkdir -p "$pack/LICENCES"
    tarfile=""
    if [ "$source" != upstream ]; then
        command -v zstd >/dev/null 2>&1 || die "zstd is not here: the language pack archives cannot be opened"
        download "$source" "$sha" "$locale.tar.zst"
        tarfile=$work/$locale.tar
        zstd -dcq "$cache/$locale.tar.zst" >"$tarfile" || die "$locale: the archive is not a zstd file"
    fi
    licence_texts=""
    IFS=',' read -r -a entries <<<"$files"
    for entry in "${entries[@]}"; do
        dest=${entry%%=*}
        from=""
        [ "$dest" = "$entry" ] || from=${entry#*=}
        case $from in
        "") tar -xOf "$tarfile" "$dest" >"$pack/$dest" || die "$locale: the archive holds no $dest" ;;
        repo:*) cp "$root/${from#repo:}" "$pack/$dest" || die "$locale: there is no ${from#repo:} in the repository" ;;
        *)
            url=${from%#*}
            digest=${from##*#}
            download "$url" "$digest" "$digest"
            cp "$cache/$digest" "$pack/$dest"
            ;;
        esac
        case $dest in
        LICENCES/*) licence_texts="$licence_texts${licence_texts:+, }\"${dest#LICENCES/}\"" ;;
        esac
    done
    [ -z "$tarfile" ] || rm -f "$tarfile"
    {
        echo "$pack_marker"
        echo "locale = \"$locale\""
        echo "name = \"$name\""
        echo "licence = \"$licence\""
        echo "upstream = \"$upstream\""
        echo "licence_texts = [$licence_texts]"
    } >"$pack/pack.toml"
    echo "language-packs.sh: $locale ($licence)"
done <<<"$rows"

# A folder that is there and empty is taken over.
[ ! -d "$out" ] || rmdir "$out"
mv "$work/packs" "$out"
find "$out" -type d -exec chmod 755 {} +
find "$out" -type f -exec chmod 644 {} +
check_language_packs "$out" "the folder"
echo "language-packs.sh: laid out $(printf '%s\n' "$rows" | wc -l | tr -d ' ') packs in $out"
