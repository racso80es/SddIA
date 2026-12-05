#!/usr/bin/env bash
# AUT-178 T5: hermético — PR OPEN + delta passive + atestación + digest ok ⇒ no reseal / HEAD intacto.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
fail() { echo "FAIL: $*" >&2; exit 1; }

tmpdir=$(mktemp -d)
trap 'rm -rf "$tmpdir"' EXIT

mkdir -p "$tmpdir/SddIA/scripts/qa/git-hooks"
mkdir -p "$tmpdir/SddIA/scripts/common"
mkdir -p "$tmpdir/SddIA/core"
mkdir -p "$tmpdir/SddIA/target/release"
mkdir -p "$tmpdir/docs/fixes/aut-178-lab"
mkdir -p "$tmpdir/.SddIA/proofs/qa-attestations"

cp "$ROOT/SddIA/scripts/qa/git-hooks/hook_common.sh" "$tmpdir/SddIA/scripts/qa/git-hooks/"
cp "$ROOT/SddIA/scripts/common/sddia_shell_lib.sh" "$tmpdir/SddIA/scripts/common/"
# Librería del gate sin main() (evita ejecución al source).
sed -n '1,/^main() {/p' "$ROOT/SddIA/scripts/qa/git-hooks/pre_push_gate.sh" \
  | sed '$d' > "$tmpdir/SddIA/scripts/qa/git-hooks/pre_push_gate_lib.sh"
printf '%s\n' '{"eda_bus":{"pending":"pending"},"proofs":".SddIA/proofs"}' > "$tmpdir/SddIA/core/cumulo.paths.json"

work="$tmpdir/work"
bare="$tmpdir/remote.git"
git init -q --bare "$bare"
git clone -q "$bare" "$work"
git -C "$work" config user.email "aut178@test"
git -C "$work" config user.name "aut178"
mkdir -p "$work/docs/fixes/aut-178-lab"
cat > "$work/docs/fixes/aut-178-lab/validacion.md" <<'MD'
---
global: APTO
pr_presented_event_id: 11111111-1111-4111-8111-111111111111
---

# ok
MD
echo "doc" > "$work/docs/fixes/aut-178-lab/note.md"
git -C "$work" add .
git -C "$work" commit -qm "base docs"
git -C "$work" branch -M main
git -C "$work" push -q origin main
git -C "$work" checkout -qb fix/aut-178-lab
echo "delta" >> "$work/docs/fixes/aut-178-lab/note.md"
git -C "$work" add docs/fixes/aut-178-lab/note.md
git -C "$work" commit -qm "passive delta"
local_sha=$(git -C "$work" rev-parse HEAD)
tree=$(git -C "$work" rev-parse "${local_sha}^{tree}")
remote_sha=$(git -C "$work" rev-parse origin/main)

mock_qa="$tmpdir/mock-sddia-qa"
cat > "$mock_qa" <<'MOCK'
#!/usr/bin/env bash
set -euo pipefail
cmd="${1:-}"
shift || true
case "$cmd" in
  verify-diff-digest)
    echo '{"ok":true,"errors":[]}'
    exit 0
    ;;
  reseal-diff-validacion)
    echo "FAIL: reseal no debe invocarse cuando digest ok" >&2
    exit 99
    ;;
  *)
    echo "unexpected sddia-qa cmd: $cmd" >&2
    exit 1
    ;;
esac
MOCK
chmod +x "$mock_qa"

mkdir -p "$tmpdir/bin"
cat > "$tmpdir/bin/gh" <<'GH'
#!/usr/bin/env bash
if [[ "${1:-}" == "pr" && "${2:-}" == "view" ]]; then
  printf '%s' '{"state":"OPEN"}'
  exit 0
fi
exit 1
GH
chmod +x "$tmpdir/bin/gh"
export PATH="$tmpdir/bin:$PATH"

issued=$(date -u +"%Y-%m-%dT%H:%M:%SZ")
python3 -c 'import json,sys; print(json.dumps({"schema":"qa-attestation/1.0","branch":sys.argv[1],"head_sha":sys.argv[2],"tree_sha":sys.argv[3],"verdict":"aprobado","qa_profile":"docs-only","issued_at":sys.argv[4],"ttl_secs":86400,"correlation_id":"c","execution_id":"e-aut178"}))' \
  "fix/aut-178-lab" "$local_sha" "$tree" "$issued" \
  > "$tmpdir/.SddIA/proofs/qa-attestations/aut-178-lab.json"

# shellcheck source=/dev/null
source "$tmpdir/SddIA/scripts/qa/git-hooks/pre_push_gate_lib.sh"

# REPO del hook apunta a tmpdir (layout SddIA/); git_run debe usar el worktree.
git_run() { git -C "$work" "$@"; }
resolve_sddia_qa() { export SDDIA_QA_BIN="$mock_qa"; return 0; }
resolve_persist_ref() { printf '%s' "docs/fixes/aut-178-lab"; }
export SDDIA_QA_BIN="$mock_qa"

head_before=$(git -C "$work" rev-parse HEAD)
set +e
handle_pre_push_pr_open "fix/aut-178-lab" "$local_sha" "$remote_sha"
rc=$?
set -e
[[ "$rc" -eq 0 ]] || fail "handle_pre_push_pr_open exit $rc"
head_after=$(git -C "$work" rev-parse HEAD)
[[ "$head_before" == "$head_after" ]] || fail "HEAD mutó ($head_before -> $head_after)"

echo "OK test-aut-178-prepush-docs-only-reseal"
