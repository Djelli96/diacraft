# shellcheck shell=bash disable=SC2034 # the variables this file sets are read by the scripts that source it
# What the packages share about the language packs: the spelling dictionaries that every desktop download carries, one folder a language under `language-packs/`,
# as packaging/language-packs.txt lists them. packaging/language-packs.sh fetches and lays them out; the package scripts (package.sh, the .deb, .rpm, AppImage and
# .msi scripts) put them in; the scripts that look at a package (smoke.sh, check-rpm.sh, check-msi.sh) look at them. Each reads this file with `source`; it is not
# run on its own, and it changes no shell option. The script that reads it defines `die` first. It uses bash 3.2 syntax, because the bash of macOS is that.
#
# A folder is the build's own only when it holds exactly the files the table names, no more (a hyphenation file would be one), and `spelling.aff` and `spelling.dic`
# have the SHA-256 of their row. `DIACRAFT_LANGUAGE_PACKS_TABLE` names another table, which the tests of the scripts use.

# What is said after a folder that holds the wrong packs.
packs_hint="run \`bash packaging/language-packs.sh fetch FOLDER\`, and give the package script a BIN_DIR that holds it as \`language-packs\`"
# The folder this file is in, made whole when the file is read (see packaging/stencils.sh).
packs_here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)

# The line a pack.toml of ours starts with: how install.sh tells its own pack folders from anything else.
pack_marker="# A separate work under its own licence, shipped beside DiaCraft and not linked into it."

pack_table_file() {
    printf '%s\n' "${DIACRAFT_LANGUAGE_PACKS_TABLE:-$packs_here/language-packs.txt}"
}

