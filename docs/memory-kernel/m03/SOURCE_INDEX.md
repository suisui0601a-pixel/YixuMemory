# M0.3 固定来源索引

所有源为Git提交`59b47597e06af2e560772256879844c5b01004d8`的实际blob；SHA256按Git对象原始字节计算，不依赖Windows换行。以下是源码事实索引，不把报告自验当运行证据。

|路径|SHA256|相关符号（固定源码行）|
|---|---|---|
|`AGENTS.md`|`22ffc2323adbb854f089593dcc54b2d0a62d4995c82b54701b9e3f4f58ebb531`|完整文档/定义|
|`docs/SYNC_POLICY.md`|`16d330c86011985624a853a3fdd62ecc959f1d667f6e008ef790a01b86baf06b`|完整文档/定义|
|`docs/DOMAIN_MODEL.md`|`c5e9520d67250cc7298ac53e9e8080ad79e7a462e441088da801debeb7c73946`|完整文档/定义|
|`docs/CONSISTENCY.md`|`09120e77df6acd3c000869cdee59fc26d4662111c3887c8380c79b34f1918c65`|完整文档/定义|
|`docs/MEMORY_LIFECYCLE.md`|`0d6308d4fad9ef88a60829a7c6f9509c157844ce296b647df7039bf08858f647`|完整文档/定义|
|`docs/SECURITY_MODEL.md`|`c52f3de79f1e1cf49ccbb1e680063f2ea715e6683575bfc1bab6823b3c42e1eb`|完整文档/定义|
|`docs/ARCHITECTURE.md`|`e4da0c459bf811dadcebacbc37d1488f08726ab035688dab90eb0c83c0161cad`|完整文档/定义|
|`experimental/p1/docs/MEMORY_ADR_005_TIME.md`|`b4ff6e913e63f0b232a9ef89da7e3e7b1fa1b5edcc072e3bad5eb4f469962e0d`|完整文档/定义|
|`experimental/p1/docs/MEMORY_ADR_006_CONFLICT.md`|`faf51ef0387fae25fb38f9d8fa8ec7e767e7f394a48ca99a8379ae19c31e14e4`|完整文档/定义|
|`experimental/p1/docs/MEMORY_ADR_007_READS.md`|`9d3bd8bf0c6b452ed6f91a7006fba499e2bb056c67a8386c55cc4f58001b8488`|完整文档/定义|
|`experimental/p1/crates/domain/src/temporal.rs`|`f1be33dc974d0d2dcea08d2d781dd738b47e079438abd5c5a8becbd46c24809e`|59: pub enum Validity; 84: pub fn at(self, instant: i64) -> TemporalMatch|
|`experimental/p1/crates/domain/src/memory_kernel.rs`|`434a732255f6b0e44002b7cf80f866434441687a6a07a8b73f675a6fec6fa904`|5: pub enum Category; 26: pub struct MetadataQuery|
|`experimental/p1/crates/domain/src/intelligence.rs`|`ceef2de60b685b4b8adf7948a7a1a02a3882b1c23173b63d330c2ff0078e2f9b`|完整文档/定义|
|`experimental/p1/crates/ports/src/memory_kernel.rs`|`bb6cf90b1751d7a513e91e42e8965164235f4903f95085926dd32610a442fae5`|7: pub trait PersistentMemory|
|`experimental/p1/crates/ports/src/memory_m2.rs`|`b30f1ea48ae6293313ceb9f64529f7433e0972bb05167f5961638d092c4fbe2b`|49: pub struct MetadataQuery; 160: fn query_metadata(; 179: pub struct IndexRead; 199: pub trait RetrievalIndex|
|`experimental/p1/crates/ports/src/intelligence.rs`|`46862e367140f696430ab4acc096706e1e651971ded7ce74be75b876c9a4787c`|9: pub trait PersistentIntelligence|
|`experimental/p1/crates/application/src/memory_kernel.rs`|`d6b73d20542c76b28d798120c55a94828dbb24c0a28e62b85e8970cc9ab94b87`|完整文档/定义|
|`experimental/p1/crates/application/src/metadata.rs`|`b70ca3bb40e2b8a135e60bad36e2fe3b072d1e071beea9e791f6a556676a57cf`|10: pub fn check(; 25: pub fn check(state: &AuthorizationState, now_ms: i64) -> Result<()>|
|`experimental/p1/crates/sqlite/src/auth.rs`|`85387cdeb384a8dcf3a3a325f395947438b99e60e102300e67f26aaa64199e5a`|67: fn checksum() -> Vec<u8>; 523: fn authorize_scope(|
|`experimental/p1/crates/sqlite/src/auth/m2.rs`|`dbd78c58910adcdcff977510f7ee0ba64b47ac513c51e9f1506eda8bc5b1c23d`|143: fn snapshot(; 158: fn fingerprint(ctx: &AuthContext, q: &MetadataQuery) -> String; 366: fn query_metadata(; 459: pub(super) fn check_for_write(tx: &Transaction<'_>, scope: Scope) -> Result<()>|
|`experimental/p1/crates/sqlite/src/auth/m2/tokens.rs`|`6adaf7dde9e6b31c766ba653af77b79b533293d5e3a1a8b30d6dfccbe4c4b384`|完整文档/定义|
|`experimental/p1/crates/sqlite/src/auth/persistence/profile10.rs`|`72483a39a7e1bdf4b90e9554f47b902a914a245e0e22a76afe47fdb395e5d538`|51: fn check_layout(anchor: &winfs::Anchor, fresh: bool) -> Result<()>; 246: fn attest(db: &Connection) -> Result<()>|
|`experimental/p1/crates/sqlite/src/auth/persistence/profile10/read.rs`|`7ec55369408057fdf00be8b0aaa4d20406103755061cebabe66d724c773a36ab`|25: fn read_snapshot(&self, identity: Identity, query: ReadQuery) -> Result<(Plan, i64, Id)>; 138: pub(super) fn read_borrow_projection<T>(|
|`experimental/p1/crates/sqlite/src/auth/persistence/profile10/intelligence.rs`|`819a4f2bf6524bcf119fdb7fe06f64a5e78d0f29706cb28278ba02dd16493fa2`|75: pub(super) fn validate_pending(; 110: pub(super) fn append(db: &Connection, plan: &Plan, p: &Pending) -> Result<()>; 152: pub(super) fn validate_stored(; 210: pub(super) fn verify_frame(|
|`experimental/p1/crates/sqlite/src/auth/persistence/profile10/write.rs`|`ba83c21cd3469d0c4e8a9de00340db00b8dd607353106330ddd5724d3e8cab6e`|完整文档/定义|
|`experimental/p1/crates/sqlite/src/auth/persistence/profile10/recovery.rs`|`ccd020e05ef70f0c61073fe2254f35915f12d7225c2544c160ad05abacff4700`|178: fn ledger_hash(db: &Connection) -> Result<[u8; 32]>; 466: pub(super) fn resume(; 483: pub(super) fn resume_supervised(; 507: fn resume_checked(|
|`experimental/p1/crates/sqlite/src/auth/persistence/profile10/b3.rs`|`823720f1c85442f5c0efe69157aa1bd790e2d66b583528baa653a096e8bc3dbd`|103: pub(super) fn check_quarantine(|
|`experimental/p1/crates/sqlite/src/auth/persistence/profile10/read/tests/m0.rs`|`7f0a0cb8741a7ef726df1011478dd200ffd7a93fee3b8ee00f2b423410a7bdd4`|76: fn snapshot_head(; 158: fn metadata_with(|
|`experimental/p1/crates/sqlite/src/auth/persistence/profile10/read/tests/m0/m02.rs`|`d76dc7094500e45da6a64e7641ccf58f8b7c65cf051094562b93b2d23c10dbeb`|完整文档/定义|
|`experimental/p1/crates/ipc/src/tests/transaction_gates.rs`|`584d669c410b764cd21ada930092f766c57d1e1e716c86093e10618993d55dad`|23: pub(super) fn closing(db: &Connection) -> rusqlite::Result<bool>; 31: pub(super) fn authorized_snapshot(|
|`docs/memory-kernel/m0/HANDOFF.md`|`a120e39f8ab3b551f7cf8c183d6c35f1c833f79b0b0e67d5afca401bb0084af3`|完整文档/定义|
|`docs/memory-kernel/m0/M0_1_IMPLEMENTATION_REPORT.md`|`6867d477662c681e415dbabbd98c5f8993311153eb800f9c5ec902fbd17a1363`|完整文档/定义|
|`docs/memory-kernel/m0/M0_1_REVIEW_REMEDIATION.md`|`bd2823ac1b7c55f79e1918350c3fcfda974e1835c14f97af3974e62da37875b8`|完整文档/定义|
|`docs/memory-kernel/m0/M0_ACCEPTANCE_PLAN.md`|`849f5451ed02cd318736ec717dda551887c72ff88c738792c2e7cffe802b3eab`|完整文档/定义|
|`docs/memory-kernel/m0/M0_ARCHITECTURE.md`|`7457a08d507326faa18e17fb85d5e55e92bb192ec548a074f02f3ff9a894a0ff`|完整文档/定义|
|`docs/memory-kernel/m0/M0_DATA_MODEL_AND_LIFECYCLE.md`|`cf7dda93e6dc83770b99f12a1c6836724fe52f86d3dddf7dc7b651363b01506e`|完整文档/定义|
|`docs/memory-kernel/m0/M0_SCOPE_AND_REQUIREMENTS.md`|`fb50edac410853e8639b00b9f24960496de5d310d20f09735660ff10db28275d`|完整文档/定义|
|`docs/memory-kernel/m0/REUSE_MATRIX.md`|`b81ed1370edfac841872a30f0a68586adc85cb01e6cd000a9550baebc6874c13`|完整文档/定义|
|`docs/memory-kernel/m02/ADR-M02-001.md`|`a2f2f0eaff6ff9433c29c061fb00f6646174be2c0246619138db23490b3e2689`|完整文档/定义|
|`docs/memory-kernel/m02/M0.2_ACCEPTANCE_PLAN.md`|`c601b357e98115b225ab6510882e41b5db002a1952898592594a5c44db3c5e22`|完整文档/定义|
|`docs/memory-kernel/m02/M0.2_ARCHITECTURE.md`|`481800be027d2290c9794fa22806c8b8dbdb582ca17c47ddc50e026ae65d091a`|完整文档/定义|
|`docs/memory-kernel/m02/M0.2_DATA_MODEL.md`|`1280f6ac698a41841c520622809088961c997c67e880f3aecfa8d0030e19f61a`|完整文档/定义|
|`docs/memory-kernel/m02/M0.2_EVIDENCE_INDEX.md`|`fd607d672f4ed4ae77e36205421e09f568190878ebca80ab3b5b84b05cf13549`|完整文档/定义|
|`docs/memory-kernel/m02/M0.2_HANDOFF.md`|`cdf82d97d31bbb493f5e93a72422ef22d6b4ea671910a874483f8ffb05825cda`|完整文档/定义|
|`docs/memory-kernel/m02/M0.2_IMPLEMENTATION_REPORT.md`|`7d3ed6236e48490ddaf1d4e3ed26605217fbbf7498481512e228a251d7883ea1`|完整文档/定义|
|`docs/memory-kernel/m02/M0.2_REUSE_MATRIX.md`|`c76a742491a5895869eb3e17b840eb27640e4cd461435df7930ec1c644a17c07`|完整文档/定义|
|`docs/memory-kernel/m02/M0.2_SCOPE_AND_REQUIREMENTS.md`|`fe2d832c2da654a65af6755766dbe945d1fc8845b37c2f69cc9b189f41f5da73`|完整文档/定义|
|`experimental/p1/crates/sqlite/migrations/0001_foundation.sql`|`46ad10e396bbffbc5e3a42a931c140801efbb1a9aaefc01c5fe25295c8847d8d`|完整文档/定义|
|`experimental/p1/crates/sqlite/migrations/0002_auth_profile.sql`|`66c46a7129dc4308dc85a8f1911d4870266f98117d49309f55eb6a85dee3452c`|完整文档/定义|
|`experimental/p1/crates/sqlite/migrations/0003_auth_r1.sql`|`49351a54f4ac9822265c5ea67e097c33b48356d918025196ed114af9c73b9e31`|完整文档/定义|
|`experimental/p1/crates/sqlite/migrations/0004_memory_lab.sql`|`f9986844ebb285ad6bcc558086a927b2c94f781f3727a53699dc8528fc8c03b0`|完整文档/定义|
|`experimental/p1/crates/sqlite/migrations/0005_memory_m2.sql`|`4a00852756ea3cad82f148b80127d7197f9b897652579f6fb877d19aef14953d`|完整文档/定义|
|`experimental/p1/crates/sqlite/migrations/0006_persistence_lab.sql`|`780ad2080e884108934d3b2f6844fc035d3cb43ba75839046500a7da4810426c`|完整文档/定义|
|`experimental/p1/crates/sqlite/migrations/0007_local_keyvault.sql`|`81a8d58e8a00fef7e0bb82d77bc540ccf63124d24ba5556a85b0b49babbbf795`|完整文档/定义|
|`experimental/p1/crates/sqlite/migrations/0008_release.sql`|`2cccbe2c1421f5119f5e53d257a8ef6ed72af1a979b30d92af1caadd50abff48`|完整文档/定义|
|`experimental/p1/crates/sqlite/migrations/0009_output.sql`|`a90d8fe5acaff260fa36771e1c39541480ec2cc884134ea72da7c9cad078dba8`|完整文档/定义|
|`experimental/p1/crates/sqlite/migrations/0010_local_content.sql`|`88678456e70aec2ec369200e6bc64caebe7c7c6d9d536ffebcd361736788a135`|完整文档/定义|
|`experimental/p1/crates/sqlite/migrations/0011_object_recovery.sql`|`13aed47a9438d90ec116c90e8abe1eddc8ec9213a40aa6a2bc99629636e1df97`|完整文档/定义|
|`experimental/p1/crates/sqlite/migrations/0012_deletion_schema.sql`|`c2ee9577e84b5bfe863625f575c3afd41f5642709831630f85d18f3b3f37a234`|完整文档/定义|
|`experimental/p1/crates/sqlite/migrations/0013_intelligence.sql`|`ce4abb247b91baa9ae5de2de2d9968a82e73bfe463d4a3d01ab4e5bd564bbd08`|完整文档/定义|
