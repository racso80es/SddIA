#!/usr/bin/env bash
# Lab: gate pre-commit + helpers linear todos intake (AUT-14).
set -euo pipefail
HOOK_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/git-hooks" && pwd)"
# shellcheck source=git-hooks/hook_common.sh
source "$HOOK_DIR/hook_common.sh"

if ! tracker_provider_is_linear; then
  echo "SKIP: manifiesto sin provider linear" >&2
  exit 0
fi

assert_blocked_path() {
  local path="$1"
  if path_under_todos_bucket "$path"; then
    return 0
  fi
  echo "FAIL: se esperaba bucket todos para $path" >&2
  exit 1
}

assert_open_path() {
  local path="$1"
  if path_under_todos_bucket "$path"; then
    echo "FAIL: no debería ser bucket todos: $path" >&2
    exit 1
  fi
}

assert_blocked_path "docs/todos/pending/foo.md"
assert_blocked_path "docs/todos/done/bar.md"
# MAN-61 Ola 2A: ruta de ciclo vía cápsula sw-cycle-persist (op resolve_persist_ref);
# fallback sin binario: SSOT cumulo.paths.json (paths.featurePath). Sin literal de raíz de ciclo.
resolve_cycle_artifact_path() {
  local slug="$1" file="$2" bin="" c out root=""
  for c in "$REPO/SddIA/target/release/sw-cycle-persist" "$REPO/SddIA/target/debug/sw-cycle-persist"; do
    if [[ -x "$c" ]]; then
      bin="$c"
      break
    fi
  done
  if [[ -n "$bin" ]]; then
    out=$(printf '%s' "{\"meta\":{\"schemaVersion\":\"2.0\",\"entityKind\":\"tool\",\"entityId\":\"sw-cycle-persist\"},\"request\":{\"op\":\"resolve_persist_ref\",\"kind\":\"feature\",\"slug\":\"$slug\"}}" | "$bin" 2>/dev/null) || true
    root=$(printf '%s' "$out" | sed -n 's/.*"persist_ref"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -1)
  fi
  if [[ -z "$root" ]]; then
    root=$(sed -n 's/.*"featurePath"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$REPO/SddIA/core/cumulo.paths.json" | head -1)
    root="${root}/${slug}"
  fi
  printf '%s/%s' "$root" "$file"
}

assert_open_path "$(resolve_cycle_artifact_path x objectives.md)"

echo "OK: test-linear-todos-intake-gate"
