#!/usr/bin/env bash
# The cache of what the `ci` job builds of MailCraft's own crates (ci.yml). rust-cache keeps the
# third-party crates and drops ours, so without this every run builds all of the workspace again.
#
#   list    after rust-cache's restore: notes which files in target/ came from it.
#   unpack  after the restore of `own.tar`: puts our crates' outputs back, then dates the sources
#           so cargo rebuilds exactly what differs from the commit they were built from.
#   pack    on main, after a green run: everything in target/ that rust-cache didn't bring, and the
#           commit it was built from, into `own.tar` for the save.
#
# Cargo decides a workspace crate is up to date by comparing its sources' mtimes with its outputs'.
# A fresh checkout dates every file and directory now, so restored outputs would all look stale.
# `unpack` dates every tracked file and directory 2000-01-01, then dates now each file that differs
# between the cached build's commit and the one checked out, and the directory holding it (a build
# script may watch a directory: `crates/i18n/build.rs` watches `po/`, and a file added there or
# taken away must rerun it), so only those crates and what depends on them are rebuilt.
# Whenever that commit can't be read, nothing is redated: every file stays newer than every output
# and cargo rebuilds all of our crates, as it would without the cache. Run from the checkout's root.
set -euo pipefail
export LC_ALL=C # one sort order for `sort` and `comm`
dir="${RUNNER_TEMP:?}/own-build-cache"
# On Windows, a path in a form with no drive letter's colon, which tar would take for a host name.
if command -v cygpath >/dev/null; then dir=$(cygpath -u "$dir"); fi
mkdir -p "$dir"
marker=target/.own-build-commit

case "${1:-}" in
  list)
    if [[ -d target ]]; then find target -type f | sort >"$dir/deps.list"; else : >"$dir/deps.list"; fi
    echo "own-build-cache: $(wc -l <"$dir/deps.list") files in target/ came from rust-cache"
    ;;

  unpack)
    if [[ ! -f $dir/own.tar ]]; then
      echo "own-build-cache: nothing restored; all of the workspace builds"
      exit 0
    fi
    tar -xf "$dir/own.tar"
    rm -f "$dir/own.tar"
    base=$(cat "$marker" 2>/dev/null || true)
    if [[ ! $base =~ ^[0-9a-f]{40}$ ]]; then
      echo "::warning::own-build-cache: the restored outputs don't say their commit; all of the workspace builds"
      exit 0
    fi
    if ! git cat-file -e "$base^{tree}" 2>/dev/null && ! git fetch --quiet --no-tags --depth=1 origin "$base"; then
      echo "::warning::own-build-cache: can't fetch $base; all of the workspace builds"
      exit 0
    fi
    changed="$dir/changed.list"
    git diff --name-only --no-renames -z "$base" HEAD >"$changed"
    git ls-files -z | xargs -0 touch -m -t 200001010000
    git ls-tree -r -d -z --name-only HEAD | xargs -0 touch -m -t 200001010000
    touch -m -t 200001010000 .
    # Each file the diff names, unless it is gone (cargo sees a missing file anyway), and the
    # nearest directory above it that is still there.
    while IFS= read -r -d '' f; do
      if [[ -e $f ]]; then touch -m "$f"; fi
      d=$(dirname "$f")
      while [[ ! -d $d ]]; do d=$(dirname "$d"); done
      touch -m "$d"
    done <"$changed"
    echo "own-build-cache: built at $base; $(tr -cd '\0' <"$changed" | wc -c) files differ from it"
    ;;

  pack)
    sha="${GITHUB_SHA:?}"
    printf '%s\n' "$sha" >"$marker"
    # Test scratch files and nextest's own state are not build outputs.
    find target -type f ! -path 'target/tmp/*' ! -path 'target/nextest/*' | sort \
      | comm -23 - "$dir/deps.list" | { grep -vxF "$marker" || true; } >"$dir/own.list"
    echo "$marker" >>"$dir/own.list"
    tar -cf "$dir/own.tar" -T "$dir/own.list"
    echo "own-build-cache: $(wc -l <"$dir/own.list") files, $(du -m "$dir/own.tar" | cut -f1) MB, built at $sha"
    ;;

  *)
    echo "usage: own-build-cache.sh list|unpack|pack" >&2
    exit 2
    ;;
esac
