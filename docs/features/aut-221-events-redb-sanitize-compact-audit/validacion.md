---
feature_name: aut-221-events-redb-sanitize-compact-audit
created: "2026-12-11"
process: feature
branch_name: feat/aut-221-events-redb-sanitize-compact-audit
persist_ref: docs/features/aut-221-events-redb-sanitize-compact-audit
tracker_ref: AUT-221
document_id: PBI-CORE-EVENTS-REDB-SANITIZE-COMPACT-AUDIT
execution_id: "827df422-7821-482b-ac84-5b2a350501fd"
agent: argos
global: APTO
branch: feat/aut-221-events-redb-sanitize-compact-audit
pbi_archived: false
checks:
  TECH_FORMAL_EXECUTE_PROCESS: APTO
  GIT_EVIDENCE_VIA_GIT_MANAGER: APTO
  RBAC_AUTHORING_KM_POLICY: APTO
git_changes: APTO
---

# Validación — AUT-221

| AC | Veredicto | Evidencia |
|----|-----------|-----------|
| AC-1 | APTO | legacy_tables_removed×4; bytes_after 8216576 |
| AC-2 | APTO | --help; mtime estable |
| AC-3 | APTO | test aut221_collect_all_deliveries_pages |
| AC-4 | APTO | KA-TOR-01 41/41 |

**global: APTO**
