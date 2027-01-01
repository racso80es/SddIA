//! Operaciones de librería cerradas (sin I/O directo).

mod agent_writers;
mod check_open_acs;
mod criteria;
pub mod epoch_gates;
mod epoch_io;
mod objectives_close;
mod read_validacion;
mod reseal_validacion;
mod seal_validacion_v2;
mod resolve_persist_ref;
mod verify_diff_seal;

pub use agent_writers::{
    extract_execution_payload_from_md,
    extract_plan_payload_from_md, materialize_agent_slot_epoch_aware, try_parse_paired_slot_md,
};
pub use objectives_close::close_objectives_criteria_from_validacion;
pub use check_open_acs::check_open_acs;
pub use criteria::{extract_criteria, render_objectives_v2_narrative};
pub use epoch_gates::*;
pub use epoch_io::{
    archive_pre_done_gate, archive_validacion_gate_v2, census, execution_oracles_state,
    ArchivePreDoneGate,
    feature_pbi_archive_precheck, feature_pbi_archive_skip_phase, lifecycle_execution_oracles_incomplete_v2,
    lifecycle_forge_artifacts_ready_v2,
    lifecycle_if_v2, lifecycle_v2, lifecycle_v2_bool_from_persist_ref, materialize_objectives_epoch_aware,
    materialize_validacion_if_v2,
    maybe_v1_upsert_objectives_execution,
    objectives_v2_phase_map, ppr_v2_apply_after_verdict, ppr_v2_apply_state, ppr_v2_imprenta_state,
    ppr_v2_phase_result, ppr_v2_run, read_payload,
    wire_objectives_relative, workspace_apply_v2_keys, workspace_wire_objectives_relative,
    classify_cycle_persist_env, resolve_genesis_schema_from, slot_json_exists, validacion_dual_rel_paths,
    validacion_payload_from_verdict, CyclePersistEnv,
    write_pair, write_validacion_v2, ArchiveGateV2,
    ExecutionEpochCheck, ExpedienteCensus, FeatureArchivePrecheck, GenesisSchema, LifecycleV2Op,
    ObjectivesMaterializeReport, VerdictProjectionInput,
};
pub use read_validacion::read_validacion;
pub use reseal_validacion::reseal_validacion;
pub use seal_validacion_v2::{seal_or_reseal_validacion_v2, ValidacionSealV2};
pub use resolve_persist_ref::resolve_persist_ref;
pub use verify_diff_seal::{verify_diff_seal, DiffSealVerdict};
