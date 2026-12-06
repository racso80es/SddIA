#!/usr/bin/env bash
# Vacuna AUT-183: resolve CLI (discard pin + preferencia release) + wrapper --inputs-file /tmp.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
# shellcheck source=../common/sddia_shell_lib.sh
source "$ROOT/SddIA/scripts/common/sddia_shell_lib.sh"

fail() { echo "FAIL: $*" >&2; exit 1; }

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# --- fixtures ELF bajo repo sintético ---
mkdir -p "$tmp/repo/SddIA/target/debug" "$tmp/repo/SddIA/target/release" "$tmp/foreign"
cp /bin/true "$tmp/repo/SddIA/target/debug/execute-process"
cp /bin/true "$tmp/repo/SddIA/target/release/execute-process"
cp /bin/true "$tmp/foreign/execute-process"
chmod +x \
  "$tmp/repo/SddIA/target/debug/execute-process" \
  "$tmp/repo/SddIA/target/release/execute-process" \
  "$tmp/foreign/execute-process"
# debug mtime estrictamente mayor que release
touch -d '2020-01-01 00:00:00' "$tmp/repo/SddIA/target/release/execute-process"
touch -d '2024-01-01 00:00:00' "$tmp/repo/SddIA/target/debug/execute-process"

# T1 — pin foráneo descartado (F-DEP-09)
unset SDDIA_EXECUTE_PROCESS_BIN || true
export SDDIA_EXECUTE_PROCESS_BIN="$tmp/foreign/execute-process"
_sddia_discard_foreign_orchestrator_pin "$tmp/repo"
[[ -z "${SDDIA_EXECUTE_PROCESS_BIN:-}" ]] || fail "T1: pin foráneo no descartado"
SDDIA_ALLOW_STALE_RUNTIME=0 _sddia_resolve_orchestrator "$tmp/repo" || fail "T1: resolve tras discard"
case "$SDDIA_EXECUTE_PROCESS_BIN" in
  "$tmp/repo/SddIA/target/"*) ;;
  *) fail "T1: bin fuera de repo: $SDDIA_EXECUTE_PROCESS_BIN" ;;
esac
echo "OK T1 discard-foreign-pin"

# T2 — gate stale inactivo + ambos ELF + debug más nuevo → release
unset SDDIA_EXECUTE_PROCESS_BIN || true
SDDIA_ALLOW_STALE_RUNTIME=0 _sddia_resolve_orchestrator "$tmp/repo" || fail "T2: resolve"
[[ "$SDDIA_EXECUTE_PROCESS_BIN" == "$tmp/repo/SddIA/target/release/execute-process" ]] \
  || fail "T2: esperado release, got=$SDDIA_EXECUTE_PROCESS_BIN"
echo "OK T2 prefer-release-stale-gate"

# T3 — allow-stale + debug mtime mayor → debug (F-DEP-07 lab)
unset SDDIA_EXECUTE_PROCESS_BIN || true
SDDIA_ALLOW_STALE_RUNTIME=1 _sddia_resolve_orchestrator "$tmp/repo" || fail "T3: resolve"
[[ "$SDDIA_EXECUTE_PROCESS_BIN" == "$tmp/repo/SddIA/target/debug/execute-process" ]] \
  || fail "T3: esperado debug bajo allow-stale, got=$SDDIA_EXECUTE_PROCESS_BIN"
echo "OK T3 allow-stale-mtime"

# T4 — wrapper canónico + --inputs-file bajo /tmp sin os error 2 de resolve/lectura
# Oráculo mínimo AC-2: proceso inexistente tipado (corta antes de fases); no ENOENT opaco.
grep -q '_sddia_discard_foreign_orchestrator_pin' "$ROOT/sddia-run.sh" \
  || fail "T4: sddia-run.sh sin discard pin"
inputs="$(mktemp /tmp/aut183-inputs.XXXXXX.json)"
trap 'rm -rf "$tmp" "$inputs"' EXIT
printf '%s\n' '{"probe":"aut-183"}' >"$inputs"
out=""
set +e
out="$(cd "$ROOT" && SDDIA_ALLOW_STALE_RUNTIME=0 ./sddia-run.sh \
  --process __aut183_probe_missing__ --foreground --inputs-file "$inputs" 2>&1)"
rc=$?
set -e
if printf '%s' "$out" | grep -q 'os error 2'; then
  fail "T4: envelope/salida contiene os error 2: $out"
fi
if printf '%s' "$out" | grep -qiE 'No such file or directory'; then
  # Solo falla si el mensaje es el ENOENT opaco (sin path tipado --inputs-file)
  if ! printf '%s' "$out" | grep -q '--inputs-file'; then
    fail "T4: ENOENT opaco sin path: $out"
  fi
fi
# Debe haber ejecutado el orquestador (rc≠127) y preferiblemente error tipado de proceso
[[ "$rc" -ne 127 ]] || fail "T4: exec falló (comando no encontrado)"
echo "OK T4 wrapper-inputs-file-tmp (rc=$rc)"

echo "OK sddia-run-orchestrator-resolve"
