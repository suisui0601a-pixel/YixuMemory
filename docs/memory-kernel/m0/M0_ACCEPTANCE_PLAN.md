# M0.1 验收计划

固定范围：Windows x64 NTFS、合成内容、真实 SQLite/DPAPI/AEAD、现有离线工具链。实现方自验与独立审查必须分开；不得按 default/all-features 将同一用例计为两种能力。

| 要求 | 直接断言及测试 |
|---|---|
| M01/M02/M04/M06/M07/M08 | `m0_kernel_reuses_encrypted_revision_cas_idempotency_and_metadata_search`：新应用接口创建、同请求重放、当前/历史正文、第二版本、旧 CAS 拒绝、不同正文幂等冲突、两个 Memory 排序、精确过滤、非法 limit/Scope/Principal、哨兵扫描 |
| M05 | `m0_kernel_three_processes_two_restarts_preserve_current_history_and_search`：三个真实子进程，每次正常关闭和 Supervisor wait；两次 resume；重启后新 Session 重新授权、正文比对、修订、历史与检索；最终 stop=3/resume=2/Memory=1/Revision=2/Receipt=2/Outbox=2/seq=2 |
| M03 | 复用 `concurrent_revision_requests_are_serialized_and_only_one_cas_commits`：并发逻辑请求竞争同一 expected revision，仅一条成功；单实例 Owner 排序，不宣称任意底层写连接可并行 |
| M07 复审修正 | `m0_bound_session_rejects_other_authorized_principals_and_spaces`：另一个确有合法 Grant 的主体/Space 仍不能借用当前适配器；`m0_metadata_reservation_orders_wal_revocation_and_rechecks_next_request`：第二 WAL 连接在结果构造阶段获得 SQLITE_BUSY，随后正常 fenced 撤权，下一请求拒绝；`m0_read_metadata_and_body_share_final_guard_and_deny_crypto_races`：当前/历史头与正文一致，解密后 Closing/撤权的真实并发提交拒绝返回 Record |
| 原有完整性 | 保留并运行原 B1/B2 原子关系、Evidence/Generation、故障、重启、撤权屏障测试，不降低断言 |
| 生产拒绝 | 原 NoContentRuntime 测试、check_surface 编译拒绝、正常依赖图；新端口不构成生产内容后端 |
| 兼容性 | P9..P12 DDL、Hash、Cargo.lock、W1/W2 零改动；P0 Python、私有契约、Schema、OpenAPI 回归 |

运行记录须保留完整 command、stdout、stderr、退出码、SQLite 版本、C 盘空间采样及最低值、固定 Git SHA。失败尝试同样保留。合成正文只做布尔相等断言，不打印正文；扫描 UTF-8 与 UTF-16LE，扫描范围是本轮实验目录及其子进程日志，不声称穷尽系统内存/OS 转储。

仓库 Windows CI 的 Native 输出排除项原样保留：`::output::native::`、`dedicated_child_real_dpapi_pipe_and_cross_process_singleton`、`::broker::tests::broker_child`。本轮不跑被排除实验，也不把其编译成功当作运行通过。

最低质量门：Rust fmt、Clippy -D warnings、default/all-features（上述排除有记录）、默认/全特性构建、Python P0/私有契约、类型/接口/依赖隔离与安全扫描。磁盘不足保留 NOT TESTED，不下载依赖或清理缓存换取结果。

实际执行结果填入本轮实施报告；未来独立 GPT-6.2 Astra Medium 审查固定提交，不以本计划或实现方自验替代。未完成独立复审时不得宣布独立 PASS；不自动进入 M0.2。
