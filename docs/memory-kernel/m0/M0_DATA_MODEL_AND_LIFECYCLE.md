# M0 数据模型、时间与生命周期

本文件区分运行中关系与规划，不改变 P0 历史定义或 P10/P12 DDL。

| 实体 | 职责与关联 | 本轮状态 |
|---|---|---|
| Memory | Scope 内稳定 ID，当前 Revision 指针 | 复用 P10 实现 |
| Revision | 不可变版本、同 Memory parent、连续 number、独立 Payload | 复用 B2 实现 |
| Evidence | 来源与 generation，RevisionEvidence 关联 | 复用受控初始化和提交校验；不是来源采集服务 |
| MemoryLink | 多对多关系，带类型、来源、有效时间 | 设计；NOT IMPLEMENTED |
| MemoryIndex | 可重建的元数据/关联/检索索引，不能成为事实权威 | 本轮仅 ID 有序查询；复杂索引 NOT IMPLEMENTED |
| MemoryPolicy | 保护/重要性/到期/召回策略，删除须单独授权 | 设计；策略执行 NOT IMPLEMENTED |

新增 MemoryHead 是用例回执/元数据投影，不是新的持久事实。revision_number 是内容历史序号，knowledge_seq 是业务提交知识序；二者不等于 Memory.version。P0 Memory.version 的元数据 CAS 不被重新解释成 Revision.number。M0.1 内容 CAS 使用 expected_current Revision ID。

## 关系及原子性

```mermaid
flowchart LR
  Source --> Evidence
  Evidence --> RevisionEvidence
  RevisionEvidence --> Revision
  Memory -->|current_revision| Revision
  Revision -->|parent 同 Memory| Revision
  Revision --> Payload
  Payload --> Key
```

请求先完成既有 Tstage / Seal / 发布 / Tseal，再在 T1 原子提交 Memory、Revision、RevisionEvidence、Payload/Key 登记、Current、知识序、Receipt 和 Outbox。外部密文先发布不等于业务可见；事务失败留在既有保守对账机制中，不能自动猜成功。

已登记的 Evidence 可被多个 Memory 共享，不能因删除某个 Memory 将其视为私有附属内容。来源失效作用于所有依赖历史版本，不能用旧版本绕过当前检查。

## 生命周期

M0.1 实际执行：创建 → 当前读取 → CAS 修订 → 历史读取；重放返回同一已提交事实。历史记录不原地覆盖。

关联、合并、冲突识别、替代、失效、删除属于完整 M0 生命周期。已有 M2/B3 实验提供部分机制但不接成本轮公开服务；将在 M0.3/4 分别复用和验收。合并必须保留双方证据及替代关系，失效不等于物理删除，召回衰减不等于到期删除。

## 稳定 ID、时间、逻辑导出 v1（仅设计）

ID 使用现有不透明 UUID 字节与规范文本表示，宿主安全随机分配，不以数据库自增、主体或时间编码身份。既有顺序事件号不是跨设备实体身份。M0 不改变现有时间语义：业务有效时间与知识提交时间分开；本轮未新增时间查询接口。

未来导出头：format=`yixumemory.logical`, version=1，包含导出作用域、知识快照边界、必需能力、对象总数与内容摘要。记录使用稳定 ID，显式导出 Memory/Revision/parent/Current、Evidence/Source generation、关联及有效时间/知识时间，数值精度和 UTC 编码固定；未知必需版本拒绝。

内容仅以经过授权的加密转移包输出，密钥重封装须显式授权并绑定目标身份；禁止导出裸 DEK。导入先验证完整引用、版本连续性、授权及撤销状态，不能让旧对象、旧 generation 或已删除对象复活。备份不是迁移，恢复旧快照不是重新授权；缺乏恢复证据应拒绝。导出/导入执行器、备份及 PostgreSQL 本轮 NOT IMPLEMENTED / NOT TESTED，不提供可运行恢复命令。
