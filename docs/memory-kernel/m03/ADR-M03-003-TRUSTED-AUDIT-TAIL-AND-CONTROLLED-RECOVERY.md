# ADR-M03-003 · 审计尾根与受控 Stop/Resume

YM-M03-R2-DESIGN-REMEDIATION-001 · 推荐，D03 PENDING / NOT SIGNED · PLANNED / NOT EXECUTED。适用于单 Realm、Windows NTFS 合成实验。资源门槛见 [资源合同](M0.3_RESOURCE_BUDGET.md#metadatareadaudit-r2-容量和物理准入)，运行证据见 [AT-37](M0.3_R2_AT01_AT39_TRACEABILITY.md#at-37)。

<a id="f3-record"></a>
## F3.1 安装身份、规范链与原子尾根

Realm UUID 由可信装配固定，独立保管者在 fresh-only 安装时分配不可重用的安装 UUID；两者、P14 格式包摘要及审计格式版本由安装登记绑定，早于本地初始化。旧目录、未知安装或已有登记不得走 fresh。审计序从 1 开始，跨 Owner incarnation 连续递增，绝不在 Resume 时重置，也不随业务知识序 Q 增加。空账本尾根 (count=0, seq=0, root=G)，G=SHA-256(ASCII("YM.M03.AUDIT.GENESIS") || 00 || u16BE(1) || Realm UUID || installation UUID || 32B P14 格式包摘要)。

审计链 V1 与 Stop Proof V1 均使用 SHA-256，不将哈希当签名。AuditRecordV1 是恰好 512B 的规范二进制，按下表从左到右连缀。UUID 为固定 16B 原始网络序，整数为无符号大端且 checked，UTC 毫秒为非负 u64，所有摘要 32B SHA-256。保留填充逐字节为零，未知版本、超界或非规范形式拒绝。UUID 为受控内部标识，无原文、查询词、来源名称或直接 locator。链 ID 为内部不透明 ID；next 缺失编码为 00 加 32B 零；存在为 01 加 SHA-256(固定 32B next 随机原始值)。所有文本域串都是 ASCII，终止 00 是一个字节。

|字段组（组内顺序固定）|字节|
|---|---:|
|version u16=1；Realm UUID；安装 UUID；auditSeq u64；Owner incarnation UUID；operationId UUID|74|
|Principal UUID；Actor UUID；Tenant UUID；Space UUID；chain UUID|80|
|Q u64；pagePosition u32（从 0 开始）；expectedChainRevision u64；授权末次采样 UTC ms u64|28|
|规范检索请求摘要；完整授权/依赖 witness 规范摘要；next presence u8 和 next 摘要|97|
|previousHash；169B 零填充|201|
|selfHash|32|

上表 selfHash 位于偏移 480。selfHash=SHA-256(ASCII("YM.M03.AUDIT.RECORD") || 00 || 原记录前 480B)。请求摘要使用检索合同规范请求字节；witness 摘要覆盖固定 Q、完整成员及排序键、每条实际授权依赖身份/版本和 generation、策略 epoch、最早 expiry 和 Owner fence。子编码作为 P14 版本化受信格式包的一部分，启用前必须固定字节及 golden；恢复用实际记录字节验证哈希，禁止重编码后掩盖非规范数据。序号、计数一致且不溢出。首条 previousHash=G，后续等于上一条 selfHash。

单可信写 Owner 的同一库事务依次校验当前尾根、授权 guard 与容量，插入唯一 (installation, auditSeq) 以及安装内唯一 operationId，并以预期旧 tail CAS 更新同库 count/seq/root。插入失败或 CAS 失败整体回滚；stage 不可见；提交未知阻断 Owner，隔离连接且零页。独立验证从 G 重走全部记录，核对身份、连续序、计数、哈希、operationId 唯一性及同库尾根；自报尾根仅供一致性比较。合法前缀即使重写本地 tail 仍可结构自洽。正向新页、空页、续页及每次重放均各用新 operationId，审计表示发布授权已提交，见 [检索合同](M0.3_RETRIEVAL_CONTRACT.md#r2-发布与客户端观察)。

<a id="f3-anchor"></a>
## F3.2 独立锚与交接

推荐以实验保管者作为第二可信主体。其服务、认证身份和持久附加日志在另一台受其独立管理的设备上，独立凭据、物理卷、备份和恢复域。服务按 Realm/installation 保持一个单调版本流，互斥 CAS，提交应先持久写入并独立读回，再提供经认证的最新状态。客户端通过可信装配的固定保管者身份建立鉴别会话，以一次性挑战读取当前头。签名旧副本、同目录标记、同一可回退卷、DB 自报摘要与本地缓存都不能替代在线最新读取。保管者不得回滚快照或从旧备份重新声称连续性；损坏、无法保证持久追加、身份/日志校验或版本不能确认即停用并返回不可用。实验须先验证该部署及失效路径；可移动本机目录不满足独立性。

状态只有独立登记的 Uninitialized、Active 和 Stopped。另有本地 RecoveryBlocked。状态 CAS 绑定前版本、安装/Realm、Owner incarnation、唯一转移 ID；重复只返回原结果，新请求不得覆盖不明转移。Stopped 额外绑定 Stop Proof 全字节 SHA-256、已关闭 DB 的字节数与 SHA-256、规范业务 ledger 根和前沿 Q、审计 count/seq/root、P14 格式包摘要以及独立监督器的本次受控退出证词。封存只允许一致的持久单 DB 影像，完成 checkpoint、关闭所有句柄，WAL 无未合并提交，SHM 非恢复输入；无法证明则阻断。封存测量与 Resume 的检查性读取均在 Owner gate 和稳定文件身份下，拒绝换路径、替换和别名。独立锚记录的是整个受控关闭点，活动期普通 DB 提交都发生在 Active 下，**不逐次推进锚**。

StopProofV1 按固定顺序序列化：ASCII 域串 `YM.M03.STOP` 加 00、u16BE(1)、Realm UUID、installation UUID、关闭 Owner incarnation UUID、对应 Active 的独立 u64BE 版本、一次性 Stop 转移 UUID、P14 格式包摘要、关闭 DB 的 u64BE 字节数与 SHA-256、业务账本 u64BE 前沿 Q 与根、审计 u64BE count、u64BE seq 与 32B 尾根。锚的 Stop Proof 摘要对这些原始字节做 SHA-256；监督器的认证证词额外绑定全部 Stop 元组和进程退出，不嵌入待哈希 proof。格式版本不同立即拒绝。独立日志版本用 checked u64；每次转移只增 1，溢出阻断。单次受控停止先完成同库关闭事务再做外部 CAS，中间没有原子跨介质承诺。

1. **Fresh / Resume 准入。** 在未开服务、Owner admission gate 已独占且无读写篡改窗口时读独立头。初次只能对预登记的空安装做一次 CAS。Resume 要求最新头为 Stopped，校验 Stop Proof、安装、格式及整个稳定封存影像，使用确认不会建 WAL/SHM 或写 DB 的只读路径验证业务双向账本与完整审计链。旧 cursor/snapshot 一律失效。随后 CAS 持久记录新的 Active 和 incarnation 并在线读回，才允许打开写门执行 Resume 内部事务。完成装配见证、投影校验和预算准入后才发布 Ready。任何一步未知均无 Ready。新 Owner 不继承旧 Active。
2. **Stop 进入。** 阻断新请求与 token 激活，排干已有交接、事务、文件操作，废弃所有 cursor/snapshot；必须能判定全部事务终态。保留 Stop 独占门。先提交并确证关闭所需本地状态，完整核对业务/审计、checkpoint/flush/close，生成固定版本 Stop Proof、将其耐久落盘并独立读回，计算关闭 DB 影像摘要。该步骤不用空余审计行。
3. **可证明正常退出。** 受信本地监督器在 Owner 外，持独占 admission gate 直到交接完成，持有实际进程对象，核对启动所登记 incarnation 与进程、已关句柄及证明，等待已承诺的受控正常退出。由监督器通过独立认证通道向保管者提交退出证词和 Stop 元组。仅保管者校验退出证词后 CAS Active→Stopped 并持久读回，监督器方可确认 Stop 成功、释放 gate。普通退出码或库内 ExitProof 单独均不足。监督器失效、锚结果不明，不能确认 Stop 成功且不得自动开新 Owner；只有保管者最新头及已验证的完整证词能消除锚回复丢失的不确定性。旧版本下无证据补写、离线合成证明、回退 DB 或清空 Active 均禁止。

<a id="f3-windows"></a>
## F3.3 故障窗口与可声明范围

|窗口|可观察持久事实及后续动作|
|---|---|
|建档/Resume 检查、Active CAS 前|Stopped 仍代表旧关闭点；确认整个关闭点未变且无人取得 Active 后才可重新验同一关闭点；Uninitialized 只允许空安装。|
|Active CAS 写中、读回失败或回复丢失|禁止开写门或宣告 Ready；未知则 RecoveryBlocked；如果锚已为 Active 且该尝试已退出，后继不得接管。|
|Active 已持久，Resume 本地写前、中、后，Ready 之前|任何退出都留下 Active；后继 RecoveryBlocked，包括没有 DB 变动的情况。|
|每次业务/audit 事务提交前、失败、已提交或提交不明|锚继续 Active；已知回滚无审计/无页；已提交记录保留且可以没有收件；提交未知即时锁存并禁止生成正常 Stop 证明，后继发现 Active 阻断。正常活跃服务只在已知提交后发布。|
|Stop 关门、drain、关闭 DB 提交、checkpoint、flush、关闭或写/读回 proof|任一步失败或未知都不得提交 Stopped，Active 或不可确认的锚使后继阻断，包括 DB 已提交但本地 proof 尚未写入的窗口。|
|本地 proof 已耐久，Owner 未正常退出，监督器未提交或独立锚写失败|本地材料可以自洽，权限仍为 Active 或未知；RecoveryBlocked。|
|独立 Stopped CAS 在写入/读回期间异常|不宣告 Stop 完成。查独立头仍 Active 或不可证即阻断；若保管者能确认唯一、持久 Stopped、完整正常退出证词和匹配内容，回复丢失已澄清，可走正常 Resume 校验。|
|Stopped 已证，后续本地篡改/截尾/旧库和旧证明一起恢复|恢复时比较最新独立锚及全量账本；任一绑定不符 RecoveryBlocked。揭示出差异时只报告差异，不能推断物理发生原因。|

结构完整性来自逐记录重算；受控 Stop 点的已提交审计尾来自独立 Stopped 的 count/seq/root 和封存 DB 绑定。若删除最后一条并同步回写本地根，结构可能过关，受控恢复仍会拒绝。当前活动 DB 的新鲜性只依赖实验独占持有的受信活动存储假设，Active 标记只阻止异常退出自动恢复，不能检测活动期存储回退。DB 与旧 Stop Proof 同时回退在保管者保持最新时可拒绝，若独立锚自身也被一致回退或可信身份被控制则超出威胁模型且可能无法检测。客户实际收件只能由独立客户观察证明。管理员/内核、监督器和保管者可信，排除活动期宿主替换和独立保管域共同回退。任何这些前提无法承诺时不得开放实验。首版放弃异常恢复、自动修复和无锚可用性。扩展到这些能力需独立设计、重新签署及另行验证。

原 R1 归档轮换为后续研究。P14 首版不轮换、不修剪链、不用 Stop 刷新记录额度，不用新安装冒充恢复。两次真实重启均需完成正常 Stop/Resume，满审计时使用专项物理预留和内部只读验证；业务检索仍因容量保持零页。
