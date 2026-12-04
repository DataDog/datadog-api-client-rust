#!/bin/bash

set -euo pipefail

# The workspace has no members until the first generation writes packages/core.
if [ ! -f packages/core/Cargo.toml ]; then
    exit 0
fi
cargo fmt
# Keep the second pass: rustfmt has an idempotency edge case on generated code.
cargo fmt
