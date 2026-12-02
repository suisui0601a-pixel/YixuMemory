//! Deterministic synthetic extraction and trusted private Profile13 adapter.
use super::*;
use crate::auth::persistence::profile10::intelligence as storage;
use yixu_domain::intelligence::*;
use yixu_ports::intelligence::{Extractor, PersistentIntelligence};
struct SyntheticExtractor;
fn assessment(categories: u8) -> CandidateAssessment {
    CandidateAssessment {
        categories,
        classification_state: if categories == 0 { 2 } else { 0 },
        confidence: 90,
        factors: ImportanceFactors([1, 1, 0, 1, 0, 1, 0]),
        retain: false,
        protected: false,
        occurred_at: normalize_time("2025").unwrap(),
        validity: yixu_domain::temporal::Validity::Unknown,
    }
}
impl Extractor for SyntheticExtractor {
    fn extract(&self, c: &ExtractionContext<'_>) -> Result<Vec<MemoryCandidate>> {
        let mut start = 0;
        let mut result = Vec::new();
        for line in c.material.split_inclusive('\n') {
            let text = line.trim_end_matches('\n');
            if !text.is_empty() {
                let mut categories = 0;
                for (word, mask) in [
                    ("work", 1),
                    ("life", 2),
                    ("project", 4),
                    ("preference", 8),
                    ("event", 16),
                    ("knowledge", 32),
                    ("other", 64),
                ] {
                    if text.contains(word) {
                        categories |= mask;
                    }
                }
                let mut a = assessment(categories);
                a.occurred_at = None;
                a.classification_state = if categories == 0 {
                    2
                } else if text.contains("low-confidence") {
                    1
                } else {
                    0
                };
                a.confidence = if a.classification_state == 1 { 30 } else { 90 };
                a.factors = ImportanceFactors([
                    if text.contains("long-term") { 4 } else { 0 },
                    if text.contains("future") { 4 } else { 1 },
                    if text.contains("repeated") { 4 } else { 0 },
                    if text.contains("work") || text.contains("project") {
                        4
                    } else {
                        0
                    },
                    if text.contains("emphasize") { 4 } else { 0 },
                    if text.contains("urgent") { 4 } else { 0 },
                    if text.contains("obligation") || text.contains("todo") {
                        4
                    } else {
                        0
                    },
                ]);
                a.retain = text.contains("retain");
                for token in text.split_whitespace() {
                    if let Some(t) = token.strip_prefix("time=") {
                        a.occurred_at = normalize_time(t)?;
                    }
                    if let Some(t) = token.strip_prefix("valid=") {
                        a.validity = normalize_validity(t)?;
                    }
                }
                let assertion = if text.contains("infer") {
                    AssertionKind::ModelInference
                } else {
                    match c.primary.kind {
                        SourceKind::RawEvent | SourceKind::ExternalDocument => {
                            AssertionKind::ExtractedFact
                        }
                        SourceKind::UserStatement => AssertionKind::UserAssertion,
                        SourceKind::ModelOutput => AssertionKind::ModelInference,
                        SourceKind::FictionalSetting => AssertionKind::FictionalSetting,
                    }
                };
                result.push(MemoryCandidate {
                    scope: c.scope,
                    span: Span {
                        start,
                        end: start + text.len(),
                    },
                    evidence: c.evidence.to_vec(),
                    assertion,
                    assessment: a,
                    model_version: if assertion == AssertionKind::ModelInference {
                        "synthetic-model-v1".into()
                    } else {
                        String::new()
                    },
                    prompt_version: if assertion == AssertionKind::ModelInference {
                        "synthetic-prompt-v1".into()
                    } else {
                        String::new()
                    },
                });
            }
            start += line.len();
        }
        Ok(result)
    }
}
struct IntelligenceAdapter(Adapter);
struct CandidateWrite {
    request: WriteRequest,
    candidate: MemoryCandidate,
    primary: CandidateEvidence,
    material: zeroize::Zeroizing<String>,
}
struct AssessmentRecord {
    recorded_at_ms: i64,
    head: MemoryHead,
    assessment: CandidateAssessment,
    assertion: AssertionKind,
    evidence: Vec<CandidateEvidence>,
    model_version: zeroize::Zeroizing<String>,
    prompt_version: zeroize::Zeroizing<String>,
    body: zeroize::Zeroizing<String>,
}
impl PersistentIntelligence for IntelligenceAdapter {
    type Session = Session;
    type Prepared = CandidateWrite;
    type Record = AssessmentRecord;
    fn commit_candidate(
        &mut self,
        session: &Session,
        mut input: CandidateWrite,
    ) -> Result<AssessmentRecord> {
        self.0.bound(session, scope())?;
        input.candidate.validate(&ExtractionContext {
            scope: scope(),
            primary: input.primary,
            material: &input.material,
            evidence: &input.candidate.evidence,
        })?;
        if let Some(parent) = input.request.expected_current {
            let prev = self.assessment(
                session,
                DomainId::from_bytes(input.request.memory),
                Some(DomainId::from_bytes(parent)),
                if input.candidate.assertion == AssertionKind::FictionalSetting {
                    QueryDomain::Fiction
                } else {
                    QueryDomain::Ordinary
                },
            )?;
            input.candidate.assessment = input
                .candidate
                .assessment
                .protect(prev.assessment.protected);
        } else {
            input.candidate.assessment = input.candidate.assessment.protect(false);
        }
        input
            .candidate
            .evidence
            .sort_by_key(|e| e.evidence.to_string());
        let text = input
            .material
            .get(input.candidate.span.start..input.candidate.span.end)
            .ok_or(Error::InvalidInput)?;
        if input.candidate.model_version.contains('\n')
            || input.candidate.prompt_version.contains('\n')
        {
            return Err(Error::InvalidInput);
        }
        let pending = storage::Pending {
            assessment: input.candidate.assessment,
            assertion: input.candidate.assertion,
            evidence: input.candidate.evidence,
        };
        let frame = zeroize::Zeroizing::new(format!(
            "{}{}\n{}\n{}",
            storage::prefix(&pending),
            input.candidate.model_version,
            input.candidate.prompt_version,
            text
        ));
        self.0.0.engine.intelligence_pending = Some(pending);
        let result = (&mut self.0).commit(session, Prepared(input.request, frame));
        self.0.0.engine.intelligence_pending = None;
        let head = result?;
        self.assessment(
            session,
            head.memory,
            Some(head.revision),
            if input.candidate.assertion == AssertionKind::FictionalSetting {
                QueryDomain::Fiction
            } else {
                QueryDomain::Ordinary
            },
        )
    }
    fn assessment(
        &mut self,
        session: &Session,
        memory: DomainId,
        revision: Option<DomainId>,
        domain: QueryDomain,
    ) -> Result<AssessmentRecord> {
        self.0.bound(session, scope())?;
        self.0.0.engine.read_borrow_projection(
            session.0,
            ReadQuery {
                memory: raw(memory),
                revision: revision.map(raw),
            },
            |_| Ok(()),
            |text, metadata| {
                let head = metadata.head;
                let recorded_at_ms = metadata.recorded_at_ms.ok_or(Error::Integrity)?;
                let mut lines = text.splitn(7, '\n');
                if lines.next() != Some("YIXU-M02/1") {
                    return Err(Error::Integrity);
                }
                let assertion = match lines.next() {
                    Some("0") => AssertionKind::ExtractedFact,
                    Some("1") => AssertionKind::ModelInference,
                    Some("2") => AssertionKind::FictionalSetting,
                    Some("3") => AssertionKind::UserAssertion,
                    _ => return Err(Error::Integrity),
                };
                if (assertion == AssertionKind::FictionalSetting)
                    != (domain == QueryDomain::Fiction)
                {
                    return Err(Error::AuthorizationDenied);
                }
                let nums = lines
                    .next()
                    .ok_or(Error::Integrity)?
                    .split(',')
                    .map(str::parse::<i64>)
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .map_err(|_| Error::Integrity)?;
                let assessment = CandidateAssessment::from_integers(&nums)?;
                let evidence = lines
                    .next()
                    .ok_or(Error::Integrity)?
                    .split(',')
                    .map(|s| {
                        let p = s.split(':').collect::<Vec<_>>();
                        if p.len() != 5 {
                            return Err(Error::Integrity);
                        }
                        Ok(CandidateEvidence {
                            evidence: p[0].parse()?,
                            generation: p[1].parse().map_err(|_| Error::Integrity)?,
                            kind: match p[2] {
                                "0" => SourceKind::RawEvent,
                                "1" => SourceKind::ExternalDocument,
                                "2" => SourceKind::UserStatement,
                                "3" => SourceKind::ModelOutput,
                                "4" => SourceKind::FictionalSetting,
                                _ => return Err(Error::Integrity),
                            },
                            completeness: match p[3] {
                                "0" => Completeness::Partial,
                                "1" => Completeness::Complete,
                                _ => return Err(Error::Integrity),
                            },
                            directness: match p[4] {
                                "0" => Directness::Derived,
                                "1" => Directness::Direct,
                                _ => return Err(Error::Integrity),
                            },
                        })
                    })
                    .collect::<Result<Vec<_>>>()?;
                let model_version =
                    zeroize::Zeroizing::new(lines.next().ok_or(Error::Integrity)?.to_owned());
                let prompt_version =
                    zeroize::Zeroizing::new(lines.next().ok_or(Error::Integrity)?.to_owned());
                Ok(AssessmentRecord {
                    recorded_at_ms,
                    head,
                    assessment,
                    assertion,
                    evidence,
                    model_version,
                    prompt_version,
                    body: zeroize::Zeroizing::new(lines.next().ok_or(Error::Integrity)?.to_owned()),
                })
            },
        )?
    }
}
fn app(root: &Path, nonce: Id) -> IntelligenceAdapter {
    let engine = Engine::create_version(root, installation(), &provisions(), nonce, 13).unwrap();
    storage::register(&engine.db, actor(), [96; 16], SourceKind::UserStatement).unwrap();
    IntelligenceAdapter(Adapter(Application {
        engine,
        identity: actor(),
    }))
}
fn evidence() -> Vec<CandidateEvidence> {
    vec![CandidateEvidence {
        evidence: DomainId::from_bytes([97; 16]),
        generation: 1,
        kind: SourceKind::UserStatement,
        completeness: Completeness::Complete,
        directness: Directness::Direct,
    }]
}
fn candidate(material: &str) -> MemoryCandidate {
    yixu_application::intelligence::extract(
        &SyntheticExtractor,
        &ExtractionContext {
            scope: scope(),
            primary: evidence()[0],
            material,
            evidence: &evidence(),
        },
    )
    .unwrap()
    .remove(0)
}
fn submit(app: &mut IntelligenceAdapter, r: WriteRequest, body: &str) -> Result<AssessmentRecord> {
    yixu_application::intelligence::commit_candidate(
        app,
        &Session(actor()),
        CandidateWrite {
            primary: evidence()[0],
            request: r,
            candidate: candidate(body),
            material: zeroize::Zeroizing::new(body.to_owned()),
        },
    )
}
#[test]
fn m02_multiple_candidates_assessment_history_cas_replay_and_ciphertext() {
    let root = owned_root();
    let mut app = app(root.path(), fresh().unwrap());
    let material = zeroize::Zeroizing::new(format!(
        "work life project alpha project beta {}\nlife preference {}",
        filename(fresh().unwrap()),
        filename(fresh().unwrap())
    ));
    let ctx = ExtractionContext {
        scope: scope(),
        primary: evidence()[0],
        material: &material,
        evidence: &evidence(),
    };
    let candidates = yixu_application::intelligence::extract(&SyntheticExtractor, &ctx).unwrap();
    assert_eq!(candidates.len(), 2);
    assert_eq!(candidates[0].assessment.categories, 7);
    assert_eq!(
        app.0
            .0
            .engine
            .db
            .query_row("SELECT count(*) FROM memory", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
    let mut heads = Vec::new();
    for (i, candidate) in candidates.into_iter().enumerate() {
        let req = request(101 + i as u8);
        let record = app
            .commit_candidate(
                &Session(actor()),
                CandidateWrite {
                    primary: evidence()[0],
                    request: req,
                    candidate,
                    material: zeroize::Zeroizing::new(material.to_string()),
                },
            )
            .unwrap();
        assert_eq!(record.head.revision_number, 1);
        heads.push((req, record));
    }
    let (req, record) = &heads[0];
    let first = zeroize::Zeroizing::new(record.body.to_string());
    let replay = submit(&mut app, *req, &first).unwrap();
    assert_eq!(replay.head, record.head);
    assert_eq!(replay.assertion, AssertionKind::UserAssertion);
    let mut next = request(101);
    next.expected_current = Some(req.revision);
    let body = sentinel();
    let mut c = candidate(&body);
    c.assessment.retain = true;
    c.assessment.categories = 2;
    c.assessment.classification_state = 0;
    let new = app
        .commit_candidate(
            &Session(actor()),
            CandidateWrite {
                primary: evidence()[0],
                request: next,
                candidate: c,
                material: zeroize::Zeroizing::new(body.to_string()),
            },
        )
        .unwrap();
    assert_eq!(new.head.revision_number, 2);
    assert!(new.assessment.protected);
    let old = app
        .assessment(
            &Session(actor()),
            record.head.memory,
            Some(record.head.revision),
            QueryDomain::Ordinary,
        )
        .unwrap();
    assert_eq!(old.assessment.categories, 7);
    assert!(!old.assessment.protected);
    assert!(matches!(
        submit(&mut app, next, &body),
        Err(Error::IdempotencyConflict)
    ));
    let mut third = request(101);
    third.expected_current = Some(next.revision);
    let protected = submit(&mut app, third, &body).unwrap();
    assert!(protected.assessment.protected);
    let mut stale = request(101);
    stale.expected_current = Some(next.revision);
    assert!(matches!(
        submit(&mut app, stale, &body),
        Err(Error::CasConflict)
    ));
    assert_eq!(
        app.0
            .0
            .engine
            .db
            .query_row("SELECT count(*) FROM assessment", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        4
    );
    scan(root.path(), first.as_bytes(), Some(&app.0.0.engine._lock));
    scan(root.path(), body.as_bytes(), Some(&app.0.0.engine._lock));
}
pub(in super::super::super) fn owner_round(root: &Path, mode: &str, seed: &str, nonce: Id) {
    let body = zeroize::Zeroizing::new(format!(
        "work life project time=2025 valid=@10/@20 M02-{seed}"
    ));
    let mut app = if mode == "M02Create" {
        app(root, nonce)
    } else {
        IntelligenceAdapter(Adapter(Application {
            engine: Engine::resume_supervised(root, installation(), nonce).unwrap(),
            identity: actor(),
        }))
    };
    println!(
        "\nP10_OWNER_START {} {} {} {}",
        filename(installation().id),
        filename(installation().realm),
        filename(app.0.0.engine.incarnation),
        filename(nonce)
    );
    use std::io::Write;
    std::io::stdout().flush().unwrap();
    let memory = DomainId::from_bytes([101; 16]);
    if mode == "M02Create" {
        let record = submit(&mut app, request(101), &body).unwrap();
        time_marker(&record);
    } else {
        let record = app
            .assessment(&Session(actor()), memory, None, QueryDomain::Ordinary)
            .unwrap();
        assert!(record.body.as_str() == body.as_str());
        time_marker(&record);
        assert_eq!(record.assessment.categories, 7);
        if mode == "M02Revise" {
            let mut req = request(101);
            req.expected_current = Some(raw(record.head.revision));
            let revised = submit(&mut app, req, &body).unwrap();
            time_marker(&revised);
        } else {
            assert_eq!(record.head.revision_number, 2);
            let first: Id = app
                .0
                .0
                .engine
                .db
                .query_row("SELECT id FROM revision WHERE number=1", [], |r| r.get(0))
                .unwrap();
            let old = app
                .assessment(
                    &Session(actor()),
                    memory,
                    Some(DomainId::from_bytes(first)),
                    QueryDomain::Ordinary,
                )
                .unwrap();
            assert!(old.body.as_str() == body.as_str());
            time_marker(&old);
        }
    }
    app.0.0.engine.clean_stop(0).unwrap();
    drop(app);
    scan(root, body.as_bytes(), None);
    println!("M02_STOP assessment=verified leak_matches=0");
}
#[test]
fn m02_three_real_processes_restore_current_and_historical_assessments() {
    let root = owned_root();
    let mut proof = None;
    for mode in ["M02Create", "M02Revise", "M02History"] {
        let owner =
            OwnerProcess::launch_next(root.path(), installation(), mode, "synthetic-only", proof)
                .unwrap();
        proof = Some(owner.wait_clean().unwrap());
    }
    let engine = Engine::open_existing(root.path(), installation()).unwrap();
    assert!(!engine.reconcile(0).unwrap().blocked);
    let counts:(i64,i64,i64)=engine.db.query_row("SELECT (SELECT count(*) FROM assessment),(SELECT count(*) FROM stop_receipt),(SELECT count(*) FROM resume_receipt)",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
    assert_eq!(counts, (2, 3, 2));
    // These are controlled callback results from three real processes, not SQL time lookups.
    let mut observed = std::collections::BTreeMap::<String, (i64, u64)>::new();
    for entry in std::fs::read_dir(root.path().join("control")).unwrap() {
        let path = entry.unwrap().path();
        if !path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("child-stdout-")
        {
            continue;
        }
        for line in std::fs::read_to_string(path).unwrap().lines() {
            if let Some(line) = line.strip_prefix("M02_TIME ") {
                let fields = line.split_whitespace().collect::<Vec<_>>();
                assert_eq!(fields.len(), 2);
                let time = fields[1].parse::<i64>().unwrap();
                let entry = observed.entry(fields[0].to_owned()).or_insert((time, 0));
                assert_eq!(entry.0, time);
                entry.1 += 1;
            }
        }
    }
    assert_eq!(observed.len(), 2);
    assert!(observed.values().all(|(_, count)| *count >= 2));
}

#[test]
fn m02_input_rules_categories_importance_and_time_are_extracted() {
    for (text, mask, state) in [
        ("work", 1, 0),
        ("life", 2, 0),
        ("work life", 3, 0),
        ("project alpha project beta", 4, 0),
        ("unrecognized", 0, 2),
        ("work low-confidence", 1, 1),
    ] {
        let c = candidate(text);
        assert_eq!(c.assessment.categories, mask);
        assert_eq!(c.assessment.classification_state, state);
        assert_eq!(c.assessment.occurred_at, None);
    }
    let short = candidate("life temporary");
    let preference = candidate("life preference long-term future");
    let task = candidate("work project long-term future repeated emphasize obligation urgent");
    assert!(short.assessment.score() < preference.assessment.score());
    assert_eq!(task.assessment.score(), 100);
    assert!(task.assessment.protect(false).protected);
    assert!(candidate("retain").assessment.protect(false).protected);
    for (text, precision) in [
        ("time=@123", yixu_domain::temporal::Precision::Millisecond),
        ("time=2025-02-03", yixu_domain::temporal::Precision::Day),
        ("time=2025-02", yixu_domain::temporal::Precision::Month),
        ("time=2025", yixu_domain::temporal::Precision::Year),
        ("time=?10:20", yixu_domain::temporal::Precision::Uncertain),
    ] {
        assert_eq!(
            candidate(text).assessment.occurred_at.unwrap().precision,
            precision
        );
    }
    assert!(
        candidate("valid=@10/@20")
            .assessment
            .validity
            .validate()
            .is_ok()
    );
}
fn custom_submit(
    app: &mut IntelligenceAdapter,
    req: WriteRequest,
    text: &str,
    ev: &[CandidateEvidence],
    primary: CandidateEvidence,
) -> Result<AssessmentRecord> {
    let mut cs = yixu_application::intelligence::extract(
        &SyntheticExtractor,
        &ExtractionContext {
            scope: scope(),
            primary,
            material: text,
            evidence: ev,
        },
    )?;
    app.commit_candidate(
        &Session(actor()),
        CandidateWrite {
            request: req,
            candidate: cs.remove(0),
            primary,
            material: zeroize::Zeroizing::new(text.to_owned()),
        },
    )
}
fn add_model(app: &IntelligenceAdapter) -> CandidateEvidence {
    let db = &app.0.0.engine.db;
    db.execute(
        "INSERT INTO source VALUES(?1,?2,1,1)",
        params![actor().scope_bytes(), [98u8; 16]],
    )
    .unwrap();
    db.execute(
        "INSERT INTO evidence VALUES(?1,?2,1,?3,1,1)",
        params![actor().scope_bytes(), [99u8; 16], [98u8; 16]],
    )
    .unwrap();
    db.execute(
        "INSERT INTO intelligence_source VALUES(?1,?2,1,3,0,0)",
        params![actor().scope_bytes(), [98u8; 16]],
    )
    .unwrap();
    CandidateEvidence {
        evidence: DomainId::from_bytes([99; 16]),
        generation: 1,
        kind: SourceKind::ModelOutput,
        completeness: Completeness::Partial,
        directness: Directness::Derived,
    }
}
#[test]
fn m02_model_provenance_all_evidence_and_final_read_revalidation() {
    let root = owned_root();
    let mut app = app(root.path(), fresh().unwrap());
    let model = add_model(&app);
    let ev = vec![evidence()[0], model];
    let body = zeroize::Zeroizing::new(format!("work infer {}", filename(fresh().unwrap())));
    let req = request(101);
    let r = custom_submit(&mut app, req, &body, &ev, evidence()[0]).unwrap();
    assert_eq!(r.assertion, AssertionKind::ModelInference);
    assert_eq!(r.evidence, ev);
    assert!(r.model_version.as_str() == "synthetic-model-v1");
    assert!(r.prompt_version.as_str() == "synthetic-prompt-v1");
    assert!(r.body.as_str() == body.as_str());
    scan(
        root.path(),
        b"synthetic-model-v1",
        Some(&app.0.0.engine._lock),
    );
    scan(
        root.path(),
        b"synthetic-prompt-v1",
        Some(&app.0.0.engine._lock),
    );
    scan(root.path(), body.as_bytes(), Some(&app.0.0.engine._lock));
    // An actual second connection invalidates the EXTRA model Evidence after decryption.
    let path = root.path().join("content.sqlite");
    let mut changed = false;
    let read = app.0.0.engine.read_borrow_metadata(
        actor(),
        ReadQuery {
            memory: req.memory,
            revision: None,
        },
        |point| {
            if matches!(point, ReadPoint::Decrypted) && !changed {
                let db = Connection::open(&path).unwrap();
                db.execute("UPDATE evidence SET valid=0 WHERE id=?1", [[99u8; 16]])
                    .unwrap();
                changed = true;
            }
            Ok(())
        },
        |_, _| panic!("invalid extra evidence delivered"),
    );
    assert!(matches!(read, Err(Error::AuthorizationDenied)));
    assert!(
        app.assessment(
            &Session(actor()),
            r.head.memory,
            None,
            QueryDomain::Ordinary
        )
        .is_err()
    );
    assert!(custom_submit(&mut app, request(102), "infer", &ev, evidence()[0]).is_err());
}
#[test]
fn m02_fiction_catalog_spoof_scope_unknown_source_and_session_denied() {
    for kind in [
        SourceKind::RawEvent,
        SourceKind::ExternalDocument,
        SourceKind::FictionalSetting,
    ] {
        let root = owned_root();
        let engine = Engine::create_version(
            root.path(),
            installation(),
            &provisions(),
            fresh().unwrap(),
            13,
        )
        .unwrap();
        storage::register(&engine.db, actor(), [96; 16], kind).unwrap();
        let mut app = IntelligenceAdapter(Adapter(Application {
            engine,
            identity: actor(),
        }));
        let e = CandidateEvidence {
            kind,
            ..evidence()[0]
        };
        let r = custom_submit(&mut app, request(101), "knowledge synthetic", &[e], e).unwrap();
        if kind == SourceKind::FictionalSetting {
            assert!(
                app.assessment(
                    &Session(actor()),
                    r.head.memory,
                    None,
                    QueryDomain::Ordinary
                )
                .is_err()
            );
            assert!(
                app.assessment(&Session(actor()), r.head.memory, None, QueryDomain::Fiction)
                    .is_ok()
            );
        } else {
            assert_eq!(r.assertion, AssertionKind::ExtractedFact);
        }
    }
    let root = owned_root();
    let mut app = app(root.path(), fresh().unwrap());
    let model = add_model(&app);
    assert!(custom_submit(&mut app, request(101), "user: work", &[model], model).is_err());
    let wrong = CandidateEvidence {
        kind: SourceKind::UserStatement,
        ..model
    };
    assert!(custom_submit(&mut app, request(101), "work", &[wrong], wrong).is_err());
    let forged = CandidateEvidence {
        completeness: Completeness::Partial,
        ..evidence()[0]
    };
    assert!(custom_submit(&mut app, request(101), "work", &[forged], forged).is_err());
    let unknown = CandidateEvidence {
        evidence: DomainId::from_bytes([77; 16]),
        ..evidence()[0]
    };
    assert!(custom_submit(&mut app, request(101), "work", &[unknown], unknown).is_err());
    let mut c = candidate("work");
    c.scope.space = DomainId::from_bytes([200; 16]);
    assert!(
        app.commit_candidate(
            &Session(actor()),
            CandidateWrite {
                request: request(101),
                candidate: c,
                primary: evidence()[0],
                material: zeroize::Zeroizing::new("work".into())
            }
        )
        .is_err()
    );
    let foreign = Session(Identity {
        principal: [88; 16],
        ..actor()
    });
    assert!(
        app.assessment(
            &foreign,
            DomainId::from_bytes([101; 16]),
            None,
            QueryDomain::Ordinary
        )
        .is_err()
    );
    // Real evidence in a different Space must not satisfy a local reference.
    let db = &app.0.0.engine.db;
    let mut foreign_scope = actor().scope_bytes();
    foreign_scope[47] ^= 1;
    db.execute(
        "INSERT INTO source VALUES(?1,?2,1,1)",
        params![foreign_scope, [76u8; 16]],
    )
    .unwrap();
    db.execute(
        "INSERT INTO evidence VALUES(?1,?2,1,?3,1,1)",
        params![foreign_scope, [75u8; 16], [76u8; 16]],
    )
    .unwrap();
    let e = CandidateEvidence {
        evidence: DomainId::from_bytes([75; 16]),
        ..evidence()[0]
    };
    assert!(custom_submit(&mut app, request(101), "work", &[e], e).is_err());
}
#[test]
fn m02_t1_failure_rolls_back_assessment_memory_receipt_and_outbox() {
    let root = owned_root();
    let mut app = app(root.path(), fresh().unwrap());
    app.0.0.engine.before_commit = Some(Box::new(|| Err(Error::StateConflict)));
    assert!(matches!(
        submit(&mut app, request(101), "work"),
        Err(Error::StateConflict)
    ));
    for table in [
        "memory",
        "revision",
        "assessment",
        "assessment_evidence",
        "receipt",
        "outbox",
    ] {
        assert_eq!(
            app.0
                .0
                .engine
                .db
                .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
    assert!(
        app.0
            .0
            .engine
            .db
            .query_row("SELECT blocked FROM runtime", [], |r| r.get::<_, bool>(0))
            .unwrap()
    );
}
#[test]
fn m02_concurrent_requests_share_one_old_cas_only_one_commits() {
    let root = owned_root();
    let path = root.path().to_owned();
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let mut app = app(&path, fresh().unwrap());
        let first = request(101);
        submit(&mut app, first, "work").unwrap();
        let mut success = 0;
        for _ in 0..2 {
            let mut req = request(101);
            req.request = rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
            req.expected_current = Some(first.revision);
            match submit(&mut app, req, "work repeated") {
                Ok(_) => success += 1,
                Err(Error::CasConflict) => {}
                Err(e) => panic!("unexpected {e}"),
            }
        }
        assert_eq!(success, 1);
        assert_eq!(
            app.0
                .0
                .engine
                .db
                .query_row("SELECT count(*) FROM assessment", [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            2
        );
    });
    let mut callers = Vec::new();
    for _ in 0..2 {
        let tx = tx.clone();
        callers.push(std::thread::spawn(move || {
            tx.send(fresh().unwrap()).unwrap()
        }));
    }
    for c in callers {
        c.join().unwrap();
    }
    worker.join().unwrap();
}
#[test]
fn m02_schema_attestation_old_hash_and_new_generated_constraints() {
    assert_eq!(b3::schema_hash(10), digest(DDL.as_bytes()));
    let mut bytes = DDL.as_bytes().to_vec();
    bytes.extend(
        include_str!("../../../../../../../migrations/0011_object_recovery.sql").as_bytes(),
    );
    assert_eq!(b3::schema_hash(11), digest(&bytes));
    let mut bytes = DDL.as_bytes().to_vec();
    bytes.extend(storage::generated_ddl().as_bytes());
    assert_eq!(profile_schema_hash(13), digest(&bytes));
    println!(
        "P13_SCHEMA_PACKAGE_SHA256={}",
        profile_schema_hash(13)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    bytes.push(1);
    assert_ne!(profile_schema_hash(13), digest(&bytes));
    for mutation in [
        "DROP TRIGGER immutable_m02_assessment_UPDATE",
        "CREATE TABLE extra(x INTEGER)",
        "DROP TRIGGER immutable_m02_assessment_DELETE;CREATE TRIGGER immutable_m02_assessment_DELETE BEFORE DELETE ON assessment BEGIN SELECT 1; END;",
    ] {
        let db = Connection::open_in_memory().unwrap();
        install_schema_version(&db, 13).unwrap();
        attest(&db).unwrap();
        db.execute_batch(mutation).unwrap();
        assert!(attest(&db).is_err());
    }
    let root = owned_root();
    let mut app = Adapter(application(root.path()));
    assert!(matches!(
        storage::validate_stored(&app.0.engine.db, actor(), [101; 16], [102; 16]),
        Err(Error::Database)
    ));
    assert!(
        (&mut app)
            .commit(&Session(actor()), Prepared(request(101), sentinel()))
            .is_ok()
    );
}

#[test]
fn m02_extra_evidence_is_rechecked_inside_t1_before_atomic_commit() {
    let root = owned_root();
    let mut app = app(root.path(), fresh().unwrap());
    let model = add_model(&app);
    let ev = vec![evidence()[0], model];
    let context = ExtractionContext {
        scope: scope(),
        primary: evidence()[0],
        material: "work infer",
        evidence: &ev,
    };
    let c = yixu_application::intelligence::extract(&SyntheticExtractor, &context)
        .unwrap()
        .remove(0);
    let pending = storage::Pending {
        assessment: c.assessment,
        assertion: c.assertion,
        evidence: c.evidence,
    };
    let frame = zeroize::Zeroizing::new(format!(
        "{}synthetic-model-v1\nsynthetic-prompt-v1\nwork infer",
        storage::prefix(&pending)
    ));
    app.0.0.engine.intelligence_pending = Some(pending);
    let result = app
        .0
        .0
        .engine
        .write(actor(), request(101), &frame, 0, |point, engine| {
            if matches!(
                point,
                crate::auth::persistence::profile10::write::Point::BeforeCommit
            ) {
                engine
                    .db
                    .execute("UPDATE evidence SET valid=0 WHERE id=?1", [[99u8; 16]])
                    .unwrap();
            }
            Ok(())
        });
    assert!(matches!(result, Err(Error::AuthorizationDenied)));
    for table in [
        "memory",
        "assessment",
        "assessment_evidence",
        "receipt",
        "outbox",
    ] {
        assert_eq!(
            app.0
                .0
                .engine
                .db
                .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
}
#[test]
fn m02_all_new_tables_are_in_clean_stop_ledger_and_frame_projection() {
    let root = owned_root();
    let mut app = app(root.path(), fresh().unwrap());
    let req = request(101);
    submit(&mut app, req, "work").unwrap();
    let hash = |db: &Connection| {
        let mut h = Sha256::new();
        storage::hash_ledger(db, &mut h).unwrap();
        let a: [u8; 32] = h.finalize().into();
        a
    };
    let original = hash(&app.0.0.engine.db);
    for (table, change) in [
        (
            "intelligence_source",
            "UPDATE intelligence_source SET completeness=0",
        ),
        (
            "assessment",
            "UPDATE assessment SET recorded_at=recorded_at+1",
        ),
        (
            "assessment_evidence",
            "UPDATE assessment_evidence SET directness=0",
        ),
    ] {
        let db = &app.0.0.engine.db;
        db.execute_batch("BEGIN IMMEDIATE").unwrap();
        db.execute_batch(&format!(
            "DROP TRIGGER immutable_m02_{table}_UPDATE;{change}"
        ))
        .unwrap();
        assert_ne!(hash(db), original);
        db.execute_batch("ROLLBACK").unwrap();
    }
    let db = &app.0.0.engine.db;
    db.execute_batch("DROP TRIGGER immutable_m02_assessment_evidence_UPDATE;UPDATE assessment_evidence SET directness=0").unwrap();
    assert!(
        app.assessment(
            &Session(actor()),
            DomainId::from_bytes(req.memory),
            None,
            QueryDomain::Ordinary
        )
        .is_err()
    );
}

fn time_marker(record: &AssessmentRecord) {
    assert!(record.recorded_at_ms > 0);
    let occurred = record.assessment.occurred_at.unwrap();
    assert_eq!(occurred.precision, yixu_domain::temporal::Precision::Year);
    assert_eq!(occurred.earliest_ms, 1735689600000);
    assert_eq!(
        record.assessment.validity,
        yixu_domain::temporal::Validity::Known {
            from: yixu_domain::temporal::Bound::exact(10),
            to: Some(yixu_domain::temporal::Bound::exact(20))
        }
    );
    assert_ne!(record.recorded_at_ms, occurred.earliest_ms);
    assert_ne!(record.recorded_at_ms, record.head.knowledge_seq as i64);
    println!(
        "M02_TIME {} {}",
        record.head.revision, record.recorded_at_ms
    );
}
#[test]
fn m02_recorded_time_is_transaction_assigned_and_replay_keeps_original_time() {
    let root = owned_root();
    let mut app = app(root.path(), fresh().unwrap());
    let req = request(101);
    let before = trusted_now().unwrap() * 1000;
    let first = submit(&mut app, req, "work time=@123 valid=@10/@20").unwrap();
    let after = trusted_now().unwrap() * 1000;
    assert!((before..=after).contains(&first.recorded_at_ms));
    assert_eq!(
        first.assessment.occurred_at,
        Some(yixu_domain::temporal::Bound::exact(123))
    );
    assert_eq!(first.head.knowledge_seq, 1);
    assert_ne!(first.recorded_at_ms, 123);
    assert_ne!(first.recorded_at_ms, 1);
    let repeated = submit(&mut app, req, "work time=@123 valid=@10/@20").unwrap();
    assert_eq!(repeated.recorded_at_ms, first.recorded_at_ms);
}

#[test]
fn m02_source_credibility_reassessment_preserves_current_and_historical_dimensions() {
    let root = owned_root();
    let mut app = app(root.path(), fresh().unwrap());
    let initial = request(101);
    let first = submit(&mut app, initial, "work synthetic-source-history").unwrap();
    assert_eq!(first.evidence, evidence());
    assert_eq!(first.assertion, AssertionKind::UserAssertion);
    // A trusted host registers a new, legitimate source without replacing the old catalog row.
    let db = &app.0.0.engine.db;
    db.execute(
        "INSERT INTO source VALUES(?1,?2,1,1)",
        params![actor().scope_bytes(), [110u8; 16]],
    )
    .unwrap();
    db.execute(
        "INSERT INTO evidence VALUES(?1,?2,1,?3,1,1)",
        params![actor().scope_bytes(), [111u8; 16], [110u8; 16]],
    )
    .unwrap();
    db.execute(
        "INSERT INTO intelligence_source VALUES(?1,?2,1,1,0,0)",
        params![actor().scope_bytes(), [110u8; 16]],
    )
    .unwrap();
    let updated = CandidateEvidence {
        evidence: DomainId::from_bytes([111; 16]),
        generation: 1,
        kind: SourceKind::ExternalDocument,
        completeness: Completeness::Partial,
        directness: Directness::Derived,
    };
    let mut next = request(101);
    next.expected_current = Some(initial.revision);
    next.evidence = [111; 16];
    let second = custom_submit(
        &mut app,
        next,
        "work synthetic-source-history",
        &[updated],
        updated,
    )
    .unwrap();
    assert_eq!(second.head.memory, first.head.memory);
    assert_eq!(second.head.revision_number, 2);
    assert_eq!(second.head.knowledge_seq, first.head.knowledge_seq + 1);
    assert_eq!(second.evidence, vec![updated]);
    assert_eq!(second.assertion, AssertionKind::ExtractedFact);
    let current = app
        .assessment(
            &Session(actor()),
            first.head.memory,
            None,
            QueryDomain::Ordinary,
        )
        .unwrap();
    let old = app
        .assessment(
            &Session(actor()),
            first.head.memory,
            Some(first.head.revision),
            QueryDomain::Ordinary,
        )
        .unwrap();
    assert_eq!(current.head, second.head);
    assert_eq!(current.evidence, vec![updated]);
    assert_eq!(current.assertion, AssertionKind::ExtractedFact);
    assert_eq!(old.head, first.head);
    assert_eq!(old.evidence, evidence());
    assert_eq!(old.assertion, AssertionKind::UserAssertion);
    assert_eq!(old.evidence[0].kind, SourceKind::UserStatement);
    assert_eq!(old.evidence[0].completeness, Completeness::Complete);
    assert_eq!(old.evidence[0].directness, Directness::Direct);
    let replay = custom_submit(
        &mut app,
        next,
        "work synthetic-source-history",
        &[updated],
        updated,
    )
    .unwrap();
    assert_eq!(replay.head, second.head);
    let totals:(i64,i64,i64,i64,i64)=app.0.0.engine.db.query_row("SELECT (SELECT count(*) FROM revision),(SELECT count(*) FROM assessment),(SELECT count(*) FROM receipt),(SELECT count(*) FROM outbox),(SELECT knowledge_seq FROM runtime)",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).unwrap();
    assert_eq!(totals, (2, 2, 2, 2, 2));
    // History uses current Grant, rather than the authority at the old assessment's creation.
    revoke(&app.0.0.engine.db);
    for revision in [None, Some(first.head.revision), Some(second.head.revision)] {
        assert!(matches!(
            app.assessment(
                &Session(actor()),
                first.head.memory,
                revision,
                QueryDomain::Ordinary
            ),
            Err(Error::AuthorizationDenied)
        ));
    }
}
