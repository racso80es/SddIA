#!/usr/bin/env bash
# SSOT: suite local obligatoria antes de push en delivery-close-cycle (AUT-130 / KA-SUITE-1).
# Paridad declarada con job sddia-index-integrity (verify-* índices) + tests librería execute-process.
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "${REPO_ROOT}/SddIA"
QA="${REPO_ROOT}/SddIA/target/debug/sddia-qa"
if [[ ! -x "${QA}" ]]; then
  cargo build -p sddia-qa -q
fi
if [[ "${SDDIA_LAB_FORCE_SUITE_RED:-}" == "1" ]]; then
  echo "SDDIA_LAB_FORCE_SUITE_RED=1 — fallo intencional de suite" >&2
  exit 42
fi
"${QA}" verify-tools-index
"${QA}" verify-process-integrity
cargo test -p execute-process --lib delivery_close:: -q
exit 0