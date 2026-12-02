//! Portable M0 metadata. Categories are labels, never authorization boundaries.
use crate::{Id, Scope};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Work,
    Life,
    Project,
    Preference,
    Event,
    Knowledge,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryHead {
    pub scope: Scope,
    pub memory: Id,
    pub revision: Id,
    pub revision_number: u64,
    pub knowledge_seq: u64,
}

/// Exact metadata selection; a bounded query, not semantic or plaintext search.
#[derive(Clone, Copy, Debug)]
pub struct MetadataQuery {
    pub scope: Scope,
    pub memory: Option<Id>,
    pub limit: u16,
}
