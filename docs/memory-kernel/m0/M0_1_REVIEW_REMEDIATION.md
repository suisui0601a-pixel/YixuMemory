# M0.1 首轮独立审查修正

首轮固定 d8ea6c468debd41bf42bc9f93ee4751bae17e010 由指定 GPT-6.2 Astra Medium 独立上下文审查，结论 FAIL。三个发现来自源码分析，不声称独立动态复现。原报告在项目外证据目录保留，不追溯改成 PASS。

## 修正

1. 统一绑定 Session 的 realm/tenant/space/principal 与当前 Application 身份，范围投影使用实际已绑定身份。测试先证明其他主体/Space 确有可用 Grant 和可读对象，再验证不能借用此适配器。
2. 删除“先查 head，再将当前读取改为历史 ID”的做法。保留 None，将正文和 MemoryHead 放到 B2 的同一次最终受控借用中构造。原 B2 借用接口签名保留，委派新增私有方法；没有变更文件/加密/授权协议。
3. 元数据与提交后回执查询使用短 Immediate 保留区，构造结果时仍阻止其他连接先提交安全变更；最终复查到期与授权。不跨外部 I/O、不把写锁替代授权/对象/安全事件检查。SQL 保留区只负责将这些既有检查与结果构造按顺序完成。

新增三个测试以及原两个 M0 测试共 5 项。多连接元数据测试真实观察 SQLITE_BUSY → 结果形成 → 结束保留区 → 正常 Closing/EffectiveFence/Applied 撤权 → 新请求拒绝；解密后 Closing/撤权采用真实工作线程及 SQLite 连接。

当前/历史正文与头的一致性实际验证；任意合法第二 Writer 并发提交新 Revision 的专门交错 fixture 尚未建立，不把单 Owner 队列 CAS 或其他安全变更交错当成这个精确用例。当前选择不再由适配器分成两个初始快照，保留 B2 原有 current 指针最终比较。

## 失败证据

第一次新增并发测试直接改 authority，被原有 `authority requires effective fence` trigger 拒绝，说明夹具没有遵守原安全协议；未降低 trigger。修正夹具为完整 fenced Revocation 事务，知识序和业务 Outbox 不推进。该次工作线程异常造成 Barrier 等待，已核实仅终止本轮测试进程并保留日志及 PID/父进程证据；后续测试改用有超时的通道交接，防止工作线程失败无限等待。

证据脚本另有一次 GBK 控制台打印 CI 日志 BOM 的错误；CI 日志下载自身退出 0，原始日志完整保留，调整的是项目外证据脚本的控制台编码，不是产品或测试预期。

## 状态及剩余限制

修正后的本机定点 5 项已通过；workspace 默认 519 项、全特性 521 项通过（各排除同样 16 个条目，均包含文档编译探针及辅助入口，不按能力相加）。fmt、Clippy -D warnings、两种配置构建、Python 611+54、mypy、Ruff、59 个外部编译拒绝与 4 项依赖图检查均通过。锁文件 59 个 registry 包公告查询无命中。固定提交、CI 和第二次独立审查分别以最终交接证据记录，不沿用初次提交的 PASS。

查询目前仍会载入当前主体的全部授权目标，limit 限制返回数而非候选枚举成本；大规模部署前须进一步有界化，不作性能保证。

NoContentRuntime、DDL/Hash、Cargo.lock、W1/W2、历史审计不变。生产 NOT READY，S2 AUDIT INCOMPLETE，M0.2 尚未启动。
