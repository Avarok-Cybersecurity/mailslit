#!/usr/bin/env bash
# CI guards: every tracked source file has at most 250 lines, the crates forbid unsafe code, no
# message outside the generated ones is committed, and every shown dependency line pins this version.
set -euo pipefail
limit=250
failures=0
fail() { echo "::error::$1"; failures=$((failures + 1)); }

while IFS= read -r file; do
  lines=$(wc -l < "$file" | tr -d '[:space:]')
  [ "$lines" -le "$limit" ] || fail "${file} has ${lines} lines (limit ${limit})"
done < <(git ls-files '*.rs' '*.mjs' '*.sh' '*.py' '*.pyi' '*.yml' '*.md' ':!:CHANGELOG.md' ':!:docs/spec/cases/*')

for lib in crates/mailslit/src/lib.rs crates/mailslit-py/src/lib.rs; do
  grep -q '^#!\[forbid(unsafe_code)\]' "$lib" || fail "${lib} does not forbid unsafe code"
done
if git grep -n -E '\bunsafe\b' -- 'crates/*.rs' | grep -v 'forbid(unsafe_code)'; then
  fail "the word unsafe appears in crate sources"
fi

mails=$(git ls-files '*.msg' '*.eml' '*.pst' | grep -v '^crates/mailslit/tests/data/\(ansi\|full\|text-in-rtf\)\.msg$' || true)
[ -z "$mails" ] || fail "mails that no script here generates: ${mails}"

# Whoever copies a line from our texts gets an exact pin of this version.
version=$(sed -n '/^\[workspace.package\]/,/^\[/{s/^version *= *"\([^"]*\)".*/\1/p;}' Cargo.toml)
[ "$version" = "$(sed -n '/^\[project\]/,/^\[/{s/^version *= *"\([^"]*\)".*/\1/p;}' pyproject.toml)" ] || fail "pyproject.toml has another version"
texts=(README.md llms.txt refresh.toml docs/should-you-replace-extract-msg.md crates/mailslit/README.md)
pins=$(git grep -n -E 'pip install mailslit|^[+ ]*mailslit *(=|@)|"[+] mailslit' -- "${texts[@]}" || true)
[ "$(wc -l <<<"$pins")" -ge 7 ] || fail "the pins are no longer where this check looks"
if grep -v -F -e "mailslit==${version}" -e "mailslit = \"=${version}\"" <<<"$pins"; then
  fail "a line above does not pin ${version}"
fi

[ "$failures" -eq 0 ] || { echo "${failures} guard failure(s)"; exit 1; }
echo "guards: all clear"
