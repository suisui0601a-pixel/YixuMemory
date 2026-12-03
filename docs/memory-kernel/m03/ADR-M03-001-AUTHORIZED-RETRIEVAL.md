# ADR-M03-001：授权集合先行、元数据检索和短事务发布

日期2026-12-03。状态：**设计推荐，等待所有者确认及后续编码授权**。不改变已审 M0.2 结论。

## 事实与问题

1. M0.1 metadata_with 在短 Immediate 事务中逐目标取当前资格、限制100行并最终重验，但只提供 ID 查询，无分类/图/分页。
2. M0.2 有当前/历史 Assessment 与全部 Evidence 来源校验，具体适配器仍是私有合成装配；`authority` 没有能力名称，不能代替细分 Grant。
3. M2 有 snapshot/fingerprint/token/预算/最终检查合同，但在另一个不兼容的 Profile5；TokenAuthority 的 HMAC token 可读，不能直接用于隐藏全局序号的 M03 结果。
4. 现有 IndexRead 没有授权候选域字段，不能直接用全局 TopK+事后过滤满足 M03 隐私要求。

## 决策

- 继续使用现有 P0 名称及 LiveAuthorizationPolicy 的当前身份、expiry、epoch 语义。未来 P14 增加同库的最小能力/身份状态投影，与逐 Memory authority 取 AND；当前数据读取需 search/read/evidence.read，历史另需 history。关联修改还需 revise，见关联合同。
- 同一个 RealmOrder 处理所有资格变更；SQL writer lock 是该领域排序的实现手段，不是授权定义。任何外部连接写能力不得交普通调用者。
- 首版只提供元数据查询；授权先于过滤、排名、LIMIT、分页和邻居扩展，不暴露 hidden count/度数/原始 seq。分类、相关性及重要性不会授予权限。
- 用一次短事务完成 metadata snapshot 与发布；没有文件/DPAPI/输出 I/O；正文单条读取沿用原流程。当前源失效不能靠 old cursor/cache 绕过。
- Cursor/snapshot 为有界进程内随机不透明句柄；旧 Owner/epoch/过期即拒绝。不把随机 token 当授权或备份恢复证明。
- 索引端口继续是候选-only，但未来必须新增可选的**后端签发授权候选域**或证明 ACL-aware 完整性的请求，包含当前可见 refs、Q/generation/watermark、预算；不能仅把现有 IndexRead 直接暴露。M03 首版只用权威扫描，故不依赖此未来扩展。

## 替代方案与拒绝理由

|方案|未选理由|成本/失败条件|
|---|---|---|
|全库TopK后过滤|隐藏记录改变页长度、排名及next cursor|不能靠增加K消除|
|仅信IPC会话/authority.grant_ok|会话不证明当前业务Grant，P13没有细分能力|epoch/expiry/来源撤销可被遗漏|
|两个数据库分别查Auth和Memory|无法原子观察安全变更|不能用预检查冒充最终检查|
|长期WAL读事务跨页|阻碍回收且仍需当前权限；占用连接与旧状态|恢复/内存/权限不透明|
|完全无状态可读签名游标|可泄露全局seq/offset；历史token不能作为授权|首版选择短期registry而非新持久密钥体系|
|全文/Embedding|正文保护、删改一致性、tokenizer/模型资源与维护成本增加|无当前必要性，不引入依赖|

## 成本、限制与验证

短 Immediate 会序列化元数据检索和安全写，吞吐未测。按授权对象上限和deadline控制工作，不承诺硬实时；全局 epoch 变化使游标保守失效。没有严格时延/共享可用性非干扰证明。

实施门槛：AUTH系列差分测试证明隐藏对象不改变成功页形状/排序；多连接撤权、来源失效、Grant独立到期；伪造会话和只具read/no-search、无history、无evidence.read负向；原接口与NoContentRuntime编译隔离保留。能力投影须证明同库、当前epoch、不可由外部布尔值构造，否则不能发布合成成功路径。

官方背景：[SQLite isolation](https://www.sqlite.org/isolation.html) 支持短事务快照与单writer的实现依据；它本身不提供领域授权或文件副作用排序。该外部文档只支持数据库机制判断，不是本项目测试结果。
