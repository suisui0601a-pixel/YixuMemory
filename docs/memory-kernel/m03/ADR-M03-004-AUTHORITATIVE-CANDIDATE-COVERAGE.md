# ADR-M03-004 · 权威候选覆盖与跨进程写入边界

YM-M03-R2-DESIGN-REMEDIATION-001 · 推荐候选投影 A，D04 PENDING / NOT SIGNED · PLANNED / NOT EXECUTED。此处 A/B 指候选来源，检索发布事务的 A/B 另由 D05 决定。适用于单 Realm、Windows NTFS、合成 P14。

<a id="f4-domain"></a>
## F4.1 固定 Q 的完整域和预期集合

投影只作为候选索引。定义单个已验证投影槽，键为 Realm/安装、Owner fence、Tenant/Space、Principal/Actor、固定 Q、当前策略版本、依赖写序和固定时钟采样。槽覆盖同一授权上下文的全部允许检索模式及普通/fiction 两域，先于类别、时间、seed、评分、分页过滤。不同上下文或 Q 需重新装配，未准备好时拒绝。可合并同键重建请求，不排队无限建立槽。

独立验证器经可信 P14 authority 接口在同一一致快照内构造 Expected；没有读投影、候选入口、投影索引、同源缓存、生产器 emitted keys 或它的摘要。按受信 schema 中枚举的基表，从完整 Realm 权威实体目录及提交根做主键有界顺序扫描，读至各自真实 EOF；以反向外键/归属及双向 typed ledger 检查孤儿、丢失历史和越界关系。直接从完整独立扫描建立参照关联；禁止从可见 seed、当前指针、检索索引或外部投影开始遍历。先验证全局共享结构，之后仅输出合格版本；确定局部损坏按检索合同排除并保留内部判据，共享或归属不确定即拒整个认证。Snapshot 在同一 Owner 写门中设定，Q 必须是可认证已提交前沿内的固定知识序。当前授权、来源生命周期和能力取同一快照当下状态及所捕获的时钟，不读取历史 Grant 当今天的权利。

|覆盖域|Expected 构造和恰一标识|
|---|---|
|Memory / Revision / Assessment|扫描同 Realm 全部身份及保留历史，按真实提交与 parent 还原 scope 和各个版本。Current/AsKnownAt 对每个 Memory 选 commit≤Q 的最新版本；History 保留所有≤Q 的合格历史版本；OneRevision 以真实归属版本定位，同样验证当前资格。模式/域/Memory/Revision 为唯一键；载荷绑定 revision_number、真实 commit、Assessment 版本、可见排序输入与所有依赖。禁止先排除新版本再选旧版本。|
|Evidence|读取每个版本与 Link 的全部引用，包括非 primary、第三方和重复跨对象引用；完整闭包带真实 Memory/Revision、role/slot、Evidence 版本和 generation、实际 Source 版本及 generation、逐引用授权依据。引用按所属 immutable 版本、role/slot 及规范引用键恰一，扇出所有访问收费。|
|Link|扫完整 identity/revision/引用历史。固定 Q 下当前边按 lineage 选最新再看状态；history 纳入历史版本并重验当前双端 history 权和原依据，扩展只消费当下资格完整的相应模式边。键含模式/域/LinkId/LinkRevisionId；邻接记录含方向/端点版本，按唯一的规范展开处理 RelatedTo 和有向两端，依据与冻结关联合同一致。无独立逐引用权时隐藏整边。|
|Grant / 能力 / Source|扫描可信身份、能力、逐对象 Policy/Grant、逐 Evidence useGrant 及 Source/SourceVersion 目录，不从候选反推检查集合。核验 revocation、自然 expiry、Actor/Principal、scope、用途、真实来源归属版本及当前有效性。逐候选确定保守最早到期，覆盖所依赖判据和会改变 membership 的已知定时边界（如存在延迟生效的装配）。缺少完整时间边界时不复用该槽。|
|Generation / 健康|从权威 Memory/Revision/Evidence/Source、Key/Copy/Deletion、Closing/EffectiveFence、目录和 Policy 取实际 generation、当前指针或失效状态。比对当下 fence 和快照版本。缺 generation 或依赖无法参加同库 guard 时拒准入。无权/不可用项目不得出现在合格投影，即使版本和水位一致。|

同一快照、同一 policy 语义由生产器用其候选构建路径生成 Actual，验证器独立决定覆盖并逐记录导出 Expected。比较两个规范有序流至双方 EOF。逐键、唯一性、标签、版本、归属、授权域、状态、全部 generation/witness、可见排序输入及依赖展开逐字段精确相同才通过。每条 Expected 恰一 Actual，且每条 Actual 恰一 Expected；任一侧提前 EOF、重复、额外、错版本、错权、错依赖或不可比对拒绝。两者可共享已冻结的授权谓词和规范编解码，不能共享候选枚举／选择路径。对照由权威 fixture 与差分负例验证，以免共用错误判据。

<a id="f4-fencing"></a>
## F4.2 写者清单与排他准入

可信 Windows 服务宿主是唯一数据库写 broker。可信安装固定服务私有 token/身份、路径锚点、NTFS volume/file identity 和封闭的代码入口清单。P14 目录及 DB、WAL、SHM、reserve、门文件和 proof 由专用服务或独立监督器 ACL 控制，禁止普通进程继承句柄、开可写句柄、替换或重命名父目录、走别名/hardlink/reparse 绕过文件身份。客户端及旧 profile 进程只有 IPC，工具、后台进程、插件和子进程没有写 token/原始连接。不得支持共享账户直接开库。验证实际 ACL、已存在句柄、受信路径和本机唯一服务装配；同 SID 的可执行主体须由受信宿主限制。管理员、内核、受信宿主和代码注入超出实验防护，身份隔离未经证明即拒绝服务。

