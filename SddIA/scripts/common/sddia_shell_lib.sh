#!/usr/bin/env bash
# Resuelve SDDIA_EXECUTE_PROCESS_BIN (SSOT orquestador nativo).
set -euo pipefail

_sddia_is_native_elf() {
  local candidate="$1"
  local mime
  [[ -x "$candidate" ]] || return 1
  mime="$(file -Lb --mime-type "$candidate" 2>/dev/null || true)"
  [[ "$mime" == "application/x-executable" || "$mime" == "application/x-pie-executable" ]]
}

_sddia_elf_mtime() {
  stat -c %Y "$1" 2>/dev/null || stat -f %m "$1" 2>/dev/null
}

# F-DEP-09: pin de forja no aplica a ignición/CLI de otra raíz.
_sddia_discard_foreign_orchestrator_pin() {
  local repo_root="$1"
  [[ -n "${SDDIA_EXECUTE_PROCESS_BIN:-}" ]] || return 0
  local pin_dir pin_base abs_pin abs_root
  pin_dir="$(dirname "$SDDIA_EXECUTE_PROCESS_BIN")"
  pin_base="$(basename "$SDDIA_EXECUTE_PROCESS_BIN")"
  if ! cd "$pin_dir" 2>/dev/null; then
    echo "[CONFIG] SDDIA_EXECUTE_PROCESS_BIN pin_dir inexistente (${pin_dir}); ignorado (F-DEP-09)" >&2
    unset SDDIA_EXECUTE_PROCESS_BIN
    return 0
  fi
  abs_pin="$(pwd)/$pin_base"
  cd - >/dev/null 2>&1 || true
  abs_root="$(cd "$repo_root" && pwd)"
  if [[ "$abs_pin" != "$abs_root"/* ]]; then
    echo "[CONFIG] SDDIA_EXECUTE_PROCESS_BIN fuera de ${abs_root}; ignorado (F-DEP-09)" >&2
    unset SDDIA_EXECUTE_PROCESS_BIN
  fi
}

_sddia_resolve_orchestrator() {
  local repo_root="$1"
  if [[ -n "${SDDIA_EXECUTE_PROCESS_BIN:-}" ]]; then
    SDDIA_EXECUTE_PROCESS_BIN="$(cd "$(dirname "$SDDIA_EXECUTE_PROCESS_BIN")" && pwd)/$(basename "$SDDIA_EXECUTE_PROCESS_BIN")"
    if ! _sddia_is_native_elf "$SDDIA_EXECUTE_PROCESS_BIN"; then
      echo "[ERROR] SDDIA_EXECUTE_PROCESS_BIN no es un binario ELF nativo ejecutable: $SDDIA_EXECUTE_PROCESS_BIN" >&2
      return 1
    fi
    export SDDIA_EXECUTE_PROCESS_BIN
    return 0
  fi
  local debug_bin release_bin
  debug_bin="$repo_root/SddIA/target/debug/execute-process"
  release_bin="$repo_root/SddIA/target/release/execute-process"
  local d_ok=0 r_ok=0
  if _sddia_is_native_elf "$debug_bin"; then d_ok=1; fi
  if _sddia_is_native_elf "$release_bin"; then r_ok=1; fi
  # AUT-183 / D2: con gate stale inactivo y ambos ELF nativos → preferir release (lanzador canónico).
  # F-DEP-07 (mtime): solo cuando SDDIA_ALLOW_STALE_RUNTIME ∈ {1,true,yes,on} (lab).
  if [[ "$d_ok" -eq 1 && "$r_ok" -eq 1 ]]; then
    local allow_stale=0
    case "$(printf '%s' "${SDDIA_ALLOW_STALE_RUNTIME:-}" | tr '[:upper:]' '[:lower:]')" in
      1|true|yes|on) allow_stale=1 ;;
    esac
    if [[ "$allow_stale" -eq 0 ]]; then
      SDDIA_EXECUTE_PROCESS_BIN="$release_bin"
    else
      local dm rm_
      dm="$(_sddia_elf_mtime "$debug_bin")"
      rm_="$(_sddia_elf_mtime "$release_bin")"
      if [[ -n "$dm" && -n "$rm_" && "$dm" -gt "$rm_" ]]; then
        SDDIA_EXECUTE_PROCESS_BIN="$debug_bin"
      else
        SDDIA_EXECUTE_PROCESS_BIN="$release_bin"
      fi
    fi
    export SDDIA_EXECUTE_PROCESS_BIN
    return 0
  fi
  if [[ "$d_ok" -eq 1 ]]; then
    SDDIA_EXECUTE_PROCESS_BIN="$debug_bin"
    export SDDIA_EXECUTE_PROCESS_BIN
    return 0
  fi
  if [[ "$r_ok" -eq 1 ]]; then
    SDDIA_EXECUTE_PROCESS_BIN="$release_bin"
    export SDDIA_EXECUTE_PROCESS_BIN
    return 0
  fi
  echo "[ERROR] binario execute-process no encontrado. Compilar: cd SddIA && cargo build -p execute-process" >&2
  return 1
}

# AUT-341: pin de sddia-invoke fuera de la raíz de instancia se descarta.
_sddia_discard_foreign_invoke_pin() {
  local repo_root="$1"
  [[ -n "${SDDIA_INVOKE_BIN:-}" ]] || return 0
  local pin_dir pin_base abs_pin abs_root
  pin_dir="$(dirname "$SDDIA_INVOKE_BIN")"
  pin_base="$(basename "$SDDIA_INVOKE_BIN")"
  if ! cd "$pin_dir" 2>/dev/null; then
    echo "[CONFIG] SDDIA_INVOKE_BIN pin_dir inexistente (${pin_dir}); ignorado" >&2
    unset SDDIA_INVOKE_BIN
    return 0
  fi
  abs_pin="$(pwd)/$pin_base"
  cd - >/dev/null 2>&1 || true
  abs_root="$(cd "$repo_root" && pwd)"
  if [[ "$abs_pin" != "$abs_root"/* ]]; then
    echo "[CONFIG] SDDIA_INVOKE_BIN fuera de ${abs_root}; ignorado" >&2
    unset SDDIA_INVOKE_BIN
  fi
}

# AUT-341: misma política release/debug + SDDIA_ALLOW_STALE_RUNTIME que el orquestador.
_sddia_resolve_invoke() {
  local repo_root="$1"
  if [[ -n "${SDDIA_INVOKE_BIN:-}" ]]; then
    SDDIA_INVOKE_BIN="$(cd "$(dirname "$SDDIA_INVOKE_BIN")" && pwd)/$(basename "$SDDIA_INVOKE_BIN")"
    if ! _sddia_is_native_elf "$SDDIA_INVOKE_BIN"; then
      echo "[ERROR] SDDIA_INVOKE_BIN no es un binario ELF nativo ejecutable: $SDDIA_INVOKE_BIN" >&2
      return 1
    fi
    export SDDIA_INVOKE_BIN
    return 0
  fi
  local debug_bin release_bin
  debug_bin="$repo_root/SddIA/target/debug/sddia-invoke"
  release_bin="$repo_root/SddIA/target/release/sddia-invoke"
  local d_ok=0 r_ok=0
  if _sddia_is_native_elf "$debug_bin"; then d_ok=1; fi
  if _sddia_is_native_elf "$release_bin"; then r_ok=1; fi
  if [[ "$d_ok" -eq 1 && "$r_ok" -eq 1 ]]; then
    local allow_stale=0
    case "$(printf '%s' "${SDDIA_ALLOW_STALE_RUNTIME:-}" | tr '[:upper:]' '[:lower:]')" in
      1|true|yes|on) allow_stale=1 ;;
    esac
    if [[ "$allow_stale" -eq 0 ]]; then
      SDDIA_INVOKE_BIN="$release_bin"
    else
      local dm rm_
      dm="$(_sddia_elf_mtime "$debug_bin")"
      rm_="$(_sddia_elf_mtime "$release_bin")"
      if [[ -n "$dm" && -n "$rm_" && "$dm" -gt "$rm_" ]]; then
        SDDIA_INVOKE_BIN="$debug_bin"
      else
        SDDIA_INVOKE_BIN="$release_bin"
      fi
    fi
    export SDDIA_INVOKE_BIN
    return 0
  fi
  if [[ "$d_ok" -eq 1 ]]; then
    SDDIA_INVOKE_BIN="$debug_bin"
    export SDDIA_INVOKE_BIN
    return 0
  fi
  if [[ "$r_ok" -eq 1 ]]; then
    SDDIA_INVOKE_BIN="$release_bin"
    export SDDIA_INVOKE_BIN
    return 0
  fi
  echo "[ERROR] binario sddia-invoke no encontrado. Compilar: cd SddIA && cargo build -p sddia-invoke" >&2
  return 1
}

# AUT-341: flags de orquestación ganan; si no, --skill|--tool|--action|--nft → invoke.
_sddia_cli_wants_invoke() {
  local arg wants_invoke=0 wants_orch=0
  for arg in "$@"; do
    case "$arg" in
      --process|--process=*|--forge|--emit-shell-env|--parse-frontmatter)
        wants_orch=1
        ;;
      --skill|--skill=*|--tool|--tool=*|--action|--action=*|--nft|--nft=*)
        wants_invoke=1
        ;;
    esac
  done
  if [[ "$wants_orch" -eq 1 ]]; then
    return 1
  fi
  if [[ "$wants_invoke" -eq 1 ]]; then
    return 0
  fi
  return 1
}

# GitHub Desktop / GUI git: PATH mínimo (/usr/bin:/bin). wasmtime vive en ~/.wasmtime/bin.
_sddia_augment_operator_path() {
  local extra
  local dirs=()
  if [[ -n "${HOME:-}" ]]; then
    dirs+=("$HOME/.wasmtime/bin" "$HOME/.cargo/bin" "$HOME/.local/bin")
  fi
  dirs+=("/usr/local/bin")
  for extra in "${dirs[@]}"; do
    [[ -d "$extra" ]] || continue
    case ":${PATH:-}:" in
      *":$extra:"*) continue ;;
    esac
    PATH="$extra${PATH:+:$PATH}"
  done
  export PATH
}

# MAN-62 Ola 2B: proyección canónica PersistKind (plural) sin literales de resolución en callers.
# process ∈ feature|bug-fix|refactorization → imprime docs/<kind-plural>
_sddia_persist_kind_root() {
  local process="${1:-feature}"
  local plural
  case "$process" in
    bug-fix|fix|bugfix) plural="fixes" ;;
    refactorization|refactor) plural="refactors" ;;
    feature|*) plural="features" ;;
  esac
  printf 'docs/%s' "$plural"
}

# AUT-324: ELF canónico sw-cycle-persist (compiled_capsules.native_root × profiles; sin alias sw-cycle-persist-capsule).
_sddia_sw_cycle_persist_candidate_paths() {
  local repo_root="${1:?}"
  local cumulo="${2:-$repo_root/SddIA/core/cumulo.paths.json}"
  python3 - "$repo_root" "$cumulo" <<'PY'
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
    path = os.path.join(repo, native, profile, "sw-cycle-persist")
    print(path)
PY
}

_sddia_resolve_sw_cycle_persist_bin() {
  local repo_root="${1:?}"
  local candidate bin=""
  while IFS= read -r candidate; do
    [[ -n "$candidate" ]] || continue
    if _sddia_is_native_elf "$candidate"; then
      bin="$candidate"
      break
    fi
  done < <(_sddia_sw_cycle_persist_candidate_paths "$repo_root")
  if [[ -n "$bin" ]]; then
    printf '%s' "$bin"
    return 0
  fi
  return 1
}

# persist_ref canónico: preferente cápsula sw-cycle-persist (op resolve_persist_ref); fallback proyección plural.
# Args: process slug [repo_root]. Sin disco existente → proyección del process pedido.
_sddia_resolve_persist_ref() {
  local process="${1:-feature}"
  local slug="${2:-}"
  local repo_root="${3:-}"
  local bin="" out candidate kind alias_kind root_proc
  [[ -n "$slug" ]] || return 1
  if [[ -z "$repo_root" ]]; then
    repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
  fi
  bin="$(_sddia_resolve_sw_cycle_persist_bin "$repo_root" 2>/dev/null || true)"
  if [[ -n "$bin" ]]; then
    out=$(printf '%s' "{\"meta\":{\"schemaVersion\":\"2.0\",\"entityKind\":\"tool\",\"entityId\":\"sw-cycle-persist\"},\"request\":{\"op\":\"resolve_persist_ref\",\"kind\":\"$process\",\"slug\":\"$slug\"}}" | "$bin" 2>/dev/null) || true
    candidate=$(printf '%s' "$out" | sed -n 's/.*"persist_ref"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -1)
    if [[ -n "$candidate" ]]; then
      printf '%s' "$candidate"
      return 0
    fi
  fi
  for kind in features fixes refactors; do
    case "$kind" in
      features) root_proc=feature ;;
      fixes) root_proc=bug-fix ;;
      refactors) root_proc=refactorization ;;
    esac
    candidate="$(_sddia_persist_kind_root "$root_proc")/$slug"
    if [[ -d "$repo_root/$candidate" ]]; then
      printf '%s' "$candidate"
      return 0
    fi
    # Alias singular solo refactors (lectura histórica).
    if [[ "$kind" == refactors ]]; then
      alias_kind="${kind%s}"
      candidate="docs/${alias_kind}/${slug}"
      if [[ -d "$repo_root/$candidate" ]]; then
        printf '%s' "$candidate"
        return 0
      fi
    fi
  done
  printf '%s/%s' "$(_sddia_persist_kind_root "$process")" "$slug"
}

# lance-encoding (LanceDB) exige protoc en PATH. Sin él cargo --release aborta y puede dejar el ELF a medias.
_sddia_require_protoc() {
  _sddia_augment_operator_path
  if command -v protoc >/dev/null 2>&1; then
    export PROTOC="$(command -v protoc)"
    return 0
  fi
  echo "[ERROR] protoc ausente (dependencia lance-encoding / LanceDB). Instalar: sudo apt-get install -y protobuf-compiler" >&2
  echo "[ERROR] Alternativa: binario protoc en ~/.local/bin (PATH). Spec ciclo: $(_sddia_persist_kind_root feature)/lancedb-real-vector-memory/spec.md (PersistKind::Feature)" >&2
  return 1
}

# Entrecomilla un valor para escritura segura en ficheros .env (KA-ENV-4 / AUT-120).
_sddia_quote_dotenv_value() {
  local v="${1-}"
  v="${v//\\/\\\\}"
  v="${v//\"/\\\"}"
  printf '"%s"' "$v"
}

# Escribe o sustituye KEY= en un fichero dotenv usando comillas seguras.
_sddia_write_dotenv_kv() {
  local file="$1" key="$2" value="$3"
  local quoted
  quoted="$(_sddia_quote_dotenv_value "$value")"
  if [[ ! -f "$file" ]]; then
    printf '%s=%s\n' "$key" "$quoted" >>"$file"
    return 0
  fi
  if grep -qE "^[[:space:]]*${key}[[:space:]]*=" "$file"; then
    local tmp
    tmp="$(mktemp)"
    sed -E "s|^[[:space:]]*${key}[[:space:]]*=.*|${key}=${quoted}|" "$file" >"$tmp"
    mv "$tmp" "$file"
  else
    printf '%s=%s\n' "$key" "$quoted" >>"$file"
  fi
}

# Carga jerarquía .dev/.env → .SddIA/.dev/.env sin `source` ni `eval` (AUT-120).
_sddia_load_vault() {
  local repo_root="$1"
  local global="$repo_root/.dev/.env"
  local local_env="$repo_root/.SddIA/.dev/.env"
  if [[ -f "$global" && -f "$local_env" ]]; then
    echo "[CONFIG] Jerarquía detectada: Aplicando SddIA/.dev/.env sobre .dev/.env" >&2
  fi
  local file line key value
  for file in "$global" "$local_env"; do
    [[ -f "$file" ]] || continue
    while IFS= read -r line || [[ -n "$line" ]]; do
      line="${line%%#*}"
      line="${line#"${line%%[![:space:]]*}"}"
      line="${line%"${line##*[![:space:]]}"}"
      [[ -z "$line" ]] && continue
      if [[ "$line" == export\ * ]]; then
        line="${line#export }"
      fi
      if [[ "$line" != *"="* ]]; then
        echo "[ERROR] línea dotenv inválida en $file: $line" >&2
        return 1
      fi
      key="${line%%=*}"
      value="${line#*=}"
      value="${value#"${value%%[![:space:]]*}"}"
      value="${value%"${value##*[![:space:]]}"}"
      if [[ "$value" == \"*\" && "$value" == *\" ]]; then
        value="${value:1:${#value}-2}"
      elif [[ "$value" == \'*\' && "$value" == *\' ]]; then
        value="${value:1:${#value}-2}"
      fi
      if [[ "$key" == SDDIA_LAB_SIMULATE_IOTA || "$key" == SDDIA_IOTA_TIMEOUT_SECONDS ]]; then
        export "$key=$value"
      elif [[ -z "${!key+x}" ]]; then
        export "$key=$value"
      fi
    done < "$file"
  done
}

# F-DEP-10: raíz de instancia, no ubicación del wrapper.
# Jerarquía: SDDIA_INSTANCE_ROOT (absoluto existente) → cwd con .SddIA → fallback lab (SCRIPT_DIR).
_sddia_is_instance_root() {
  local d="$1"
  [[ -n "$d" && -d "$d/.SddIA" ]]
}

_sddia_resolve_instance_root() {
  local fallback="$1"
  local cand
  if [[ -n "${SDDIA_INSTANCE_ROOT:-}" && "${SDDIA_INSTANCE_ROOT}" == /* && -d "${SDDIA_INSTANCE_ROOT}" ]]; then
    (cd "${SDDIA_INSTANCE_ROOT}" && pwd)
    return 0
  fi
  cand="${PWD}"
  if _sddia_is_instance_root "$cand"; then
    (cd "$cand" && pwd)
    return 0
  fi
  printf '%s\n' "$fallback"
}

_sddia_lock_pid_from_file() {
  local lock_file="$1"
  if [[ ! -f "$lock_file" ]]; then
    return 0
  fi
  sed -n 's/.*"pid"[[:space:]]*:[[:space:]]*\([0-9][0-9]*\).*/\1/p' "$lock_file" | head -1
}

# F-CEN-PKILL: parada = PID del lock de esa raíz. Cero pkill -x.
_sddia_stop_lock_pid() {
  local lock_file="$1"
  local pid
  pid="$(_sddia_lock_pid_from_file "$lock_file")"
  if [[ -n "${pid:-}" ]] && kill -0 "$pid" 2>/dev/null; then
    kill "$pid" 2>/dev/null || true
    sleep 1
    if kill -0 "$pid" 2>/dev/null; then
      kill -9 "$pid" 2>/dev/null || true
      sleep 1
    fi
  fi
  pid="$(_sddia_lock_pid_from_file "$lock_file")"
  if [[ -z "${pid:-}" ]] || ! kill -0 "$pid" 2>/dev/null; then
    rm -f "$lock_file"
  fi
}

# Crate nativo del centinela (catálogo daemons/ o interfaces/ p.ej. kalma2-bridge).
_sddia_daemon_crate_dir() {
  local repo_root="$1"
  local daemon="$2"
  local d
  for d in \
    "$repo_root/SddIA/daemons/${daemon}" \
    "$repo_root/SddIA/interfaces/${daemon}" \
    "$repo_root/SddIA/${daemon}"; do
    if [[ -f "$d/Cargo.toml" ]]; then
      printf '%s\n' "$d"
      return 0
    fi
  done
  return 1
}

# Máximo mtime de Cargo.toml + *.rs (excluye target/).
_sddia_daemon_source_mtime() {
  local crate_dir="$1"
  local f t newest=0
  while IFS= read -r -d '' f; do
    t="$(_sddia_elf_mtime "$f")"
    if [[ -n "${t:-}" && "$t" -gt "$newest" ]]; then
      newest="$t"
    fi
  done < <(find "$crate_dir" \( -path '*/target/*' -prune \) -o \( \( -name Cargo.toml -o -name '*.rs' \) -type f -print0 \) 2>/dev/null)
  if [[ "$newest" -gt 0 ]]; then
    printf '%s\n' "$newest"
    return 0
  fi
  return 1
}

_sddia_daemon_elf_fresh_vs_source() {
  local elf="$1"
  local crate_dir="$2"
  local em sm
  em="$(_sddia_elf_mtime "$elf")"
  sm="$(_sddia_daemon_source_mtime "$crate_dir")" || return 1
  [[ -n "${em:-}" && -n "${sm:-}" && "$em" -ge "$sm" ]]
}

# Bundle consumer: MANIFEST.json del empaquetado; ELF en target/ es SSOT (sin aduana mtime↔fuente).
_sddia_instance_is_hermetic_bundle() {
  local repo_root="$1"
  [[ -f "$repo_root/MANIFEST.json" ]]
}

# Release luego debug. MIME ELF + mtime ≥ fuente del crate. Fósil ⇒ no exec.
_sddia_resolve_daemon_binary() {
  local repo_root="$1"
  local daemon="$2"
  local crate_dir candidate stale=0
  if _sddia_instance_is_hermetic_bundle "$repo_root"; then
    for candidate in \
      "$repo_root/SddIA/target/release/${daemon}" \
      "$repo_root/SddIA/target/debug/${daemon}"; do
      if _sddia_is_native_elf "$candidate"; then
        printf '%s\n' "$candidate"
        return 0
      fi
    done
    echo "[ERROR] Binario no encontrado para ${daemon} en bundle hermético bajo SddIA/target/{release|debug}/" >&2
    return 1
  fi
  if ! crate_dir="$(_sddia_daemon_crate_dir "$repo_root" "$daemon")"; then
    echo "[ERROR] Crate de ${daemon} no encontrado (SddIA/daemons|interfaces/${daemon})." >&2
    return 1
  fi
  for candidate in \
    "$repo_root/SddIA/target/release/${daemon}" \
    "$repo_root/SddIA/target/debug/${daemon}"; do
    if ! _sddia_is_native_elf "$candidate"; then
      continue
    fi
    if ! _sddia_daemon_elf_fresh_vs_source "$candidate" "$crate_dir"; then
      echo "[ERROR] ${daemon}: ELF fósil (mtime < fuente) ${candidate}. Compilar: cd SddIA && cargo build -p ${daemon}" >&2
      stale=1
      continue
    fi
    printf '%s\n' "$candidate"
    return 0
  done
  if [[ "$stale" -eq 1 ]]; then
    echo "[ERROR] Binario de ${daemon} desalineado con la fuente. Compilar: cd SddIA && cargo build -p ${daemon}" >&2
    return 1
  fi
  echo "[ERROR] Binario no encontrado para ${daemon} bajo SddIA/target/{release|debug}/" >&2
  return 1
}
