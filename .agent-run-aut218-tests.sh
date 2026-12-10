#!/usr/bin/env bash
# AUT-218 — helper local (Shell tool bloqueado en sesión Tekton).
set -euo pipefail
cd "$(dirname "$0")"
cargo test -p execute-process --lib aut218 -- --nocapture
cargo test -p execute-process --lib pr_cycle_proofs -- --nocapture
cargo test -p execute-process --lib fracture_dedup -- --nocapture
cargo test -p execute-process --lib 'accept_pr::' -- --nocapture
cargo test -p execute-process --lib tracker_pbi_meta -- --nocapture
cargo test -p kalma2-bridge -- --nocapture
cargo test -p sddia-daemon-runtime --lib github_bridge -- --nocapture
