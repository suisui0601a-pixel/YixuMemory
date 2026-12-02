//! M0 reuse adapter: private synthetic assembly over the B1/B2 engine.
use super::*;
use yixu_application::memory_kernel::MemoryKernel;
use yixu_domain::{
    Id as DomainId, Scope,
    memory_kernel::{MemoryHead, MetadataQuery},
};
use yixu_ports::memory_kernel::PersistentMemory;

struct Session(Identity);
struct Prepared(WriteRequest, zeroize::Zeroizing<String>);
struct Record {
    head: MemoryHead,
    body: zeroize::Zeroizing<String>,
}
struct Adapter(Application);
// A real fenced projection transition, shared only by the new concurrency fixtures.
fn revoke(db: &Connection) {
    let tx = rusqlite::Transaction::new_unchecked(db, TransactionBehavior::Immediate).unwrap();
    tx.execute(
        "INSERT INTO security_event(scope,kind) VALUES(?1,'Revocation')",
        [actor().scope_bytes()],
    )
    .unwrap();
    let event = tx.last_insert_rowid();
    assert_eq!(gates::make_effective(&tx, event).unwrap(), 1);
    tx.execute("UPDATE authority SET grant_ok=0", []).unwrap();
    tx.execute("UPDATE runtime SET epoch=epoch+1", []).unwrap();
    tx.execute("UPDATE authority SET epoch=(SELECT epoch FROM runtime)", [])
        .unwrap();
    tx.execute(
        "INSERT INTO security_receipt(event,epoch) SELECT ?1,epoch FROM runtime",
        [event],
    )
    .unwrap();
    tx.execute(
        "UPDATE security_event SET state='Applied' WHERE id=?1",
        [event],
    )
    .unwrap();
    tx.commit().unwrap();
}
fn scope() -> Scope {
    identity_scope(actor())
}
fn identity_scope(identity: Identity) -> Scope {
    Scope {
        tenant: DomainId::from_bytes(identity.scope.tenant),
        space: DomainId::from_bytes(identity.scope.space),
    }
}
fn raw(id: DomainId) -> Id {
    crate::auth::persistence::raw(id)
}
impl Adapter {
    fn bound(&self, session: &Session, scope: Scope) -> Result<()> {
        if session.0.scope_bytes() != self.0.identity.scope_bytes()
            || session.0.principal != self.0.identity.principal
            || scope != identity_scope(self.0.identity)
        {
            return Err(Error::AuthorizationDenied);
        }
        Ok(())
    }
    fn head(&self, session: &Session, memory: Id, revision: Option<Id>) -> Result<MemoryHead> {
        self.bound(session, identity_scope(self.0.identity))?;
        let tx = sql(rusqlite::Transaction::new_unchecked(
            &self.0.engine.db,
            TransactionBehavior::Immediate,
        ))?;
        let result = self.snapshot_head(session, memory, revision);
        let end = sql(tx.rollback());
        end?;
        result
    }
    fn snapshot_head(
        &self,
        session: &Session,
        memory: Id,
        revision: Option<Id>,
    ) -> Result<MemoryHead> {
        let (plan, _, _) = self
            .0
            .engine
            .read_snapshot(session.0, ReadQuery { memory, revision })?;
        let number: i64 = sql(self.0.engine.db.query_row(
            "SELECT number FROM revision WHERE scope=?1 AND memory=?2 AND id=?3",
            params![session.0.scope_bytes(), memory, plan.request.revision],
            |r| r.get(0),
        ))?;
        let seq: i64 = sql(self.0.engine.db.query_row(
            "SELECT knowledge_seq FROM receipt WHERE operation=?1",
            [plan.operation],
            |r| r.get(0),
        ))?;
        Ok(MemoryHead {
            scope: identity_scope(session.0),
            memory: DomainId::from_bytes(memory),
            revision: DomainId::from_bytes(plan.request.revision),
            revision_number: u64::try_from(number).map_err(|_| Error::Integrity)?,
            knowledge_seq: u64::try_from(seq).map_err(|_| Error::Integrity)?,
        })
    }
    fn read_with(
        &mut self,
        session: &Session,
        selected: Scope,
        memory: DomainId,
        revision: Option<DomainId>,
        checkpoint: impl FnMut(ReadPoint) -> Result<()>,
    ) -> Result<Record> {
        self.bound(session, selected)?;
        self.0.engine.read_borrow_metadata(
            session.0,
            ReadQuery {
                memory: raw(memory),
                revision: revision.map(raw),
            },
            checkpoint,
            |text, head| Record {
                head,
                body: zeroize::Zeroizing::new(text.to_owned()),
            },
        )
    }
}
impl PersistentMemory for &mut Adapter {
    type Session = Session;
    type PreparedWrite = Prepared;
    type Record = Record;
    fn commit(&mut self, session: &Session, input: Prepared) -> Result<MemoryHead> {
        self.bound(session, identity_scope(self.0.identity))?;
        if input.0.expected_current.is_some() {
            self.0.revise_memory(input.0, &input.1)?;
        } else {
            self.0.create_memory(input.0, &input.1)?;
        }
        self.head(session, input.0.memory, Some(input.0.revision))
    }
    fn read(
        &mut self,
        session: &Session,
        selected: Scope,
        memory: DomainId,
        revision: Option<DomainId>,
    ) -> Result<Record> {
        self.read_with(session, selected, memory, revision, |_| Ok(()))
    }
    fn search_metadata(
        &mut self,
        session: &Session,
        query: MetadataQuery,
    ) -> Result<Vec<MemoryHead>> {
        self.metadata_with(session, query, || Ok(()))
    }
}
impl Adapter {
    fn metadata_with(
        &mut self,
        session: &Session,
        query: MetadataQuery,
        checkpoint: impl FnOnce() -> Result<()>,
    ) -> Result<Vec<MemoryHead>> {
        self.bound(session, query.scope)?;
        if query.limit == 0 || query.limit > 100 {
            return Err(Error::InvalidInput);
        }
        self.0.engine.profile_guard_read()?;
        let tx = sql(rusqlite::Transaction::new_unchecked(
            &self.0.engine.db,
            TransactionBehavior::Immediate,
        ))?;
        let result = (|| {
            if sql(gates::closing(&tx))? {
                return Err(Error::CapabilityUnavailable);
            }
            let targets: Vec<Id> = {
                let mut s = sql(tx.prepare(
                    "SELECT target FROM authority WHERE scope=?1 AND principal=?2 ORDER BY target",
                ))?;
                sql(sql(s
                    .query_map(params![session.0.scope_bytes(), session.0.principal], |r| {
                        r.get(0)
                    }))?
                .collect())?
            };
            let epoch = sql(tx.query_row("SELECT epoch FROM runtime", [], |r| r.get::<_, i64>(0)))?;
            let now = trusted_now()?;
            let mut result = Vec::new();
            let mut authorized = false;
            for id in targets {
                if sql(gates::authorized_snapshot(
                    &tx,
                    &session.0.scope_bytes(),
                    &session.0.principal,
                    &id,
                    epoch,
                    now,
                ))?
                .is_none()
                {
                    continue;
                }
                authorized = true;
                if query.memory.is_some_and(|m| raw(m) != id) {
                    continue;
                }
                let exists=sql(tx.query_row("SELECT EXISTS(SELECT 1 FROM memory WHERE scope=?1 AND id=?2 AND state='active')",params![session.0.scope_bytes(),id],|r|r.get::<_,bool>(0)))?;
                if exists {
                    result.push(self.snapshot_head(session, id, None)?);
                }
                if result.len() == usize::from(query.limit) {
                    break;
                }
            }
            if !authorized {
                return Err(Error::AuthorizationDenied);
            }
            checkpoint()?;
            for head in &result {
                if self.snapshot_head(session, raw(head.memory), Some(raw(head.revision)))? != *head
                {
                    return Err(Error::Integrity);
                }
            }
            Ok(result)
        })();
        sql(tx.rollback())?;
        result
    }
}

