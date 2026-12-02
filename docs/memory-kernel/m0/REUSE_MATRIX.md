# P0/P1 复用盘点

基线 S3 `6c9b6e47fa25ca4b6aa6e65846c2113a386d0438`，包含公开 main `d9109f4f73362bfdee419843bb2fe92e5478235e` 的历史。原 D 盘 P0 checkout 陈旧，不覆盖或写入其数据库。本轮使用已有 C 盘干净 NTFS checkout 新建 M0 分支。

| 能力 | 事实位置 | 判定与复用 |
|---|---|---|
| 六层领域/一致性/时间/安全 | docs/ARCHITECTURE、DOMAIN_MODEL、CONSISTENCY、SECURITY_MODEL、adr | 已有设计契约；不重复制定 P0 |
| Memory/Revision/Evidence/CAS/幂等 | experimental/p1/crates/sqlite/src/auth/memory、auth/persistence/profile10 | 已实现有对应测试，仅实验装配；复用 |
| SQLite 内容持久化/随机 DEK/AAD | profile10/write.rs、dpapi、content_crypto | 已实现仅 Windows 受控实验；复用，不变更格式 |
| Current/History/重启 | profile10/read.rs、recovery.rs、read/tests.rs | 已实现有测试；本轮新增 M0 接口下的重启断言 |
| Knowledge sequence/Receipt/Outbox | profile10 与 M1/M2 | 已实现仅实验环境；沿用事务，不新增日志权威 |
| 双时态/知识快照/签名分页 | auth/m2.rs、auth/m2/tokens.rs 及 domain/temporal | 已实现仅实验环境，不在本轮提供新查询接口 |
| Conflict/Reopen | auth/m2/conflicts.rs、auth/m2/tests/reopen_tests.rs | 已实现仅实验环境，本轮保留回归，不重写 |
| PayloadStore/W1 | auth/persistence/winfs.rs | 实验 NTFS 受控文件层；复用，不增加准入承诺 |
| AuthContext/Policy | ports、auth | 受控测试签发；生产身份 NOT IMPLEMENTED |
| Marker/OwnerHealth | profile12/application/marker.rs | S3 固定限定 PASS；不改变、不混入 P10 数据库 |
| NoContentRuntime | application/src/lib.rs | 已实现 fail closed；保持 |
| MemoryLink/分类持久化/策略/复杂索引 | P0 契约及 M0 设计 | 仅设计 / NOT IMPLEMENTED；以后阶段 |
| 正式服务/REST/MCP/SDK/PostgreSQL | docs/IMPLEMENTATION_STATUS.md | NOT IMPLEMENTED，不借原型冒充 |
| 备份恢复/Protected/Native/生产删除 | 既有研究 | 未完成或 NOT TESTED；不获得准入 |

此表的“有测试”表示仓库有实际断言，不代表本轮已独立重跑；本轮执行及独立审查另列。S2 的历史来源审计仍 AUDIT INCOMPLETE，不能用本轮回归消除。
