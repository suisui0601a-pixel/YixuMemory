# M0.1 实施与本机验证

2026-12-03，YM-M0-KICKOFF-001。实现基于已接受 S3 `6c9b6e47fa25ca4b6aa6e65846c2113a386d0438`，新分支 `feat/memory-kernel-m0-20261203`。本报告记录实现方自验；固定提交的独立审查及 CI 是不同证据，不能由本报告签发。

**历史批次说明：以下表格为初次提交 d8ea6c4 的自验。独立审查随后判 FAIL，不能据此作为最终准入。修正及最终验证另见 M0_1_REVIEW_REMEDIATION.md；原始失败结论和日志均保留。**

## 结果与实际修改

新增领域投影和分类词汇、最小 PersistentMemory 存储端口、MemoryKernel 应用入口；新增私有复用适配器与两个 M0 测试。适配器实际调用已有 B1/B2 的 NTFS、DPAPI CurrentUser、AEAD、CAS、幂等、事务和 Owner 生命周期；没有重新实现加密、数据库 Schema 或恢复权限。

按新接口完成：创建 Memory/首 Revision/真实已登记 Evidence 关联，读当前与历史、修订、幂等重放、错误 CAS 拒绝、有序元数据查询。三进程两次重启后，原 ID 仍可读取；最终持久记录 stop=3、resume=2、Memory=1、Revision=2、Receipt=2、Outbox=2、knowledge_seq=2。子进程正文来自动态合成哨兵，持久化和子进程输出的 UTF-8/UTF-16LE 扫描无命中。

这证明合成纵向切片可以运行，不是正式产品、可安装服务或生产内容入口。Evidence 采集/签发、分类标签持久化、关联索引、导出/导入、PostgreSQL 仍未实现。

## 实际运行

平台 Windows x64 / C: NTFS；Rust/Cargo 1.99.1 Windows GNU；SQLite 3.54.1。复用已有工具链、缓存和 target，所有 Cargo 调用 locked/offline，jobs=1；未安装、升级、下载依赖或清理缓存。

| 检查 | 本机结果 |
|---|---|
| 新 M0 定点测试 | 2 passed，0 failed；含真实子进程重启 |
| workspace default | 516 passed，0 failed，16 filtered；含文档编译探针及辅助入口 |
| workspace all-features | 518 passed，0 failed，16 filtered；多出的 2 项是既有进程故障 fixture 测试，不是新增 M0 能力 |
| fmt | PASS |
| Clippy all-targets/all-features -D warnings | PASS |
| default / all-features build | PASS |
| Python P0 | 611 passed |
| 私有 Schema/OpenAPI 等契约 | 54 passed |
| mypy / Ruff | PASS（15 个类型检查源文件） |
| 外部 API / 依赖方向 | 59 个预期编译拒绝、4 项图检查通过 |
| 来源历史 | 171 个初始导入文件及双来源历史核验通过 |
| 源码/依赖扫描 | 边界与凭据模式检查通过；59 个 registry 包 OSV 公告查询 0 findings |

default/all-features 不是两倍独立覆盖。排除项严格沿用现有 Windows CI：Native 输出、专用 DPAPI pipe/cross-process singleton、Broker child；它们本轮 NOT TESTED。Linux/macOS/exFAT、物理断电、生产身份、A3/R12、Protected/强删除也均未获得验收。

执行命令：

```text
cargo test --manifest-path experimental/p1/Cargo.toml --locked --offline -p yixu-sqlite-foundation m0_kernel -- --nocapture
cargo test --manifest-path experimental/p1/Cargo.toml --locked --offline --workspace [--all-features] -- --skip ::output::native:: --skip dedicated_child_real_dpapi_pipe_and_cross_process_singleton --skip ::broker::tests::broker_child
cargo fmt --manifest-path experimental/p1/Cargo.toml --all -- --check
cargo clippy --manifest-path experimental/p1/Cargo.toml --locked --offline --workspace --all-targets --all-features -- -D warnings
cargo build --manifest-path experimental/p1/Cargo.toml --locked --offline --workspace [--all-features]
python -m pytest -q -p no:cacheprovider tests
python -m pytest -q -p no:cacheprovider experimental/p1/tests
python -m mypy checks tests
python -m ruff check .
python checks/security_scan.py
python experimental/p1/scripts/check_surface.py
python experimental/p1/scripts/audit_local.py
python checks/p1_provenance.py
```

方括号表示分别执行两条命令，原始日志记录精确 argv、退出码和逐秒磁盘采样。证据保存在项目外 `YixuMemory-M0-20261203`，不把数据库、包装密钥、机器路径或运行日志提交到公开源码。

## 失败记录与限制

早期一项新测试在持有独占 broker-lock 时调用泄漏扫描器未传持锁句柄，遇到 Windows sharing violation 32。修正测试调用，使用既有扫描器对受信持锁句柄的观察；未放宽 W1。失败工具输出转录与后续原始成功日志均保留。该早期命令没有文件形式的原始 stdout，证据明确标为转录而不是原始字节日志。

未更改原有业务测试断言，未修改受保护 DDL/Hash、Cargo.lock、W1/W2、NoContentRuntime 原有方法、S4 冻结文件及历史审计。S2 继续 AUDIT INCOMPLETE。进程内零化不构成绝对内存擦除，测试 Supervisor 不构成生产 ExitProof；本轮不证明完整快照抗回滚。

## 后续

固定提交后交由用户指定 GPT-6.2 Astra Medium 审查完整功能批次。报告形成时独立审查 NOT TESTED；不得将本机自验升级为独立 PASS。M0.2 依照范围文件另行冻结验收，本轮不自动实施。