独立监督器为同一安装保有以受信文件身份锚定的内核排他 admission handle，拒绝共享、删除和替换，贯穿检查、Active、Stop 和封存交接。第二个受管进程必须先取得该门，仍须独立锚 CAS 得到新的 incarnation；没有异常接管流程。每个内部数据库写事务再核对 Owner incarnation 和租约 fence 与独立装配的当前许可，使用私有连接入口和同库 fence 条件（无基于时间的自动租约接管），提交前复核其有效性。拥有旧连接、旧命令或过期 fence 的 Owner 拒写。门与写 token 的能力约束优先于同库水位；应用 Mutex、RealmOrder 或 SQLite writer 锁只提供受管步骤排序，不能证明排他。监督器失联或排他保证丢失立即封门，禁止 READY，旧句柄和未发布页撤销。受信宿主能力、NTFS 权限及门生命周期都是未来证据义务。

|所有写者族 / 入口|同步措施|
|---|---|
|M0.1 Tstage/Tseal/T1、恢复发布、Memory/Revision/current/所有 Evidence 写、M0.2 Assessment append|走唯一 broker；任何能改变 authoritative/健康状态的事务入口在本次写门内撤下 READY 槽，同事务推进依赖写序；失败也可保守维持 Invalid。|
|Link create/revise/deactivate、Evidence/Source/qualification 引用、typed commit/receipt/outbox|同上；幂等命中零业务写可以保留，必须先鉴权，不改变 F2。|
|Identity/Session/Principal/Actor、Scope、能力、Grant/useGrant 授予/撤权/更新|同上；变化前撤下对外服务槽。纯时间越过预计边界无需写事务，查询必须在准入和最终 guard 判定失效。|
|SourceVersion/Source 状态、对象/Key/Copy/Deletion generation、Closing/EffectiveFence、文件侧生命周期|必须通过同一 broker 和 W1/W2 保护。文件或外部动作开始前先关闭相关服务并耐久标为不确定/失效；完成后受控事务更新权威见证。未知结果保持阻断，外部无法参与排序或见证则拒该入口。|
|Outbox 消费、审计/尾根、checkpoint 等经评审不改候选的写入|仍走相同 broker 和 fence；只准已列入按表/作用白名单、无候选/权限/健康变化的操作，审计未知提交立即令整个 Owner 阻断。其他工作一律按相关写路径处理。|
|Fresh bootstrap、Stop/Resume、维护/重建、回收、管理 CLI、repair/import、备份恢复、直接 SQL、旧 schema 迁移|前三类只走受控状态机的准入窗口；维护先 Invalid 后验证并换槽。其他外部或未批准入口拒绝，禁止离线写回再原位开服。任何未来新增写入口无分类和覆盖证据不得装配。|

<a id="f4-states"></a>
## F4.3 安装、查询与失效

Boot/Restart 默认 Invalid；仅正常恢复且权威健康检查成立后可进入 Rebuilding。重建与独立扫描分别受专项预算，写者不能穿越快照：持同一写门或使用私有快照加安装 CAS，复核完整依赖写序、Q、fence、策略及时钟，任一变动弃掉暂存再按预算重建。任何方案均不得只凭未证明完整写覆盖的水位进 READY。发布前保存独立全量对照的成功证据和规范槽内容摘要，经同一门安装单个只读进程内槽，无可写持久投影缓存。完整核对成功是验证来源；摘要只绑定已验证内容，Epoch/watermark 只检测变化。元数据事务只读该不可变槽引用，装配身份和摘要绑定，查询和最终 guard 必须仍持同一 epoch/依赖写序/fence 并满足最早 expiry，且按照检索合同重验整链和真实逐项当前授权。禁止未验证成员、只对当前页验覆盖、丢弃坏成员后强认为完整。失效与查询可见性按写门线性化。

Invalid/Rebuilding/超过维护上限时新请求返回通用 ResourceUnavailable 或装配缺失时 CapabilityUnavailable；未恢复现有链拒绝 CursorInvalidated。确知 fence 丧失、越权写或共享状态未知则 RecoveryBlocked。各路径零行、无新 audit/next；禁止把部分槽当空页、禁止自动回退。计划用 AT-38 同水位缺项、自洽错摘要、错版本/权限、额外成员、跨进程写入与超预算逐项反证。详见 [独立维护预算](M0.3_RESOURCE_BUDGET.md#r2-候选-a-独立维护预算)。

候选 B 只留作显式选择。按相同固定 Q 和最新权限从权威完整域有界扫描，复用同一 broker/fencing、同一发布事务和全部请求计数，必须到真实 EOF，超预算零页。省去存储与后台重复比对，每次请求却需触碰隐藏成员/扇出并可能占用 writer 更久；相同可见集合可表现为不同成功率、可用性和等待。统一错误只隐去细节。A 保留维护全局拒绝、跨授权上下文和时间边界重建成本，也不具备严格可用性非干扰。若 A 的完整目录、预算或排他无证明，实验保持关闭，B 的代价、侧信道与独立验收须由所有者另签。
