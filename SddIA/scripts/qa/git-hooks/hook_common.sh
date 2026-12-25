#!/usr/bin/env bash
# Utilidades compartidas hooks Git SddIA (Ola 5 — sin Python).
set -euo pipefail

HOOK_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
REPO=$(cd "$HOOK_DIR/../../../.." && pwd)
QA="$REPO/SddIA/scripts/qa"
CUMULO_PATH="$REPO/SddIA/core/cumulo.paths.json"
HOOK_DELIVERY_CLOSE_ENV="SDDIA_HOOK_DELIVERY_CLOSE"
BRANCH_PREFIXES=(feat/ fix/ refactor/ hotfix/)
MAIN_GUARD_MSG="Violación de Soberanía: main solo muta mediante el proceso accept-pr (PR merge). Push bloqueado."

# SSOT genoma (pre-commit + gate-evolution); ampliado HU merge-thermodynamics §2.1.
GENOME_PREFIXES=(
  "SddIA/skills/"
  "SddIA/events/"
  "SddIA/process/"
  "SddIA/agents/"
  "SddIA/tools/"
  "SddIA/actions/"
  "SddIA/library/norms/"
  "SddIA/library/codexes/"
  "SddIA/engine/"
  "SddIA/scripts/"
  "SddIA/core/"
  "SddIA/norms/"
  ".SddIA/"
)

project_manifest_path() {
  printf '%s/.SddIA/project.md' "$REPO"
}

# Devuelve "linear" si el manifiesto declara tracker.provider: linear; vacío si no aplica.
manifest_tracker_provider() {
  local manifest="$1"
  [[ -f "$manifest" ]] || return 0
  python3 - "$manifest" <<'PY' || return 0
import re, sys
text = open(sys.argv[1], encoding="utf-8").read()
m = re.search(
    r"^tracker:\s*\n((?:[ \t].*\n)*)",
    text,
    re.MULTILINE,
)
if not m:
    sys.exit(0)
block = m.group(1)
pm = re.search(r"^\s*provider:\s*(\S+)\s*$", block, re.MULTILINE)
if pm:
    print(pm.group(1).strip().strip("\"'"))
PY
}

tracker_provider_is_linear() {
  local provider
  provider=$(manifest_tracker_provider "$(project_manifest_path)" || true)
  [[ "$provider" == "linear" ]]
}

# Rutas docs/todos/{pending,done} según docs_layout del manifiesto (defaults Core-self).
manifest_todos_bucket_prefixes() {
  local manifest="$1"
  python3 - "$manifest" <<'PY' || true
import re, sys
text = open(sys.argv[1], encoding="utf-8", errors="replace").read()
pending = "docs/todos/pending"
done = "docs/todos/done"
m = re.search(r"^docs_layout:\s*\n((?:[ \t].*\n)*)", text, re.MULTILINE)
if m:
    block = m.group(1)
    for key, default in (("todos_pending", pending), ("todos_done", done)):
        km = re.search(rf"^\s*{key}:\s*(\S+)\s*$", block, re.MULTILINE)
        if km:
            if key == "todos_pending":
                pending = km.group(1).strip().strip("\"'")
            else:
                done = km.group(1).strip().strip("\"'")
for p in (pending, done):
    p = p.rstrip("/")
    print(p)
PY
}

