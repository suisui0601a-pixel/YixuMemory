> R1 · 2026-12-04 · 当前权威设计，原始设计保留于 Git `7be3a3b60bebdcfe400e7b16636df87d85efe2ea`；原独立复审未覆盖。六项决策 PENDING / NOT SIGNED，CODE NOT AUTHORIZED。

# ADR-M03-002 R1：声明lineage、角色、不可变回执与 fresh-only P14

状态：推荐，待D01/D02/D06确认，NOT IMPLEMENTED。

保留RelatedTo/Affects/ContextFor、不可变LinkRevision、basis、CAS、统一知识序及独立P14；修订四项：

1. ActorAssertion与SourceSupported分离；endpoint_description不支持关系；SourceSupported必须有真实不可变SourceVersion及显式qualification。推荐首版仅ActorAssertion，双模式只是供所有者选择的条件合同。模型不自动升级来源事实。
2. 移除端点全局或actor端点唯一性，以新request新随机assertion lineage处理可见旧边/隐藏旧边/无旧边；RelatedTo交换完整端点元组但不合并identity，updates按显式授权LinkId。避免隐藏第三Evidence导致的不可见旧边冲突。
3. 第三Memory Evidence逐引用当前授权，或现有语义可表达的可信独立useGrant；仅scope evidence.read不够。无法表达独立grant时禁用该替代路径，要求C授权。
4. M03LinkRequestV2固定binary TLV涵盖expected current/basis/role/generation及全部语义参数；先当前身份及原依据授权，再receipt，同摘要直接返回原对外不可变投影，只有miss才做current/CAS。不因endpoint/Link推进重写receipt。

内部typed receipt保留规范请求与commit对应；对外最小投影不含seq、Evidence/Source/第三Memory标识、digest或请求字节。相同键不同规范字节冲突，跨Principal不借用。COMMIT未知只读对账；同T1全事实/指针/seq/receipt/outbox全回滚或全提交。

每个KernelCommit逐条匹配一个typed receipt，反向每receipt也匹配一个commit；数量相等不够。Memory/Link共享唯一连续seq，audit不推进业务序。P14完整M01/M02写读、Tstage/Tseal/T1/AAD/DPAPI/guard、schema/ledger/Stop/Resume集成尚未证明；不把设计可描述等于实施可行性通过。

P14独立fresh-only；P9–P13、旧Receipt、b3.rs、Cargo.lock、W1/W2和S4冻结不变，不自动迁移、不伪造Payload/旧WriteReceipt，不将LinkId塞进Memory AAD。可信schema期望外置于被检DB。两次真实正常重启和满audit安全Stop全部待实施。替代方案端点唯一键、关联塞正文receipt、两独立知识序、每Link强制改双Memory、外置图DB均拒绝，其泄露/格式/原子性或历史污染成本不可接受。
