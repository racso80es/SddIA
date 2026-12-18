---
uuid: "8f3c2a1b-9d4e-4f5a-b6c7-1234567890ab"
name: "linear-tracker-adapter"
version: "1.1.2"
contract: "tools-contract v1.6.0"
contract_ref: "SddIA/tools/tools-contract.md"
domain_origin: "SddIA"
context: "tracker-operations"
capabilities:
  - "linear_tracker_adapter"
  - "capsule-json-io"
io_mode: "capsule-json-io"
implementation_path_ref: "SddIA/tools/linear-tracker-adapter"
hash_signature: "sha256:ab0a97e997668f0c2404b8eb8468441202d9bfcd0852281dc90da8948b3495a8"
outputs:
  - success: boolean
  - exitCode: integer
  - message: string
  - result: object
provides:
  - id: tracker:lifecycle
    contract: tracker.lifecycle
    version: 1.0.0
---

# linear-tracker-adapter

## Propósito

Adaptador Linear GraphQL (`tracker:lifecycle`); operaciones fetch/create/update sin tokens en ECST. Aduana multi-proyecto: cuando el request (o `tracker_lifecycle_port`) aporta `project_id`, fetch/mutaciones validan afinidad y `issue_reduced` expone `project_id` (`null` si el issue no tiene proyecto).

## Operación

Binario nativo `ureq`; token `LINEAR_API_TOKEN`; mocks `SDDIA_LAB_MOCK_LINEAR_URL`. `create_issue`: `team_key`, `title`, `description`, `labels[]`, opcionales `parent_ref`, `project_id`, `state_name`, `priority` → `issue_ref`, `id`, `url`, `project_id` (cuando aplica). `project_slug` sin `project_id` → `LINEAR_PROJECT_ID_REQUIRED`. `update_issue_project`: `projectId` como `String!` en GraphQL; respuesta con `project_id` efectivo tras revalidación. Mutaciones `issueUpdate`: variables `$id` y `stateId` como `String`/`String!` según esquema Linear actual (paridad con `UpdateDesc`). Errores: `LINEAR_LABEL_UNKNOWN`, `LINEAR_PARENT_NOT_FOUND`, `LINEAR_PROJECT_MISMATCH`, `LINEAR_PROJECT_ID_REQUIRED` (+ códigos existentes). Token `LINEAR_API_TOKEN`. Endpoint `SDDIA_LINEAR_API_URL` (default `https://api.linear.app/graphql`). Lab: `SDDIA_LAB_MOCK_OUTBOUND`, `SDDIA_LAB_MOCK_LINEAR_URL`. Desviación §8 tools-contract: binario nativo (`ureq`).

## `list_issues` (AUT-271)

Params aditivos (ausencia = default): `paginate_all` (`false`), `only_open` (`false`), `state_types` (omitido), `label` (se fusiona con `labels`, unión y dedupe case-sensitive), `max_pages` (`50`), `max_items` (`1000`), `first` (clamp `<= 20`), `after`.

La query pide `state { name type }` y, si hay filtro de estado, `state: { type: { in: $stateTypes } }`. `only_open` restringe a `backlog|unstarted|started` e intersecta con `state_types`. `issue_reduced` conserva `state` (nombre), añade `state_type` y `project_id` desde `project.id`.

Con `paginate_all: true` el adaptador sigue `pageInfo { hasNextPage endCursor }` hasta agotar o cortar por `max_pages` / `max_items`. Con `paginate_all: false` consume una página: `pages_fetched: 1` y `list_truncated == has_next_page`. Respuesta unificada: `items`, `pages_fetched`, `total_returned`, `list_truncated` (fail-closed), `page_info { has_next_page, end_cursor }`. El mock inline aplica los mismos filtros y metadatos en memoria.
