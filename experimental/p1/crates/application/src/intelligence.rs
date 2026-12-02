//! Extraction does not commit candidates. Explicit storage submission stays separate.
use yixu_domain::{
    Result,
    intelligence::{ExtractionContext, MemoryCandidate},
};
use yixu_ports::intelligence::Extractor;
pub fn extract(
    extractor: &impl Extractor,
    context: &ExtractionContext<'_>,
) -> Result<Vec<MemoryCandidate>> {
    let candidates = extractor.extract(context)?;
    for candidate in &candidates {
        candidate.validate(context)?;
    }
    Ok(candidates)
}

/// Explicit submission, kept separate from extraction and requiring backend-issued prepared input.
pub fn commit_candidate<S: yixu_ports::intelligence::PersistentIntelligence>(
    store: &mut S,
    session: &S::Session,
    prepared: S::Prepared,
) -> Result<S::Record> {
    store.commit_candidate(session, prepared)
}