#[test]
fn m0_kernel_reuses_encrypted_revision_cas_idempotency_and_metadata_search() {
    let root = owned_root();
    let app = application(root.path());
    let mut adapter = Adapter(app);
    let mut kernel = MemoryKernel::assemble(&mut adapter);
    let session = Session(actor());
    let first = request(101);
    let body = sentinel();
    let a = kernel
        .commit(
            &session,
            Prepared(first, zeroize::Zeroizing::new(body.to_string())),
        )
        .unwrap();
    let repeated = kernel
        .commit(
            &session,
            Prepared(first, zeroize::Zeroizing::new(body.to_string())),
        )
        .unwrap();
    assert_eq!(a, repeated);
    let read = kernel.read(&session, scope(), a.memory, None).unwrap();
    assert_eq!(read.head, a);
    assert!(read.body.as_str() == body.as_str());
    let next = revised(first);
    let second = sentinel();
    let b = kernel
        .commit(
            &session,
            Prepared(next, zeroize::Zeroizing::new(second.to_string())),
        )
        .unwrap();
    assert_eq!(b.revision_number, 2);
    assert!(matches!(
        kernel.commit(
            &session,
            Prepared(revised(first), zeroize::Zeroizing::new(second.to_string()))
        ),
        Err(Error::CasConflict)
    ));
    let historical = kernel
        .read(&session, scope(), a.memory, Some(a.revision))
        .unwrap();
    assert!(historical.body.as_str() == body.as_str());
    assert_eq!(
        kernel
            .search_metadata(
                &session,
                MetadataQuery {
                    scope: scope(),
                    memory: Some(a.memory),
                    limit: 10
                }
            )
            .unwrap(),
        vec![b]
    );
    assert!(matches!(
        kernel.search_metadata(
            &session,
            MetadataQuery {
                scope: scope(),
                memory: None,
                limit: 101
            }
        ),
        Err(Error::InvalidInput)
    ));
    let wrong = Scope {
        space: DomainId::from_bytes([200; 16]),
        ..scope()
    };
    assert!(matches!(
        kernel.read(&session, wrong, a.memory, None),
        Err(Error::AuthorizationDenied)
    ));
    let other = request(102);
    kernel
        .commit(&session, Prepared(other, sentinel()))
        .unwrap();
    let all = kernel
        .search_metadata(
            &session,
            MetadataQuery {
                scope: scope(),
                memory: None,
                limit: 10,
            },
        )
        .unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].memory, a.memory);
    assert!(matches!(
        kernel.commit(&session, Prepared(first, sentinel())),
        Err(Error::IdempotencyConflict)
    ));
    let wrong_actor = Session(Identity {
        principal: [88; 16],
        ..actor()
    });
    assert!(matches!(
        kernel.search_metadata(
            &wrong_actor,
            MetadataQuery {
                scope: scope(),
                memory: None,
                limit: 10
            }
        ),
        Err(Error::AuthorizationDenied)
    ));
    scan(root.path(), body.as_bytes(), Some(&adapter.0.engine._lock));
    scan(
        root.path(),
        second.as_bytes(),
        Some(&adapter.0.engine._lock),
    );
    println!(
        "M0_KERNEL sqlite={} encrypted_write=ok replay=one_revision cas=denied history=ok metadata_search=ok leak_matches=0",
        rusqlite::version()
    );
}

