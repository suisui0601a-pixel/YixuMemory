//! M0 use-case boundary. No production issuer, plaintext adapter or restore authority.
use yixu_domain::{
    Id, Result, Scope,
    memory_kernel::{MemoryHead, MetadataQuery},
};

pub trait PersistentMemory {
    /// Backend-created current identity; IPC claims are not a session.
    type Session;
    /// Trusted prepared input, including stable retry identity and evidence.
    /// The backend must check CAS and authorization inside its commit transaction.
    type PreparedWrite;
    /// Backend-owned secret record; never require Clone, Debug or Serialize.
    type Record;
    fn commit(&mut self, session: &Self::Session, input: Self::PreparedWrite)
    -> Result<MemoryHead>;
    fn read(
        &mut self,
        session: &Self::Session,
        scope: Scope,
        memory: Id,
        revision: Option<Id>,
    ) -> Result<Self::Record>;
    /// Recheck current authority for every result, including metadata existence.
    fn search_metadata(
        &mut self,
        session: &Self::Session,
        query: MetadataQuery,
    ) -> Result<Vec<MemoryHead>>;
}
