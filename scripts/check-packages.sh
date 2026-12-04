#!/usr/bin/env bash
# Check the core and every split package on its own, outside the workspace, against packages/core:
# the core with its default features and with only `wasm`, and each package with its default features.
# Extra arguments go to every cargo call.
set -euo pipefail
shopt -s nullglob

cd "$(dirname "$0")/.."

manifests=(packages/*/Cargo.toml)
if [ ${#manifests[@]} -eq 0 ]; then
    echo "No packages to check"
    exit 0
fi
if [ ! -f packages/core/Cargo.toml ]; then
    echo "packages/core/Cargo.toml is missing"
    exit 1
fi

# A copy outside the repository keeps the root workspace and its [patch] out of the check.
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp -R packages "$work/"
patch="patch.crates-io.datadog-api-client-core.path=\"$work/packages/core\""

cargo check --manifest-path "$work/packages/core/Cargo.toml" "$@"
cargo check --manifest-path "$work/packages/core/Cargo.toml" --no-default-features --features wasm "$@"

checked=1
failed=()
for manifest in "$work"/packages/*/Cargo.toml; do
    dir=$(dirname "$manifest")
    [ "$dir" = "$work/packages/core" ] && continue
    echo "Checking packages/$(basename "$dir")"
    if cargo check --manifest-path "$manifest" --config "$patch" "$@"; then
        checked=$((checked + 1))
    else
        failed+=("packages/$(basename "$dir")")
    fi
done

echo "Checked $checked of ${#manifests[@]} packages"
if [ ${#failed[@]} -ne 0 ]; then
    printf 'Failed: %s\n' "${failed[@]}"
    exit 1
fi