pub(super) fn owner_round(root: &Path, mode: &str, seed: &str, nonce: Id) {
    let one = zeroize::Zeroizing::new(format!("M0合成第一版·{seed}·mémoire"));
    let two = zeroize::Zeroizing::new(format!("M0合成修订版·{seed}·日本語"));
    let engine = if mode == "M0Create" {
        Engine::create_supervised(root, installation(), &provisions(), nonce).unwrap()
    } else {
        Engine::resume_supervised(root, installation(), nonce).unwrap()
    };
    let mut adapter = Adapter(Application {
        engine,
        identity: actor(),
    });
    println!(
        "\nP10_OWNER_START {} {} {} {}",
        filename(installation().id),
        filename(installation().realm),
        filename(adapter.0.engine.incarnation),
        filename(nonce)
    );
    use std::io::Write;
    std::io::stdout().flush().unwrap();
    {
        let mut kernel = MemoryKernel::assemble(&mut adapter);
        let session = Session(actor());
        let memory = DomainId::from_bytes([101; 16]);
        if mode == "M0Create" {
            kernel
                .commit(
                    &session,
                    Prepared(request(101), zeroize::Zeroizing::new(one.to_string())),
                )
                .unwrap();
        } else {
            let current = kernel.read(&session, scope(), memory, None).unwrap();
            if mode == "M0Revise" {
                assert!(current.body.as_str() == one.as_str());
                let mut next = request(101);
                next.expected_current = Some(raw(current.head.revision));
                let result = kernel
                    .commit(
                        &session,
                        Prepared(next, zeroize::Zeroizing::new(two.to_string())),
                    )
                    .unwrap();
                assert_eq!(result.revision_number, 2);
            } else {
                assert!(current.body.as_str() == two.as_str());
                let heads = kernel
                    .search_metadata(
                        &session,
                        MetadataQuery {
                            scope: scope(),
                            memory: Some(memory),
                            limit: 10,
                        },
                    )
                    .unwrap();
                assert_eq!(heads.len(), 1);
                assert_eq!(heads[0].revision_number, 2);
            }
        }
    }
    if mode == "M0History" {
        let first: Id = adapter
            .0
            .engine
            .db
            .query_row("SELECT id FROM revision WHERE number=1", [], |r| r.get(0))
            .unwrap();
        let record = MemoryKernel::assemble(&mut adapter)
            .read(
                &Session(actor()),
                scope(),
                DomainId::from_bytes([101; 16]),
                Some(DomainId::from_bytes(first)),
            )
            .unwrap();
        assert!(record.body.as_str() == one.as_str());
    }
    adapter.0.engine.clean_stop(0).unwrap();
    drop(adapter);
    for body in [&one, &two] {
        scan(root, body.as_bytes(), None);
    }
    println!("M0_OWNER_STOP mode={mode} leak_matches=0");
}

