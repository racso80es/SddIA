//! Trait `CognitiveMemoryPort`.

use super::contract::{
    DeleteAtomRequest, GetAtomRequest, HandshakeVersionRequest, HandshakeVersionResult,
    QueryAtomsRequest, QueryAtomsResult, UpsertAtomRequest, UpsertAtomResult,
};
use super::error::CognitiveMemoryError;

pub trait CognitiveMemoryPort: Send + Sync {
    fn handshake_version(
        &self,
        req: HandshakeVersionRequest,
    ) -> Result<HandshakeVersionResult, CognitiveMemoryError>;

    fn upsert_atom(
        &self,
        req: UpsertAtomRequest,
    ) -> Result<UpsertAtomResult, CognitiveMemoryError>;

    fn get_atom(&self, req: GetAtomRequest) -> Result<super::contract::MemoryAtom, CognitiveMemoryError>;

    fn query_atoms(
        &self,
        req: QueryAtomsRequest,
    ) -> Result<QueryAtomsResult, CognitiveMemoryError>;

    fn delete_atom(&self, req: DeleteAtomRequest) -> Result<(), CognitiveMemoryError>;
}