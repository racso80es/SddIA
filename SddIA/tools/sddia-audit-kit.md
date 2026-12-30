---
uuid: "4d096238-fd42-430e-bd98-9d787ca67ed6"
name: "sddia-audit-kit"
version: "1.0.0"
contract: "tools-contract v1.6.0"
contract_ref: "SddIA/tools/tools-contract.md"
domain_origin: "SddIA"
context: "quality-assurance"
capabilities:
  - "sddia-audit-kit"
  - "capsule-json-io"
io_mode: "capsule-json-io"
asset_kind: "dynamic_asset/1.0"
nft_ready: true
implementation_path_ref: "SddIA/tools/sddia-audit-kit"
---

# sddia-audit-kit

## Propósito

Cápsula satélite QA: agrega evidencia Canal 1 (`sddia-qa` sellado) y ventana Git preinyectada (`snapshot`); persiste informes de auditoría con par dual bajo `.SddIA/audits/<YYYY-MM>/<execution_id>/` (`persist`). No genera hallazgos ni invoca LLM.

## Operaciones e interfaz

| Op | Descripción |
|----|-------------|
| `snapshot` | Agrega 7 subcomandos Canal 1 + `git_log_stat` opcional; sanea DA-2/secretos; sin I/O de instancia |
| `persist` | Valida `AuditReportPayload`, escribe `audit-report.md` + `audit-report.json` atómicamente |

Interfaz: `read_capsule_json_from_args` (capsule-json-io v2, `entityId: sddia-audit-kit`).

## Desviación tools-contract §8

Binario **nativo**: spawnea `sddia-qa` sellado (testigo `.sha256`) resuelto vía `cumulo.paths.json`. Sin WASM.

## Invariantes

- 0 invocaciones `git`; 0 lectura `.env`; 0 reloj en salida determinista.
- Escritura solo bajo `.SddIA/audits/`.
- `patch_state` / `seal` del adaptador local rechazados (fuera de alcance).