#[test]
fn m0_kernel_three_processes_two_restarts_preserve_current_history_and_search() {
    let root = owned_root();
    let seed = filename(fresh().unwrap());
    let mut proof = None;
    for mode in ["M0Create", "M0Revise", "M0History"] {
        let owner =
            OwnerProcess::launch_next(root.path(), installation(), mode, &seed, proof).unwrap();
        proof = Some(owner.wait_clean().unwrap());
        println!("M0_LIFECYCLE mode={mode} stop_receipt=verified child_exit=verified");
    }
    let engine = Engine::open_existing(root.path(), installation()).unwrap();
    assert!(!engine.reconcile(0).unwrap().blocked);
    let counts:(i64,i64,i64,i64,i64,i64,i64)=engine.db.query_row("SELECT (SELECT count(*) FROM stop_receipt),(SELECT count(*) FROM resume_receipt),(SELECT count(*) FROM memory),(SELECT count(*) FROM revision),(SELECT count(*) FROM receipt),(SELECT count(*) FROM outbox),(SELECT knowledge_seq FROM runtime)",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?))).unwrap();
    assert_eq!(counts, (3, 2, 1, 2, 2, 2, 2));
}

#[test]
fn m0_bound_session_rejects_other_authorized_principals_and_spaces() {
    let root = owned_root();
    let other_principal = Identity {
        principal: [88; 16],
        ..actor()
    };
    let other_space = Identity {
        scope: SecurityScope {
            space: [89; 16],
            ..actor().scope
        },
        ..actor()
    };
    let mut grants = provisions();
    for identity in [other_principal, other_space] {
        grants.push(Provision {
            identity,
            memory: [101; 16],
            source: [96; 16],
            evidence: [97; 16],
            expiry: i64::MAX,
        });
    }
    let mut app = Application {
        engine: Engine::create(root.path(), installation(), &grants).unwrap(),
        identity: actor(),
    };
    app.create_memory(request(101), &sentinel()).unwrap();
    app.identity = other_space;
    app.create_memory(request(101), &sentinel()).unwrap();
    app.identity = actor();
    for identity in [other_principal, other_space] {
        assert!(
            app.engine
                .read_snapshot(identity, current([101; 16]))
                .is_ok()
        );
        let mut adapter = Adapter(app);
        assert!(matches!(
            adapter.read_with(
                &Session(identity),
                scope(),
                DomainId::from_bytes([101; 16]),
                None,
                |_| panic!("foreign session reached crypto")
            ),
            Err(Error::AuthorizationDenied)
        ));
        assert!(matches!(
            adapter.read_with(
                &Session(identity),
                identity_scope(identity),
                DomainId::from_bytes([101; 16]),
                None,
                |_| panic!("foreign scope reached crypto")
            ),
            Err(Error::AuthorizationDenied)
        ));
        assert!(adapter.0.engine.db.is_autocommit());
        app = adapter.0;
    }
}

