#!/usr/bin/env bash
# Regenerates THIRD_PARTY_NOTICES.md (cargo install --locked cargo-about --features cli).
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo about generate --locked installer/notices/about.hbs -o target/crates-notices.md
cat installer/notices/header.md target/crates-notices.md > THIRD_PARTY_NOTICES.md