# The rows of the table, one to a line, checked: a row that is not of the form stops the script (a name in it becomes a path).
pack_rows() {
    local table rows
    table=$(pack_table_file)
    [ -f "$table" ] || die "there is no table of language packs: $table"
    rows=$(awk -F'\t' '
        /^#/ || /^[[:space:]]*$/ { next }
        {
            row = $0
            ok = NF == 9 && $1 ~ /^[a-z0-9]+(-[a-z0-9]+)*$/ && $2 != "" && $2 !~ /["\\]/ && $3 != "" && $3 !~ /["\\]/ && $4 ~ /^https:\/\/[^"\\ ]+$/ \
                && $5 ~ /^[0-9a-f]+$/ && length($5) == 64 && $6 ~ /^[0-9a-f]+$/ && length($6) == 64
            if ($7 == "upstream") ok = ok && $8 == "-"
            else ok = ok && $7 ~ /^https:\/\/[^"\\ ]+$/ && $8 ~ /^[0-9a-f]+$/ && length($8) == 64
            if ($1 in seen) ok = 0
            seen[$1] = 1
            n = split($9, files, ",")
            aff = dic = 0
            for (k in dest) delete dest[k]
            for (i = 1; i <= n; i++) {
                entry = files[i]
                name = entry
                from = ""
                at = index(entry, "=")
                if (at > 0) { name = substr(entry, 1, at - 1); from = substr(entry, at + 1) }
                if (name !~ /^(spelling\.(aff|dic)|LICENCES\/[A-Za-z0-9_][A-Za-z0-9._-]*)$/ || (name in dest)) ok = 0
                dest[name] = 1
                if (name == "spelling.aff") aff = 1
                if (name == "spelling.dic") dic = 1
                if ($7 == "upstream" && from !~ /^https:\/\/[^"\\ ]+#[0-9a-f]+$/) ok = 0
                if ($7 != "upstream" && from != "" && from !~ /^repo:[A-Za-z0-9._\/-]+$/) ok = 0
                if (from ~ /\.\./) ok = 0
            }
            if (!ok || !aff || !dic) { bad = row; exit 1 }
            print row
        }
        END { if (bad != "") { print bad > "/dev/stderr" } }
    ' "$table") || die "the table of language packs $table holds a row that is not of its form (above)"
    [ -n "$rows" ] || die "the table of language packs $table names no pack"
    printf '%s\n' "$rows"
}

# The sha256 command of the machine.
pack_sums() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$@"
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$@"
    else
        die "neither sha256sum nor shasum is here: the language packs cannot be looked at"
    fi
}

# Stops, saying what is wrong, unless the folder DIR holds exactly the packs of the table. WHAT is what the folder is, in the words of the message.
check_language_packs() { # check_language_packs DIR WHAT
    local dir=$1 what=$2 rows wanted found link
    [ -d "$dir" ] || die "$what has no language packs: there is no folder $dir ($packs_hint)"
    rows=$(pack_rows) || exit 1
    link=$(find "$dir" -type l | sed -n 1p)
    [ -z "$link" ] || die "$what holds a link in its language packs: $link"
    wanted=$(printf '%s\n' "$rows" | awk -F'\t' '{ print $1 "/pack.toml"; n = split($9, f, ","); for (i = 1; i <= n; i++) { name = f[i]; sub(/=.*$/, "", name); print $1 "/" name } }' | LC_ALL=C sort)
    found=$(cd "$dir" && find . -type f | sed 's|^\./||' | LC_ALL=C sort)
    if [ "$wanted" != "$found" ]; then
        local said
        said=$(awk 'FNR == NR { want[$0] = 1; next } { have[$0] = 1 }
            END {
                for (f in want) if (!(f in have)) { m = m " " f; nm++ }
                for (f in have) if (!(f in want)) { e = e " " f; ne++ }
                if (nm) printf "%d missing:%s; ", nm, substr(m, 1, 300)
                if (ne) printf "%d the table does not name:%s", ne, substr(e, 1, 300)
            }' <(printf '%s\n' "$wanted") <(printf '%s\n' "$found"))
        die "$what holds language packs that are not the table's: $said ($packs_hint)"
    fi
    local empty
    empty=$(find "$dir" -type f -size 0 | sed -n 1p)
    [ -z "$empty" ] || die "$what has an empty file in its language packs: $empty"
    local extra
    extra=$(cd "$dir" && find . -mindepth 1 -maxdepth 1 ! -type d | sed 's|^\./||' | sed -n 1p)
    [ -z "$extra" ] || die "$what has a file beside its language packs: $dir/$extra"
    [ "$(cd "$dir" && find . -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')" = "$(printf '%s\n' "$rows" | wc -l | tr -d ' ')" ] ||
        die "$what has a language pack folder that the table does not name, or lacks one (in $dir)"
    # The words themselves: each against the SHA-256 of its row, in one call.
    local expected actual
    expected=$(printf '%s\n' "$rows" | awk -F'\t' '{ print $5 "  " $1 "/spelling.aff"; print $6 "  " $1 "/spelling.dic" }' | LC_ALL=C sort -k2)
    # shellcheck disable=SC2046 # the names are checked by pack_rows: no space, no glob
    actual=$(cd "$dir" && pack_sums $(printf '%s\n' "$expected" | awk '{ print $2 }') | awk '{ name = $2; sub(/^\*/, "", name); print $1 "  " name }' | LC_ALL=C sort -k2) || exit 1
    if [ "$expected" != "$actual" ]; then
        die "$what has a dictionary that is not the table's: $(comm -13 <(printf '%s\n' "$expected" | LC_ALL=C sort) <(printf '%s\n' "$actual" | LC_ALL=C sort) | awk '{ print $2 }' | tr '\n' ' ') ($packs_hint)"
    fi
    local loc lic
    while IFS=$'\t' read -r loc _ lic _; do
        grep -qF -- "locale = \"$loc\"" "$dir/$loc/pack.toml" || die "$what: $dir/$loc/pack.toml does not name the locale $loc"
        grep -qF -- "licence = \"$lic\"" "$dir/$loc/pack.toml" || die "$what: $dir/$loc/pack.toml does not name the licence $lic"
    done <<<"$rows"
}

# Puts the packs of the folder SRC (the one beside the built programs) into the folder DEST of a package, which is made when it is not there, and checks them in both places.
add_language_packs() { # add_language_packs SRC DEST
    check_language_packs "$1" "the folder of the programs"
    mkdir -p "$2"
    cp -R "$1/." "$2/"
    find "$2" -type d -exec chmod 755 {} +
    find "$2" -type f -exec chmod 644 {} +
    check_language_packs "$2" "the package"
}
