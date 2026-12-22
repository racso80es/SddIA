//! Slots de expediente SE v2.

use sddia_core::ports::cycle_artifact_store::{CycleArtifactStoreError, DualLocator};
use sddia_core::primitives::{ArtifactKind, RelRepoPath};

pub const PAIRED_SLOTS: [&str; 4] = ["objectives", "plan", "execution", "validacion"];

pub fn artifact_kind_for_slot(slot: &str) -> Result<ArtifactKind, CycleArtifactStoreError> {
    ArtifactKind::parse(slot, true)
}

pub fn locator_for(persist_dir: &str, slot: &str) -> Result<DualLocator, CycleArtifactStoreError> {
    Ok(DualLocator {
        directory: RelRepoPath::parse(persist_dir)?,
        kind: artifact_kind_for_slot(slot)?,
        base_name: slot.to_string(),
    })
}