//! Private fresh-only intelligence profile over the existing encrypted engine.
use super::*;
use yixu_domain::intelligence::{
    AssertionKind, CandidateAssessment, CandidateEvidence, Completeness, Directness, SourceKind,
};
pub(super) const EXTENSION: &str = include_str!("../../../../migrations/0013_intelligence.sql");
const TABLES: &[&str] = &["intelligence_source", "assessment", "assessment_evidence"];
pub(super) fn generated_ddl() -> String {
    let mut ddl = EXTENSION.to_owned();
    for table in TABLES {
        for action in ["UPDATE", "DELETE"] {
            ddl.push_str(&format!("CREATE TRIGGER immutable_m02_{table}_{action} BEFORE {action} ON {table} BEGIN SELECT RAISE(ABORT,'immutable intelligence'); END;"));
        }
    }
    ddl
}
pub(super) fn install(db: &Connection) -> Result<()> {
    sql(db.execute_batch(&generated_ddl()))
}
pub(super) fn hash_ledger(db: &Connection, hash: &mut Sha256) -> Result<()> {
    use rusqlite::types::ValueRef;
    for table in TABLES {
        hash.update(table.as_bytes());
        let mut stmt = sql(db.prepare(&format!("SELECT * FROM {table} ORDER BY rowid")))?;
        let cols = stmt.column_count();
        let mut rows = sql(stmt.query([]))?;
        while let Some(r) = sql(rows.next())? {
            hash.update(b"M02row");
            for c in 0..cols {
                match sql(r.get_ref(c))? {
                    ValueRef::Integer(v) => {
                        hash.update([1]);
                        hash.update(v.to_be_bytes());
                    }
                    ValueRef::Blob(v) => {
                        hash.update([2]);
                        hash.update((v.len() as u64).to_be_bytes());
                        hash.update(v);
                    }
                    _ => return Err(Error::Integrity),
                }
            }
        }
    }
    Ok(())
}
pub(super) struct Pending {
    pub assessment: CandidateAssessment,
    pub assertion: AssertionKind,
    pub evidence: Vec<CandidateEvidence>,
}
fn encode(a: CandidateAssessment) -> Vec<u8> {
    a.integers().iter().flat_map(|n| n.to_be_bytes()).collect()
}
fn decode(bytes: &[u8]) -> Result<CandidateAssessment> {
    if bytes.len() != 208 {
        return Err(Error::Integrity);
    }
    CandidateAssessment::from_integers(
        &bytes
            .as_chunks::<8>()
            .0
            .iter()
            .map(|b| i64::from_be_bytes(*b))
            .collect::<Vec<_>>(),
    )
}
fn validate_evidence(db: &Connection, identity: Identity, e: &CandidateEvidence) -> Result<()> {
    let good:bool=sql(db.query_row("SELECT EXISTS(SELECT 1 FROM evidence e JOIN source s ON s.scope=e.scope AND s.id=e.source JOIN intelligence_source c ON c.scope=s.scope AND c.source=s.id AND c.source_generation=s.generation WHERE e.scope=?1 AND e.id=?2 AND e.generation=?3 AND e.valid=1 AND s.valid=1 AND e.source_generation=s.generation AND c.kind=?4 AND c.completeness=?5 AND c.directness=?6)",params![identity.scope_bytes(),raw(e.evidence),e.generation,e.kind as i64,e.completeness as i64,e.directness as i64],|r|r.get(0)))?;
    if !good {
        return Err(Error::AuthorizationDenied);
    }
    Ok(())
}
pub(super) fn validate_pending(
    db: &Connection,
    identity: Identity,
    req: WriteRequest,
    p: &Pending,
) -> Result<()> {
    p.assessment.validate()?;
    if p.evidence.is_empty()
        || !p
            .evidence
            .iter()
            .any(|e| raw(e.evidence) == req.evidence && e.generation == req.evidence_generation)
    {
        return Err(Error::InvalidInput);
    }
    let mut seen = std::collections::HashSet::new();
    for e in &p.evidence {
        if !seen.insert(e.evidence) {
            return Err(Error::InvalidInput);
        }
        validate_evidence(db, identity, e)?;
    }
    // Recheck protection under the same T1 CAS reservation.
    if let Some(parent) = req.expected_current {
        let blob: Vec<u8> = sql(db.query_row(
            "SELECT projection FROM assessment WHERE scope=?1 AND memory=?2 AND revision=?3",
            params![identity.scope_bytes(), req.memory, parent],
            |r| r.get(0),
        ))?;
        if decode(&blob)?.protected && !p.assessment.protected {
            return Err(Error::InvalidInput);
        }
    }
    Ok(())
}
pub(super) fn append(db: &Connection, plan: &Plan, p: &Pending) -> Result<()> {
    validate_pending(db, plan.identity, plan.request, p)?;
    let r = plan.request;
    let now = trusted_now()?.checked_mul(1000).ok_or(Error::Integrity)?;
    sql(db.execute(
        "INSERT INTO assessment VALUES(?1,?2,?3,?4,?5,?6)",
        params![
            plan.identity.scope_bytes(),
            r.memory,
            r.revision,
            p.assertion as i64,
            encode(p.assessment),
            now
        ],
    ))?;
    for e in &p.evidence {
        sql(db.execute(
            "INSERT INTO assessment_evidence VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                plan.identity.scope_bytes(),
                r.memory,
                r.revision,
                raw(e.evidence),
                e.generation,
                e.kind as i64,
                e.completeness as i64,
                e.directness as i64
            ],
        ))?;
    }
    Ok(())
}
fn kind(n: i64) -> Result<SourceKind> {
    match n {
        0 => Ok(SourceKind::RawEvent),
        1 => Ok(SourceKind::ExternalDocument),
        2 => Ok(SourceKind::UserStatement),
        3 => Ok(SourceKind::ModelOutput),
        4 => Ok(SourceKind::FictionalSetting),
        _ => Err(Error::Integrity),
    }
}
pub(super) fn validate_stored(
    db: &Connection,
    identity: Identity,
    memory: Id,
    revision: Id,
) -> Result<()> {
    let mut stmt=sql(db.prepare("SELECT evidence,generation,kind,completeness,directness FROM assessment_evidence WHERE scope=?1 AND memory=?2 AND revision=?3 ORDER BY evidence"))?;
    let rows = sql(sql(
        stmt.query_map(params![identity.scope_bytes(), memory, revision], |r| {
            Ok((
                r.get::<_, Id>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)?,
            ))
        }),
    )?
    .collect::<rusqlite::Result<Vec<_>>>())?;
    if rows.is_empty() {
        return Err(Error::Integrity);
    }
    for (id, g, k, c, d) in rows {
        validate_evidence(
            db,
            identity,
            &CandidateEvidence {
                evidence: yixu_domain::Id::from_bytes(id),
                generation: g,
                kind: kind(k)?,
                completeness: complete(c)?,
                directness: direct(d)?,
            },
        )?;
    }
    Ok(())
}
pub(super) fn prefix(p: &Pending) -> String {
    let nums = p
        .assessment
        .integers()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let evidence = p
        .evidence
        .iter()
        .map(|e| {
            format!(
                "{}:{}:{}:{}:{}",
                e.evidence, e.generation, e.kind as i64, e.completeness as i64, e.directness as i64
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("YIXU-M02/1\n{}\n{nums}\n{evidence}\n", p.assertion as i64)
}
pub(super) fn verify_frame(
    db: &Connection,
    identity: Identity,
    memory: Id,
    revision: Id,
    text: &str,
) -> Result<()> {
    let (assertion, blob): (i64, Vec<u8>) = sql(db.query_row(
        "SELECT assertion,projection FROM assessment WHERE scope=?1 AND memory=?2 AND revision=?3",
        params![identity.scope_bytes(), memory, revision],
        |r| Ok((r.get(0)?, r.get(1)?)),
    ))?;
    let expected = format!(
        "YIXU-M02/1\n{assertion}\n{}\n",
        decode(&blob)?
            .integers()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    );
    let mut stmt=sql(db.prepare("SELECT evidence,generation,kind,completeness,directness FROM assessment_evidence WHERE scope=?1 AND memory=?2 AND revision=?3 ORDER BY evidence"))?;
    let ev = sql(sql(
        stmt.query_map(params![identity.scope_bytes(), memory, revision], |r| {
            Ok((
                r.get::<_, Id>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)?,
            ))
        }),
    )?
    .collect::<rusqlite::Result<Vec<_>>>())?;
    let list = ev
        .iter()
        .map(|(id, g, k, c, d)| format!("{}:{g}:{k}:{c}:{d}", yixu_domain::Id::from_bytes(*id)))
        .collect::<Vec<_>>()
        .join(",");
    let expected = format!("{expected}{list}\n");
    if !text.starts_with(&expected) {
        return Err(Error::Integrity);
    }
    Ok(())
}
/// Called only by the synthetic trusted host, never by model output.
pub(super) fn register(
    db: &Connection,
    identity: Identity,
    source: Id,
    kind: SourceKind,
) -> Result<()> {
    sql(db.execute(
        "INSERT INTO intelligence_source VALUES(?1,?2,1,?3,1,1)",
        params![identity.scope_bytes(), source, kind as i64],
    ))?;
    Ok(())
}

fn complete(n: i64) -> Result<Completeness> {
    match n {
        0 => Ok(Completeness::Partial),
        1 => Ok(Completeness::Complete),
        _ => Err(Error::Integrity),
    }
}
fn direct(n: i64) -> Result<Directness> {
    match n {
        0 => Ok(Directness::Derived),
        1 => Ok(Directness::Direct),
        _ => Err(Error::Integrity),
    }
}