path_under_todos_bucket() {
  local path="$1"
  local manifest prefixes prefix
  [[ -n "$path" ]] || return 1
  path="${path//\\//}"
  manifest=$(project_manifest_path)
  while IFS= read -r prefix; do
    [[ -n "$prefix" ]] || continue
    prefix="${prefix%/}"
    if [[ "$path" == "$prefix"/* || "$path" == "$prefix" ]]; then
      return 0
    fi
  done < <(manifest_todos_bucket_prefixes "$manifest")
  return 1
}

staged_added_todos_bucket_paths() {
  local path
  while IFS= read -r path; do
    [[ -n "$path" ]] || continue
    if path_under_todos_bucket "$path"; then
      printf '%s\n' "$path"
    fi
  done < <(git_run diff --cached --name-only --diff-filter=A)
}

linear_todos_intake_blocked_message() {
  cat <<'EOF'
BLOCKED — tracker.provider=linear prohíbe alta de ficheros en docs/todos/{pending,done}/.
Registra el backlog en Linear (forge-pbi / refine-item / linear-tracker-adapter --prefer-native).
EOF
}

path_is_passive() {
  local path="$1"
  [[ -n "$path" ]] || return 1
  path="${path//\\//}"
  if [[ "$path" == docs/* ]]; then
    return 0
  fi
  if [[ "$path" == "README.md" ]]; then
    return 1
  fi
  if [[ "$path" == *.md ]]; then
    if [[ "$path" == SddIA/* || "$path" == .SddIA/* ]]; then
      return 1
    fi
    return 0
  fi
  return 1
}

delta_paths_for_push() {
  local remote_sha="$1"
  local local_sha="$2"
  if [[ -z "$local_sha" ]] || is_delete_push "$local_sha"; then
    return 0
  fi
  if [[ -z "$remote_sha" ]] || [[ "$remote_sha" =~ ^0+$ ]]; then
    if git_run rev-parse --verify --quiet origin/main >/dev/null 2>&1; then
      git_run diff --name-only "origin/main...${local_sha}"
      return 0
    fi
    if git_run rev-parse --verify --quiet main >/dev/null 2>&1; then
      git_run diff --name-only "main...${local_sha}"
      return 0
    fi
  else
    git_run diff --name-only "${remote_sha}..${local_sha}"
    return 0
  fi
  git_run diff --name-only "${local_sha}"
}

delta_paths_vs_main() {
  local local_sha="$1"
  if [[ -z "$local_sha" ]] || is_delete_push "$local_sha"; then
    return 0
  fi
  if git_run rev-parse --verify --quiet origin/main >/dev/null 2>&1; then
    git_run diff --name-only "origin/main...${local_sha}"
    return 0
  fi
  if git_run rev-parse --verify --quiet main >/dev/null 2>&1; then
    git_run diff --name-only "main...${local_sha}"
    return 0
  fi
  return 1
}

delta_class_for_paths() {
  local paths="$1"
  local path
  if [[ -z "${paths//[[:space:]]/}" ]]; then
    printf 'active'
    return 0
  fi
  while IFS= read -r path; do
    [[ -n "$path" ]] || continue
    if ! path_is_passive "$path"; then
      printf 'active'
      return 0
    fi
  done <<< "$paths"
  printf 'passive'
}

staged_paths() {
  git_run diff --cached --name-only --diff-filter=ACMR | while IFS= read -r line; do
    [[ -n "$line" ]] || continue
    line="${line//\\//}"
    printf '%s\n' "$line"
  done
}

staged_touches_genome() {
  local path prefix
  while IFS= read -r path; do
    [[ -n "$path" ]] || continue
    for prefix in "${GENOME_PREFIXES[@]}"; do
      if [[ "$path" == "$prefix"* ]]; then
        return 0
      fi
    done
  done < <(staged_paths)
  return 1
}

# shellcheck source=/dev/null
source "$REPO/SddIA/scripts/common/sddia_shell_lib.sh"
_sddia_augment_operator_path

# Itera compiled_capsules.profiles × native_root (cumulo.paths.json); sin mtime (AUT-214 / AUT-224).
_sddia_qa_candidate_paths() {
  python3 - "$REPO" "$CUMULO_PATH" <<'PY'
import json, os, sys
repo, cumulo = sys.argv[1:3]
try:
    with open(cumulo, encoding="utf-8") as f:
        data = json.load(f)
except OSError:
    data = {}
cc = data.get("compiled_capsules") or {}
native = (cc.get("native_root") or "SddIA/target").strip().strip("/")
profiles = cc.get("profiles") or ["release", "debug"]
if not profiles:
    profiles = ["release", "debug"]
for profile in profiles:
    path = os.path.join(repo, native, profile, "sddia-qa")
    print(path)
PY
}

resolve_sddia_qa() {
  if [[ -n "${SDDIA_QA_BIN:-}" ]] && _sddia_is_native_elf "$SDDIA_QA_BIN"; then
    export SDDIA_QA_BIN
    return 0
  fi
  local candidate
  while IFS= read -r candidate; do
    [[ -n "$candidate" ]] || continue
    if _sddia_is_native_elf "$candidate"; then
      SDDIA_QA_BIN="$candidate"
      export SDDIA_QA_BIN
      return 0
    fi
  done < <(_sddia_qa_candidate_paths)
  echo "SddIA pre-commit: sddia-qa no encontrado (compilar: cd SddIA && cargo build --release -p sddia-qa)" >&2
  return 1
}

skip_hooks() {
  [[ "${SDDIA_SKIP_HOOKS:-}" == "1" ]]
}

in_delivery_close_cycle() {
  [[ "${SDDIA_HOOK_DELIVERY_CLOSE:-}" == "1" ]]
}

# AEL-CA9: el hook corre gate-evolution solo si DCC no va a invocarse (cero ramas nuevas).
pre_push_hook_runs_evolution_gate() {
  local n="${1:-0}"
  [[ "$n" -eq 0 ]]
}

ref_to_branch() {
  local ref="$1"
  ref="${ref#refs/heads/}"
  if [[ "$ref" == "HEAD" ]]; then
    git -C "$REPO" symbolic-ref --short HEAD 2>/dev/null || printf '%s' "$ref"
    return 0
  fi
  printf '%s' "$ref"
}

is_main_ref() {
  [[ "$(ref_to_branch "$1")" == "main" ]]
}

# Espejo de project_binding::main_push_allowed.
# Core (cumulo presente) siempre veta. Cliente trunk_direct no veta.
main_push_veto() {
  local top manifest
  top=$(git rev-parse --show-toplevel 2>/dev/null || printf '%s' "$REPO")
  if [[ -f "$top/SddIA/core/cumulo.paths.json" ]]; then
    return 0
  fi
  manifest="$top/.SddIA/project.md"
  if [[ -f "$manifest" ]] && grep -Eq '^delivery_mode:[[:space:]]*["'\'']?trunk_direct["'\'']?[[:space:]]*$' "$manifest"; then
    return 1
  fi
  return 0
}

branch_slug() {
  local name="$1"
  name="${name#"${name%%[![:space:]]*}"}"
  name="${name%"${name##*[![:space:]]}"}"
  local prefix
  for prefix in "${BRANCH_PREFIXES[@]}"; do
    if [[ "$name" == "$prefix"* ]]; then
      printf '%s' "${name#"$prefix"}"
      return 0
    fi
  done
  if [[ "$name" == */* ]]; then
    printf '%s' "${name#*/}"
    return 0
  fi
  printf '%s' "$name"
}

