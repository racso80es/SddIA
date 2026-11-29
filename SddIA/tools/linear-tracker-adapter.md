---
capabilities:
- linear_tracker_adapter
- capsule-json-io
context: tracker-operations
contract: tools-contract v1.6.0
contract_ref: SddIA/tools/tools-contract.md
domain_origin: SddIA
hash_signature: sha256:ab0a97e997668f0c2404b8eb8468441202d9bfcd0852281dc90da8948b3495a8
implementation_path_ref: SddIA/tools/linear-tracker-adapter
io_mode: capsule-json-io
name: linear-tracker-adapter
outputs:
- success: boolean
- exitCode: integer
- message: string
- result: object
provides:
- contract: tracker.lifecycle
  id: tracker:lifecycle
  version: 1.0.0
source_sha256: sha256:f4f34e36e18e2fba61c0b13f2b5c03dcbcb102dc860bbbc5d8369cdb34ddb08f
uuid: 8f3c2a1b-9d4e-4f5a-b6c7-1234567890ab
version: 1.1.1
---

# linear-tracker-adapter

## Propósito

Adaptador Linear GraphQL (`tracker:lifecycle`); operaciones fetch/create/update sin tokens en ECST.

## Operación

Binario nativo `ureq`; token `LINEAR_API_TOKEN`; mocks `SDDIA_LAB_MOCK_LINEAR_URL`. `create_issue`: `team_key`, `title`, `description`, `labels[]`, opcionales `parent_ref`, `project_id`, `state_name`, `priority` → `issue_ref`, `id`, `url`. Mutaciones `issueUpdate`: variables `$id` y `stateId` como `String`/`String!` según esquema Linear actual (paridad con `UpdateDesc`). Errores: `LINEAR_LABEL_UNKNOWN`, `LINEAR_PARENT_NOT_FOUND` (+ códigos existentes). Token `LINEAR_API_TOKEN`. Endpoint `SDDIA_LINEAR_API_URL` (default `https://api.linear.app/graphql`). Lab: `SDDIA_LAB_MOCK_OUTBOUND`, `SDDIA_LAB_MOCK_LINEAR_URL`. Desviación §8 tools-contract: binario nativo (`ureq`).
