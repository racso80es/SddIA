---
capabilities:
- repo_retention_purger
context: filesystem-ops
contract: tools-contract v1.5.0
domain_origin: SddIA
hash_signature: sha256:997e604bbdb1c3586227bda7c6310d91425407775cf1f61ea181ef6d8ef17577
implementation_path_ref: SddIA/tools/repo-retention-purger
name: repo-retention-purger
source_sha256: sha256:192513f65238f1472ac04a403990000ecd70c22e7a431aaa283db00be207d668
uuid: e9f12a4f-f6b1-4ad3-af03-634c8cc9707c
version: 1.0.0
---

# repo-retention-purger

## Propósito

Planifica y aplica purga de retención bajo el repo con jail de candidatos (`repo-retention-purger` crate).

## Operación

Modo `simulate` → plan JSON; apply exige `plan_digest` acusado. Consumida por `action:purge-repo-retention`.
