#!/usr/bin/env bash
# SSOT: suite local obligatoria antes de push en delivery-close-cycle (AUT-130 / KA-SUITE-1).
# Paridad determinista con paso «Verify tools, processes & capsules» del job CI sddia-index-integrity
# (.github/workflows/sddia-index-qa.yml), más tests acotados delivery_close:: (no cargo test --lib completo; ver AUT-148).
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
HOOK_COMMON="${REPO_ROOT}/SddIA/scripts/qa/git-hooks/hook_common.sh"
# shellcheck source=/dev/null
source "$HOOK_COMMON"
cd "${REPO_ROOT}/SddIA"
export CARGO_TARGET_DIR="${REPO_ROOT}/SddIA/target"
if ! resolve_sddia_qa; then
  cargo build --release -p sddia-qa -q
  resolve_sddia_qa
fi
QA="${SDDIA_QA_BIN}"
if [[ "${SDDIA_LAB_FORCE_SUITE_RED:-}" == "1" ]]; then
  echo "SDDIA_LAB_FORCE_SUITE_RED=1 — fallo intencional de suite" >&2
  exit 42
fi
"${QA}" verify-tools-index
"${QA}" verify-process-integrity
"${QA}" verify-compiled-capsules
"${QA}" verify-contracts-parity --json
"${QA}" gate-event-manager-port --json
"${QA}" gate-eda-unit-no-real-backend --json
"${QA}" gate-env-dotenv-shell-hazard --json
bash "${REPO_ROOT}/SddIA/scripts/qa/test-vault-literal-dotenv-load.sh"
cargo test -p execute-process --lib delivery_close:: -q
exit 0