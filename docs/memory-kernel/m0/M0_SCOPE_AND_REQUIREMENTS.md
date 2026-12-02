# Memory Kernel M0 范围冻结

任务 YM-M0-KICKOFF-001，2026-12-03。依据项目所有者本轮授权冻结本功能批次；独立审查尚未完成。没有修改 P0、S2 审计结论、DG01、S4 或历史格式。

YixuMemory 是模型及服务商无关的长期记忆基础设施。Local 保持离线、自托管；设备迁移须保留来源、版本、关系、时间及权限，不通过云依赖换取可用性。

## M0.1 的可运行范围

本次交付是 **Windows x64 NTFS 合成数据研究装配**，不是安装包、服务或正式 Content Engine。正常产品装配仍为 NoContentRuntime。为避免再实现已经可靠运行的数据库与密码协议，M0.1 通过新增的 MemoryKernel / PersistentMemory 接口复用 B1/B2 内部引擎；SQLite 适配器及身份、正文构造器均位于 cfg(test) 私有模块，不能由 Cargo feature 打开。

| 编号 | 冻结要求 | 实现责任 |
|---|---|---|
| M01 | Memory 与首 Revision、Evidence 关联持久提交 | 复用 B1 原子提交与已登记来源 |
| M02 | ID 读取、指定历史版本、不覆盖历史 | 复用 B2 读取与修订 |
| M03 | expected Revision ID CAS；不同请求不能覆盖同一旧版本 | 复用 B2 事务校验 |
| M04 | 同身份同请求重放返回同一事实；不同正文冲突 | 复用 B1/B2 请求摘要与回执 |
| M05 | 关闭进程、持久 stop、重新启动、重新授权后读取并再修订 | 新 M0 三进程、两次重启测试 |
| M06 | 确定性元数据查询 | 新增授权对象枚举，ID 顺序，精确 ID 过滤，limit 1..100 |
| M07 | 无明文落盘、有效来源、当前授权与安全栅栏 | 原 W1/W2/AEAD 及 B2 最终检查；动态哨兵扫描 |
| M08 | 领域不依赖 SQLite、最小可替换存储端口 | domain / ports / application 新模块 |

Evidence 的生成来源由受控宿主在新 Realm 初始化时登记，Memory 提交必须关联真实已登记 Evidence；本轮不实现来源采集服务或面向客户端的 Evidence 签发。

## 完整 M0 与后续范围

工作/生活分类采用 Work、Life、Project、Preference、Event、Knowledge、Other；分类是可多选标签，不是授权 Space，也不能代替 Grant。M0.1 定义 Category 词汇，尚不持久化标签。多项目关联、跨分类索引在 M0.2/3；不宣称当前查询已经支持分类、关键词或向量检索。

M0.2：提取、分类、重要性、来源可信度与时间关系（先定义可测规则，不绑定模型）。
M0.3：授权范围内关联、跨分类检索、时间召回及版本化索引。
M0.4：冲突/合并/替代/失效、重要记忆保护、删除；先复用 M2 冲突与来源规则，后续验收。
M0.5：模型无关策略与统一模型适配器；不在 M0.1 加入 Agent 调度。

遗忘曲线只能改变召回排序/频率，不能触发物理删除。真实 KeyVault、生产认证、Native 输出、完整删除、备份恢复、完整快照抗回滚不因本轮通过而获得准入。

## 不可突破的边界

不改 P9/P10/P11/P12 DDL、Hash、Cargo.lock、W1/W2、S4 冻结资料；不开放 HTTP/IPC/CLI 正文；不运行 DG01 SQL 检查、Native 输出、A3/R12、服务注册、服务器或跨平台实验。不使用真实用户数据。S2 仍为 AUDIT INCOMPLETE。生产能力 NOT READY。