# MAN-61 Ola 2A: vía preferente = cápsula L2 `sw-cycle-persist` (op resolve_persist_ref).
# Fallback sin binario: existencia en disco por raíces de kind (features|fixes|refactors) + alias singular de refactors.
resolve_persist_ref() {
  local branch_name="$1"
  local slug kind process candidate c bin out alias_kind
  slug=$(branch_slug "$branch_name")
  [[ -n "$slug" ]] || return 0
  process="feature"
  case "$branch_name" in
    fix/*|bugfix/*|bug-fix/*|hotfix/*) process="bug-fix" ;;
    refactor/*) process="refactorization" ;;
    feat/*|feature/*) process="feature" ;;
  esac
  bin="$(_sddia_resolve_sw_cycle_persist_bin "$REPO" 2>/dev/null || true)"
  if [[ -n "$bin" ]]; then
    out=$(printf '%s' "{\"meta\":{\"schemaVersion\":\"2.0\",\"entityKind\":\"tool\",\"entityId\":\"sw-cycle-persist\"},\"request\":{\"op\":\"resolve_persist_ref\",\"kind\":\"$process\",\"slug\":\"$slug\"}}" | "$bin" 2>/dev/null) || true
    candidate=$(printf '%s' "$out" | sed -n 's/.*"persist_ref"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -1)
    if [[ -n "$candidate" && -d "$REPO/$candidate" ]]; then
      printf '%s' "$candidate"
      return 0
    fi
  fi
  for kind in features fixes refactors; do
    candidate="$REPO/docs/$kind/$slug"
    if [[ -d "$candidate" ]]; then
      printf 'docs/%s/%s' "$kind" "$slug"
      return 0
    fi
    # Alias singular solo para refactors (histórico; lectura sin renombrar): kind sin 's' final.
    if [[ "$kind" == refactors ]]; then
      alias_kind="${kind%s}"
      candidate="$REPO/docs/$alias_kind/$slug"
      if [[ -d "$candidate" ]]; then
        printf 'docs/%s/%s' "$alias_kind" "$slug"
        return 0
      fi
    fi
  done
}

_scan_filesystem_presented_for_branch() {
  local target="$1"
  local pending_dir="$REPO/.events/pending"
  [[ -d "$pending_dir" ]] || return 1
  python3 - "$pending_dir" "$target" <<'PY'
import glob
import json
import sys

pending_dir, branch = sys.argv[1], sys.argv[2]
for path in sorted(glob.glob(f"{pending_dir}/*.json")):
    try:
        with open(path, encoding="utf-8") as f:
            data = json.load(f)
    except (OSError, json.JSONDecodeError, ValueError):
        continue
    if data.get("event_type") != "PullRequest_Presented":
        continue
    event_branch = data.get("branch")
    if event_branch is None:
        payload = data.get("payload")
        if isinstance(payload, dict):
            event_branch = payload.get("branch")
    if event_branch == branch:
        sys.exit(0)
sys.exit(1)
PY
}

scan_presented_for_branch() {
  local target="$1"
  if [[ "${SDDIA_EVENT_STORE:-}" == "filesystem" ]]; then
    if _scan_filesystem_presented_for_branch "$target"; then
      return 0
    fi
  fi
  local state
  state=$(_gh_pr_state_for_branch "$target")
  [[ "$state" == "OPEN" || "$state" == "MERGED" ]]
}

_gh_pr_state_for_branch() {
  local branch="$1"
  local state
  state=$(gh pr view "$branch" --json state -q .state 2>/dev/null || true)
  printf '%s' "${state^^}"
}

gh_pr_open_for_branch() {
  [[ "$(_gh_pr_state_for_branch "$1")" == "OPEN" ]]
}

gh_pr_merged_for_branch() {
  [[ "$(_gh_pr_state_for_branch "$1")" == "MERGED" ]]
}

should_skip_pre_push_present() {
  local branch="$1"
  if scan_presented_for_branch "$branch"; then
    return 0
  fi
  local state
  state=$(_gh_pr_state_for_branch "$branch")
  [[ "$state" == "OPEN" || "$state" == "MERGED" ]]
}

git_run() {
  git -C "$REPO" "$@"
}

git_config() {
  local key="$1"
  local default="${2:-}"
  local value
  value=$(git_run config --get "$key" 2>/dev/null || true)
  if [[ -n "$value" ]]; then
    printf '%s' "$value"
  else
    printf '%s' "$default"
  fi
}

_write_ephemeral_json() {
  local prefix="$1"
  local payload="$2"
  local tmp
  tmp=$(mktemp "${TMPDIR:-/tmp}/${prefix}.XXXXXX.json")
  printf '%s' "$payload" > "$tmp"
  printf '%s' "$tmp"
}

invoke_process() {
  local process_name="$1"
  local payload="$2"
  _sddia_resolve_orchestrator "$REPO"
  local tmp err_file rc=0 phase_hint
  tmp=$(_write_ephemeral_json "hook-${process_name}" "$payload")
  err_file=$(mktemp "${TMPDIR:-/tmp}/hook-${process_name}.XXXXXX.stderr")
  export SDDIA_HOOK_DELIVERY_CLOSE=1
  export SDDIA_AGENT_RUNTIME_TIMEOUT_SECS="${SDDIA_AGENT_RUNTIME_TIMEOUT_SECS:-180}"
  hook_timing_record_process "$process_name"
  "$SDDIA_EXECUTE_PROCESS_BIN" --process "$process_name" --inputs-file "$tmp" 2>"$err_file" || rc=$?
  if [[ -s "$err_file" ]]; then
    cat "$err_file" >&2
  fi
  if [[ "$rc" -ne 0 ]]; then
    phase_hint=$(
      python3 - "$err_file" 2>/dev/null <<'PY' || true
import json, re, sys
text = open(sys.argv[1], encoding="utf-8", errors="replace").read()
for line in reversed(text.splitlines()):
    line = line.strip()
    if not line:
        continue
    try:
        obj = json.loads(line)
    except json.JSONDecodeError:
        m = re.search(r'"phase_name"\s*:\s*"([^"]+)"', line)
        if m:
            print(m.group(1))
            break
        continue
    v = obj.get("phase_name")
    if isinstance(v, str) and v.strip():
        print(v.strip())
        sys.exit(0)
    data = obj.get("data") if isinstance(obj.get("data"), dict) else {}
    v = data.get("phase_name")
    if isinstance(v, str) and v.strip():
        print(v.strip())
        sys.exit(0)
PY
    )
    if [[ -n "$phase_hint" ]]; then
      echo "SddIA hook: proceso «${process_name}» falló en fase «${phase_hint}» (exit ${rc})" >&2
    else
      echo "SddIA hook: proceso «${process_name}» falló (exit ${rc})" >&2
    fi
  fi
  rm -f "$tmp" "$err_file"
  return "$rc"
}

# AUT-67: stderr de execute-process con contención de events.redb.
hook_stderr_is_store_lock_contentions() {
  local err_file="$1"
  python3 - "$err_file" <<'PY'
import sys
text = open(sys.argv[1], encoding="utf-8", errors="replace").read()
needles = (
    "StoreError::Locked",
    "Database already open",
    "Cannot acquire lock",
    "STORE_LOCK_CONTENTION",
)
sys.exit(0 if any(n in text for n in needles) else 1)
PY
}

# Local_QA_Requested vía route-domain-event; reintento ante lock (presupuesto del hook).
# Exit 0 ok; 1 fallo de ruta no-lock; 2 STORE_LOCK_CONTENTION agotado.
invoke_local_qa_route_domain_event() {
  local payload="$1"
  local budget_ms="${SDDIA_PREPUSH_STORE_LOCK_RETRY_MS:-15000}"
  local sleep_ms="${SDDIA_PREPUSH_STORE_LOCK_RETRY_SLEEP_MS:-250}"
  local start_ms now_ms rc
  _sddia_resolve_orchestrator "$REPO"
  start_ms=$(hook_timing_now_ms)
  while true; do
    local tmp err_file rc=0
    tmp=$(_write_ephemeral_json "hook-route-domain-event" "$payload")
    err_file=$(mktemp "${TMPDIR:-/tmp}/hook-route-domain-event.XXXXXX.stderr")
    export SDDIA_HOOK_DELIVERY_CLOSE=1
    export SDDIA_AGENT_RUNTIME_TIMEOUT_SECS="${SDDIA_AGENT_RUNTIME_TIMEOUT_SECS:-180}"
    hook_timing_record_process "route-domain-event"
    "$SDDIA_EXECUTE_PROCESS_BIN" --process "route-domain-event" --inputs-file "$tmp" 2>"$err_file" || rc=$?
    if [[ "$rc" -eq 0 ]]; then
      rm -f "$tmp" "$err_file"
      return 0
    fi
    if [[ -s "$err_file" ]]; then
      cat "$err_file" >&2
    fi
    if ! hook_stderr_is_store_lock_contentions "$err_file"; then
      rm -f "$tmp" "$err_file"
      echo "SddIA hook: proceso «route-domain-event» falló (exit ${rc})" >&2
      return 1
    fi
    rm -f "$tmp" "$err_file"
    now_ms=$(hook_timing_now_ms)
    if (( now_ms - start_ms >= budget_ms )); then
      echo "SddIA pre-push: STORE_LOCK_CONTENTION — events.redb no disponible tras ${budget_ms}ms (Local_QA_Requested)" >&2
      return 2
    fi
    python3 -c "import time; time.sleep(${sleep_ms} / 1000.0)"
  done
}

parse_pre_push_stdin() {
  local line local_ref local_sha remote_ref remote_sha
  while IFS= read -r line || [[ -n "$line" ]]; do
    [[ -n "$line" ]] || continue
    read -r local_ref local_sha remote_ref remote_sha <<< "$line"
    [[ -n "$local_ref" ]] || continue
    printf '%s|%s|%s|%s\n' "$local_ref" "$local_sha" "$remote_ref" "$remote_sha"
  done
}

# Argumento: SHA **local** del stdin pre-push. Ceros = delete. SHA remoto cero = ref nueva (no delete).
is_delete_push() {
  [[ "$1" =~ ^0+$ ]]
}

infer_merged_branch() {
  git_run rev-parse --verify HEAD^2 >/dev/null 2>&1 || return 1
  local msg branch
  msg=$(git_run log -1 --pretty=%B 2>/dev/null || true)
  if [[ "$msg" =~ Merge\ branch\ \'([^\']+)\' ]]; then
    printf '%s' "${BASH_REMATCH[1]}"
    return 0
  fi
  branch=$(git_run name-rev --name-only HEAD^2 2>/dev/null || true)
  branch="${branch#remotes/origin/}"
  branch="${branch#remotes/}"
  branch="${branch//\~}"
  branch="${branch//^}"
  [[ -n "$branch" ]] && printf '%s' "$branch"
}

resolve_orchestrator() {
  _sddia_resolve_orchestrator "$REPO"
}

resolve_eda_proofs_dir() {
  local rel=".SddIA/proofs"
  if [[ -f "$CUMULO_PATH" ]]; then
    local parsed
    parsed=$(sed -n 's/.*"proofs"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$CUMULO_PATH" | head -1)
    if [[ -n "$parsed" ]]; then
      rel="${parsed#./}"
    fi
  fi
  printf '%s\n' "$REPO/$rel"
}

hook_timing_now_ms() {
  python3 -c 'import time; print(int(time.time() * 1000))'
}

HOOK_TIMING_START_MS=""
HOOK_TIMING_INVOKED_JSON='[]'
HOOK_TIMING_DELTA_CLASS=""
HOOK_TIMING_ATTESTATION_HIT=""

hook_timing_begin() {
  HOOK_TIMING_START_MS=$(hook_timing_now_ms)
  HOOK_TIMING_INVOKED_JSON='[]'
}

hook_timing_record_process() {
  local name="$1"
  [[ -n "$name" ]] || return 0
  HOOK_TIMING_INVOKED_JSON=$(
    python3 -c 'import json,sys; a=json.loads(sys.argv[1]); a.append(sys.argv[2]); print(json.dumps(a))' \
      "$HOOK_TIMING_INVOKED_JSON" "$name"
  )
}

qa_attestation_path() {
  local branch="$1"
  local slug proofs
  slug=$(branch_slug "$branch")
  proofs=$(resolve_eda_proofs_dir)
  printf '%s/qa-attestations/%s.json' "$proofs" "$slug"
}

# Fail-closed: stdout no; return 0 si el atajo pre-push es válido (R-2, R-5).
read_qa_attestation_hit() {
  local branch="$1" local_sha="$2" delta_class="$3"
  HOOK_TIMING_ATTESTATION_HIT="false"
  local path tree
  path=$(qa_attestation_path "$branch")
  [[ -f "$path" ]] || return 1
  tree=$(git_run rev-parse --verify "${local_sha}^{tree}" 2>/dev/null) || return 1
  if python3 -c 'import json,sys,datetime; path,tree,delta=sys.argv[1],sys.argv[2],sys.argv[3] or None
doc=json.load(open(path))
if doc.get("schema")!="qa-attestation/1.0": raise SystemExit(1)
if doc.get("verdict")!="aprobado": raise SystemExit(1)
if doc.get("tree_sha")!=tree: raise SystemExit(1)
issued=doc.get("issued_at"); ttl=int(doc.get("ttl_secs",86400))
if not issued: raise SystemExit(1)
dt=datetime.datetime.fromisoformat(issued.replace("Z","+00:00"))
age=(datetime.datetime.now(datetime.timezone.utc)-dt).total_seconds()
if age>ttl: raise SystemExit(1)
prof=doc.get("qa_profile","full")
if prof=="docs-only" and delta=="active": raise SystemExit(1)
if prof not in ("full","docs-only"): raise SystemExit(1)
' "$path" "$tree" "$delta_class"; then
    HOOK_TIMING_ATTESTATION_HIT="true"
    return 0
  fi
  return 1
}

append_hook_timing_jsonl() {
  local hook_name="$1"
  local branch="$2"
  local total_ms="$3"
  local invoked_json="${4:-[]}"
  local proofs dir line recorded_at att_hit
  proofs=$(resolve_eda_proofs_dir)
  dir="$proofs/hook-timings"
  mkdir -p "$dir"
  recorded_at=$(date -u +"%Y-%m-%dT%H:%M:%SZ" 2>/dev/null || python3 -c 'from datetime import datetime,timezone; print(datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"))')
  att_hit="${HOOK_TIMING_ATTESTATION_HIT:-}"
  if [[ -z "$att_hit" ]]; then
    att_hit=null
  else
    att_hit=$(
      python3 -c 'import json,sys; v=sys.argv[1]; print(json.dumps(v=="true"))' "$att_hit"
    )
  fi
  line=$(
    python3 -c 'import json,sys; dc=sys.argv[6] if len(sys.argv)>6 and sys.argv[6] else None; ah=json.loads(sys.argv[7]) if sys.argv[7] not in ("","null") else None; print(json.dumps({"hook":sys.argv[1],"branch":sys.argv[2],"total_ms":int(sys.argv[3]),"invoked_processes":json.loads(sys.argv[4]),"delta_class":dc,"attestation_hit":ah,"recorded_at":sys.argv[5]}, separators=(",",":")))' \
      "$hook_name" "$branch" "$total_ms" "$invoked_json" "$recorded_at" "${HOOK_TIMING_DELTA_CLASS:-}" "$att_hit"
  )
  printf '%s\n' "$line" >> "$dir/hook-timings.jsonl"
}

hook_timing_flush() {
  local hook_name="$1"
  local branch="${2:-}"
  local end_ms total_ms
  [[ -n "${HOOK_TIMING_START_MS:-}" ]] || return 0
  end_ms=$(hook_timing_now_ms)
  total_ms=$((end_ms - HOOK_TIMING_START_MS))
  if [[ -z "$branch" ]]; then
    branch=$(git_run symbolic-ref --short HEAD 2>/dev/null || printf '_unknown')
  fi
  append_hook_timing_jsonl "$hook_name" "$branch" "$total_ms" "$HOOK_TIMING_INVOKED_JSON"
  HOOK_TIMING_START_MS=""
  HOOK_TIMING_INVOKED_JSON='[]'
}
