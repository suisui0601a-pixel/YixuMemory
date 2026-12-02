//! Model replacement and storage boundaries. No issuer or production backend.
use yixu_domain::{
    Result,
    intelligence::{ExtractionContext, MemoryCandidate, QueryDomain},
};
pub trait Extractor {
    fn extract(&self, context: &ExtractionContext<'_>) -> Result<Vec<MemoryCandidate>>;
}
pub trait PersistentIntelligence {
    type Session;
    type Prepared;
    type Record;
    fn commit_candidate(
        &mut self,
        session: &Self::Session,
        prepared: Self::Prepared,
    ) -> Result<Self::Record>;
    fn assessment(
        &mut self,
        session: &Self::Session,
        memory: yixu_domain::Id,
        revision: Option<yixu_domain::Id>,
        domain: QueryDomain,
    ) -> Result<Self::Record>;
}
