# M0 架构与 ADR-M0-001

决策：2026-12-03；新增薄应用端口，复用已存在的加密持久化引擎。替代方案是新建明文 SQLite 核心或复制 P10；前者违反内容边界，后者重复事务、恢复和加密协议，均不采用。无需新依赖、格式或历史迁移。

```mermaid
flowchart TD
  D[domain: ID / Scope / MemoryHead / Category] --> P[ports: PersistentMemory]
  P --> A[application: MemoryKernel]
  A --> T[私有合成 SQLite 复用适配器]
  T --> B[B1/B2 Application / Engine]
  B --> S[SQLite P10: CAS / Receipt / Outbox]
  B --> W[W1 NTFS + W2 DPAPI + AEAD]
  N[正常 NoContentRuntime] --> X[CapabilityUnavailable]
```

箭头表示调用/装配关系，领域模块没有数据库依赖。PersistentMemory 的 Session、PreparedWrite、Record 是适配器关联类型；不把 IPC 声明变成身份，不把通用端口变成可用的生产 KeyVault。普通调用者不能取得私有 Adapter、Engine、DPAPI 或密钥。

## 接口与责任

- commit：受控宿主准备请求、Evidence、正文和可重放 Request ID；后端必须在提交事务内做当前授权、CAS、幂等及关系校验，应用层不以预检查替代事务。
- read：Memory ID + 可选 Revision ID。会话必须匹配装配身份及作用域，不能借用另一个合法主体的身份。保留 None 的当前读取语义，先授权、校验当前指针/来源/Generation，随后 W1 读取、DPAPI 解封、AEAD。B2 内部新增元数据交接方法，在同一次最终排序保护中构造正文及对应 MemoryHead；原 borrow API 委派该方法，原有检查不变。不允许损坏当前版本时回退历史。
- search_metadata：短 SQLite Immediate 事务内使用现有授权投影和安全事件 gate；当前有效授权目标按 ID 排序，精确 ID 过滤发生在 limit 计数前。结果形成后再次验证各项当前授权和到期条件，再结束事务。此 SQL 保留区不跨文件或密码 I/O。元数据结果构造在线性化点之前的撤权必须先提交并被检查；之后提交的撤权不能收回既有结果。只返回 MemoryHead，不做正文检索。不缓存旧 Grant。

元数据读事务不跨外部文件或 DPAPI I/O。正文读沿用 B2 的短事务 / 外部 I/O / 最终短事务；新增回执投影位于最后一段，不改变这些已审契约。

合成 Record 拥有 Zeroizing<String>，没有 Clone、Debug 或 Serialize。借用回调中的一次受控复制只存在进程内；不是生产输出许可，不能证明绝对内存擦除，也不能撤回已经借出的字节。正常应用没有这个具体 Record 或可用 Session 的构造入口。

## 复用与兼容性

适配器在现有 P10 私有测试模块下，不接 P12 S2/S3 删除协调器。P12 与本轮不共享数据库实例或自动迁移。P10 原有 stop/resume、Owner、nonce、账本摘要和当前授权继续有效；未知退出继续 RecoveryBlocked。新 M0 子进程模式仅使用既有测试 Supervisor，不是生产 ExitProof。

P10 装配采用受控单 Realm、已配置作用域、已登记 Evidence。它不能被扩大为完整多租户产品、生产安全文件准入、跨身份 DPAPI 或迁移恢复服务。未来正式后端必须另行实现同一端口并通过认证、文件准入、恢复和发布审查，而非直接导出本实验 Engine。

P10 的历史 Outbox action 固定为 MemoryCreated，修订也沿用这一字符串；本轮没有新增消费器，不能让未来消费器据此认定“首次创建”。必须结合不可变回执和 Revision.number，或在未来受审格式中使用明确的 v2 创建/修订语义；不得改写冻结 P10 来伪造兼容迁移。

## 后端替换

未来 PostgreSQL 适配器实现同一用例端口，独立验证 CAS、幂等、来源与事务。M0 不增加连接池、通用 SQL AST、多后端基类或新的数据库 Profile。逻辑导出契约见数据模型文件；Schema attestation 不等于恢复授权。
