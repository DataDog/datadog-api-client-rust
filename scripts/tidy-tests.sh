#!/usr/bin/env bash
# Rewrite the package dependencies of tests/Cargo.toml from packages/*/Cargo.toml, so the
# scenario crate depends on exactly the generated packages.
set -euo pipefail
export LC_ALL=C

cd "$(dirname "$0")/.."

[ -f packages/core/Cargo.toml ] || exit 0

manifest=tests/Cargo.toml
begin="# Split packages: written by scripts/tidy-tests.sh"
end="# End of split packages"

deps=""
for package_manifest in packages/*/Cargo.toml; do
    name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$package_manifest" | head -n 1)
    deps+="${name} = { path = \"../$(dirname "$package_manifest")\" }"$'\n'
done

DEPS="$deps" awk -v begin="$begin" -v end="$end" '
    $0 == begin { print; printf "%s", ENVIRON["DEPS"]; skip = 1; next }
    $0 == end { skip = 0 }
    !skip { print }
' "$manifest" > "$manifest.tmp"
mv "$manifest.tmp" "$manifest"