#[test]
fn m0_metadata_reservation_orders_wal_revocation_and_rechecks_next_request() {
    let root = owned_root();
    let mut adapter = Adapter(application(root.path()));
    adapter.0.create_memory(request(101), &sentinel()).unwrap();
    let (start_tx, start_rx) = std::sync::mpsc::sync_channel(1);
    let (done_tx, done_rx) = std::sync::mpsc::sync_channel(1);
    let (release_tx, release_rx) = std::sync::mpsc::sync_channel(1);
    let path = root.path().join("content.sqlite");
    let worker = std::thread::spawn(move || {
        let db = Connection::open(path).unwrap();
        db.busy_timeout(std::time::Duration::ZERO).unwrap();
        start_rx
            .recv_timeout(std::time::Duration::from_secs(10))
            .unwrap();
        let error = db.execute_batch("BEGIN IMMEDIATE").unwrap_err();
        assert!(
            matches!(error,rusqlite::Error::SqliteFailure(e,_) if e.code==rusqlite::ErrorCode::DatabaseBusy)
        );
        assert!(db.is_autocommit());
        done_tx.send(()).unwrap();
        release_rx
            .recv_timeout(std::time::Duration::from_secs(10))
            .unwrap();
        revoke(&db);
    });
    let query = MetadataQuery {
        scope: scope(),
        memory: None,
        limit: 10,
    };
    let result = adapter
        .metadata_with(&Session(actor()), query, || {
            start_tx.send(()).unwrap();
            done_rx
                .recv_timeout(std::time::Duration::from_secs(10))
                .unwrap();
            Ok(())
        })
        .unwrap();
    assert_eq!(result.len(), 1);
    assert!(adapter.0.engine.db.is_autocommit());
    release_tx.send(()).unwrap();
    worker.join().unwrap();
    assert!(matches!(
        adapter.metadata_with(&Session(actor()), query, || Ok(())),
        Err(Error::AuthorizationDenied)
    ));
    println!(
        "M0_METADATA reservation=held revoke_first_attempt=SQLITE_BUSY result=constructed release=confirmed revoke=committed next=denied"
    );
}

#[test]
fn m0_read_metadata_and_body_share_final_guard_and_deny_crypto_races() {
    for mutation in ["Closing", "Revoke"] {
        let root = owned_root();
        let mut adapter = Adapter(application(root.path()));
        let first = request(101);
        let one = sentinel();
        adapter.0.create_memory(first, &one).unwrap();
        let next = revised(first);
        let two = sentinel();
        adapter.0.revise_memory(next, &two).unwrap();
        let current = adapter
            .read_with(
                &Session(actor()),
                scope(),
                DomainId::from_bytes(first.memory),
                None,
                |_| Ok(()),
            )
            .unwrap();
        assert_eq!(current.head.revision, DomainId::from_bytes(next.revision));
        assert_eq!(current.head.revision_number, 2);
        assert!(current.body.as_str() == two.as_str());
        let history = adapter
            .read_with(
                &Session(actor()),
                scope(),
                DomainId::from_bytes(first.memory),
                Some(DomainId::from_bytes(first.revision)),
                |_| Ok(()),
            )
            .unwrap();
        assert_eq!(history.head.revision_number, 1);
        assert!(history.body.as_str() == one.as_str());
        let (start_tx, start_rx) = std::sync::mpsc::sync_channel(1);
        let (done_tx, done_rx) = std::sync::mpsc::sync_channel(1);
        let path = root.path().join("content.sqlite");
        let worker = std::thread::spawn(move || {
            let db = Connection::open(path).unwrap();
            start_rx
                .recv_timeout(std::time::Duration::from_secs(10))
                .unwrap();
            if mutation == "Closing" {
                db.execute(
                    "INSERT INTO security_event(scope,kind) VALUES(?1,'Revocation')",
                    [actor().scope_bytes()],
                )
                .unwrap();
            } else {
                revoke(&db);
            }
            done_tx.send(()).unwrap();
        });
        let mut reached = false;
        let result = adapter.read_with(
            &Session(actor()),
            scope(),
            DomainId::from_bytes(first.memory),
            None,
            |point| {
                if matches!(point, ReadPoint::Decrypted) {
                    reached = true;
                    start_tx.send(()).unwrap();
                    done_rx
                        .recv_timeout(std::time::Duration::from_secs(10))
                        .unwrap();
                }
                Ok(())
            },
        );
        worker.join().unwrap();
        assert!(reached);
        assert!(result.is_err());
        assert!(adapter.0.engine.db.is_autocommit());
        println!("M0_READ_RACE point=Decrypted mutation={mutation} record_returned=0");
    }
}

pub(super) mod m02;
