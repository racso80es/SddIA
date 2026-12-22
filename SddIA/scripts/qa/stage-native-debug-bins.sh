#!/usr/bin/env bash
# Copia a un directorio plano los binarios debug que verify-compiled-capsules exige.
# Misma exploración: un nivel bajo engine/skills/tools/daemons/interfaces,
# crate con src/main.rs, nombre ELF = [[bin]] name (fallback [package] name) — AUT-324.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
SRC="$ROOT/SddIA/target/debug"
DEST="$ROOT/SddIA/target/native-debug-bins"

package_name() {
  awk '
    /^\[/ {
      if ($0 == "[package]") { in_pkg = 1 } else { in_pkg = 0 }
      next
    }
    in_pkg && /^name[[:space:]]*=/ {
      line = $0
      sub(/^name[[:space:]]*=[[:space:]]*/, "", line)
      gsub(/"/, "", line)
      gsub(/\047/, "", line)
      sub(/[[:space:]].*/, "", line)
      print line
      exit
    }
  ' "$1"
}

# Resuelve slug ELF: [[bin]] name (prefer path src/main.rs) o [package] name.
bin_name_from_cargo() {
  local cargo="$1"
  local resolved=""
  resolved="$(awk '
    function flush() {
      if (bname == "") return
      if (first == "") first = bname
      if (bpath == "") bpath = "src/main.rs"
      if (bpath == "src/main.rs" && main == "") main = bname
      bname = ""
      bpath = ""
    }
    /^\[\[bin\]\]/ { flush(); in_bin = 1; next }
    /^\[/ { if (in_bin) flush(); in_bin = 0; next }
    in_bin && /^name[[:space:]]*=/ {
      line = $0
      sub(/^name[[:space:]]*=[[:space:]]*/, "", line)
      gsub(/"/, "", line)
      gsub(/\047/, "", line)
      sub(/[[:space:]].*/, "", line)
      bname = line
      next
    }
    in_bin && /^path[[:space:]]*=/ {
      line = $0
      sub(/^path[[:space:]]*=[[:space:]]*/, "", line)
      gsub(/"/, "", line)
      gsub(/\047/, "", line)
      sub(/[[:space:]].*/, "", line)
      bpath = line
      next
    }
    END { flush(); if (main != "") print main; else if (first != "") print first }
  ' "$cargo" || true)"
  if [[ -n "$resolved" ]]; then
    printf '%s' "$resolved"
    return 0
  fi
  package_name "$cargo"
}

list_expected_bin_names() {
  for root_rel in SddIA/engine SddIA/skills SddIA/tools SddIA/daemons SddIA/interfaces; do
    dir="$ROOT/$root_rel"
    [[ -d "$dir" ]] || continue
    for crate in "$dir"/*; do
      [[ -d "$crate" ]] || continue
      [[ -f "$crate/src/main.rs" && -f "$crate/Cargo.toml" ]] || continue
      name="$(bin_name_from_cargo "$crate/Cargo.toml")"
      [[ -n "$name" ]] && printf '%s\n' "$name"
    done
  done | LC_ALL=C sort -u
}

case "${1:-}" in
  --list-names | --check-only)
    list_expected_bin_names
    exit 0
    ;;
esac

rm -rf "$DEST"
mkdir -p "$DEST"

found=0
missing=0
while IFS= read -r name; do
  [[ -n "$name" ]] || continue
  bin="$SRC/$name"
  if [[ -f "$bin" ]]; then
    cp -a "$bin" "$DEST/$name"
    found=$((found + 1))
  else
    echo "[stage-native-debug-bins] ausente: $name" >&2
    missing=$((missing + 1))
  fi
done < <(list_expected_bin_names)

if [[ "$missing" -ne 0 || "$found" -eq 0 ]]; then
  echo "[stage-native-debug-bins] FAIL — copiados=$found ausentes=$missing" >&2
  exit 1
fi
for req in execute-process sddia-qa; do
  if [[ ! -f "$DEST/$req" ]]; then
    echo "[stage-native-debug-bins] FAIL — obligatorio ausente: $req" >&2
    exit 1
  fi
done
echo "[stage-native-debug-bins] OK — $found binarios"