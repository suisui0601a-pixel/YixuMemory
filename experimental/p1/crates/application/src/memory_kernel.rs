//! Model-independent M0 facade. Storage and trusted input preparation remain adapters.
use yixu_domain::{
    Error, Id, Result, Scope,
    memory_kernel::{MemoryHead, MetadataQuery},
};
use yixu_ports::memory_kernel::PersistentMemory;

pub struct MemoryKernel<S: PersistentMemory> {
    store: S,
}
impl<S: PersistentMemory> MemoryKernel<S> {
    pub fn assemble(store: S) -> Self {
        Self { store }
    }
    pub fn commit(&mut self, session: &S::Session, input: S::PreparedWrite) -> Result<MemoryHead> {
        self.store.commit(session, input)
    }
    pub fn read(
        &mut self,
        session: &S::Session,
        scope: Scope,
        memory: Id,
        revision: Option<Id>,
    ) -> Result<S::Record> {
        self.store.read(session, scope, memory, revision)
    }
    pub fn search_metadata(
        &mut self,
        session: &S::Session,
        query: MetadataQuery,
    ) -> Result<Vec<MemoryHead>> {
        if query.limit == 0 || query.limit > 100 {
            return Err(Error::InvalidInput);
        }
        self.store.search_metadata(session, query)
    }
}

impl PersistentMemory for super::NoContentRuntime {
    type Session = yixu_ports::AuthContext;
    type PreparedWrite = ();
    type Record = ();
    fn commit(&mut self, _: &Self::Session, _: ()) -> Result<MemoryHead> {
        Err(Error::CapabilityUnavailable)
    }
    fn read(&mut self, _: &Self::Session, _: Scope, _: Id, _: Option<Id>) -> Result<()> {
        Err(Error::CapabilityUnavailable)
    }
    fn search_metadata(&mut self, _: &Self::Session, _: MetadataQuery) -> Result<Vec<MemoryHead>> {
        Err(Error::CapabilityUnavailable)
    }
}
