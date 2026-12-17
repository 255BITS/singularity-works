#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
if ! command -v cargo-horizon-mod >/dev/null; then
    # Reuse a project-local tool cache on the development laptop.
    cache="${XDG_CACHE_HOME:-$HOME/.cache}/singularity-works/bin"
    if [[ -x "$cache/cargo-horizon-mod" ]]; then
        export PATH="$cache:$PATH"
    else
        echo "Install the pinned cargo-horizon-mod first. See README.md." >&2
        exit 1
    fi
fi
cargo +1.99.1 horizon-mod build --wasm
cargo +1.99.1 horizon-mod check target/horizon-mod/singularity_works.hmod --json
