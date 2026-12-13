#!/usr/bin/env bash
# Ola 0 AUT-236: captura oráculo rojo (dos tests --lib execute-process).
set -uo pipefail
cd /home/racso/Proyectos/SddIA
BIN=SddIA/target/release/sddia-qa
if [[ ! -x "$BIN" ]]; then
  echo "missing release sddia-qa: $BIN" >&2
  exit 127
fi
RUN=("$BIN" run-cargo-test --)
OUT=docs/fixes/aut-236-execute-process-lib-fixtures/oracle-red.log
mkdir -p "$(dirname "$OUT")"
{
  echo "========== TEST 1: engine::done_gate::tests::ac17_git_still_requires_pbi_archived =========="
  set +e
  "${RUN[@]}" -p execute-process --lib engine::done_gate::tests::ac17_git_still_requires_pbi_archived 2>&1
  EC1=$?
  echo "EXIT_CODE_TEST_1=$EC1"
  echo ""
  echo "========== TEST 2: engine::pull_request_review::tests::promote_verdict_after_veredicto_enables_pre_handoff_attestation =========="
  "${RUN[@]}" -p execute-process --lib engine::pull_request_review::tests::promote_verdict_after_veredicto_enables_pre_handoff_attestation 2>&1
  EC2=$?
  echo "EXIT_CODE_TEST_2=$EC2"
} >"$OUT"
exit 0