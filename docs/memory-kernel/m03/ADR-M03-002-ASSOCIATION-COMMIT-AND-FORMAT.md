# ADR-M03-002：关联历史、统一提交序与独立格式

日期2026-12-03。状态：**设计推荐，未授权实施**。

## 决策

采用有限显式 MemoryLink + 不可变 LinkRevision，三种关系类型，scope内双端授权、实际 Evidence、basis Revision、CAS、幂等和历史。Memory 正文和关系主张不混为一张 Revision，关联不会产生独立Payload或裸密钥，不把正文AAD中的MemoryId替换为LinkId。

新增持久关系及 typed KernelCommit 必须使用独立 fresh-only P14，旧 P9–P13 原字节和算法均冻结。P14 对 Memory/Link 业务提交统一分配 tenant knowledge_seq，按类型双向核验回执，不伪造旧 WriteReceipt，不增加独立的“关联知识序”来冒充同一快照。只支持一个tenant/space的实验装配；跨Space提交顺序不是已具备能力。

知识seq分配、业务事实、当前指针、LinkEvidence、回执、Outbox均在T1；分类/关系请求内索引视图不新增异步提交点。Index只从权威记录构建，失败不能丢弃原始事实。读audit、安全epoch、incarnation分别保留原有职责，不混为业务提交。

## 替代方案

- 修改P13或把关联塞进正文receipt：违反格式边界/回执类型；拒绝。
- 两个独立seq拼成“全局历史”：会改变P0单tenant提交序定义；拒绝。
- 每次关联强制创建两个Memory Revision：污染内容历史与CAS，不是关系修订；拒绝。
- 外置图数据库：多库事务与部署成本不符合最小切片；拒绝。
- 任意自由关系字符串/理由：未定义语义和敏感内容存储风险；首版只接受有限类型+Evidence。

## 兼容与失败条件

不自动打开/迁移/复制旧实验库；不实现S4格式InspectionFile或DG01 SQL隔离。使用已授权的新隔离目录创建P14。新DDL/Hash/完整schema objects及Profile分派须另行在实施批次审查；本次没有可执行DDL或实际P14 Hash。

P14自己的schema/commit/receipt/ledger检验必须覆盖创建、Memory修订、Link修订、读、reconcile、Stop/Resume；缺一即不得宣称恢复通过。旧b3.rs生成器不可为支持P14而修改。原P13的正常两次恢复测试全部保留；未知退出不自动恢复。

Link读写使用现有memory.*与evidence.read语义组合，这是新用例的显式Policy映射，不自动扩大任何已有装配权限。没有来源采集、生产身份签发或模型自主写入。未来删除/导出必须纳入Link历史与Evidence引用，不能因本ADR宣称已经支持。

## 验收与成本

新格式的表/触发器和账本校验是本阶段主要实施成本；不增加第三方依赖。必须测试混合Memory/Link提交下seq连续与回滚不消耗、typed双向一对一、旧格式拒绝、原DDL/Hash字节一致、CAS单胜、回应丢失重放同结果、两次正常重启。实现需要破坏冻结接口或安全原语时先暂停，不为了满足设计表格绕过约束。

官方背景：[SQLite transaction](https://www.sqlite.org/lang_transaction.html) 说明事务生命周期；本设计要求显式检查COMMIT/ROLLBACK结果，不把SQL语句失败等同整个事务已回滚。
