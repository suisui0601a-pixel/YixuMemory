# 忆序 · YixuMemory

Independent Long-Term Memory Infrastructure

Memory Kernel M0 已启动：[范围与路线](docs/memory-kernel/m0/M0_SCOPE_AND_REQUIREMENTS.md)、[架构](docs/memory-kernel/m0/M0_ARCHITECTURE.md)、[验收](docs/memory-kernel/m0/M0_ACCEPTANCE_PLAN.md)。M0.1 在私有合成测试装配中复用既有加密持久化、修订与重启能力；不是正式 Content Engine 或可部署服务，生产正文继续关闭。

M0.2 增加模型无关的候选提取边界、多标签与版本化评估、来源/断言区分、时间规范化及加密评估历史，见 [M0.2 范围](docs/memory-kernel/m02/M0.2_SCOPE_AND_REQUIREMENTS.md)与[验收映射](docs/memory-kernel/m02/M0.2_ACCEPTANCE_PLAN.md)。目前仍限 Windows NTFS 合成装配；确定性测试提取器采用有限规则，不声明通用自然语言理解或模型供应商接入。

P1 实验源码现位于 [experimental/p1](experimental/p1)，发布不等于生产验收。
参阅[实际能力与平台状态](docs/IMPLEMENTATION_STATUS.md)及[整合来源](docs/integration/20261122/README.md)。
当前没有可部署的正式记忆服务；生产正文仍关闭，REST/MCP/SDK/PostgreSQL 等未实现能力明确列出。

Version: `0.0.0-p0` · Architecture: `P0-Baseline-001`

独立开源长期记忆内核的首轮架构基线。当前交付为设计、数据契约与验收框架，**没有可运行的记忆服务**。不承诺消除 AI 遗忘，也不宣称未经测试的吞吐、安全或后端等价性。

## 阅读顺序

1. [架构](docs/ARCHITECTURE.md) 与 [领域模型](docs/DOMAIN_MODEL.md)
2. [生命周期](docs/MEMORY_LIFECYCLE.md)、[时序](docs/SEQUENCES.md)、[一致性](docs/CONSISTENCY.md)
3. [安全](docs/SECURITY_MODEL.md)、[兼容](docs/COMPATIBILITY.md)、[ADR](docs/adr/README.md)
4. [验收](docs/P0_ACCEPTANCE.md)、[独立审查风险](docs/RISK_REGISTER.md)
5. [同步制度](docs/SYNC_POLICY.md)、[Agent 规则](AGENTS.md)

## 本地验证（无需模型、数据库服务或真实记忆）

Python 3.12+：

```sh
python -m venv work/venv
# Windows: work/venv/Scripts/python；POSIX: work/venv/bin/python
python -m pip install -r requirements-dev.lock.txt
python -m pytest -q
python -m mypy checks tests
python -m ruff check .
python checks/security_scan.py
```

请在已激活的虚拟环境执行 pip 与检查。`tests/` 验证契约、反例及 SQLite 隔离探针，不是生产引擎的集成测试；后端、删除及授权验收仍有明确待实现项目。

所有数据示例均为合成数据；不上传真实聊天、密钥、数据库或环境文件。基线标签采用 `arch/p0-baseline-001`，与未来软件发布标签分离。

License: [MIT](LICENSE). 开源许可不意味着生产验收已完成。

## 自托管与 AI 接入设计扩展

部署目标覆盖个人电脑、NAS、VPS 和独立服务器，采用 desktop/container/server/postgres Profile。安装助手与记忆客户端分权；无模型模式无需第三方 LLM。符合未来许可条件的个人非商业使用永久免费、不限个人设备、无需官方注册/激活/周期联网或上传真实记忆；当前仓库仍为 MIT。

- [部署与七命令 CLI 契约](docs/DEPLOYMENT_CONTRACT.md)
- [REST、MCP、SDK 与合成接入](docs/AGENT_INTEGRATION.md)
- [自托管安全与恢复](docs/SELF_HOSTED_SECURITY.md)
- [设计检查与未来运行验收](docs/SELF_HOSTED_ACCEPTANCE.md)
- [ADR-008](docs/adr/008-self-hosting-agent-native.md) 与 [机器契约](contracts/deployment/README.md)

这些是架构、接口与合成测试，当前没有可安装发行包、CLI、服务或生产部署；CI 通过不等于实机部署通过。授权 PR #2 仍未实施。

## P0-SC 核心安全边界收敛（Proposal）

本轮只提案收敛 R1/R14，待独立审查：[删除范围](docs/DELETION_SCOPE.md)、[Payload 分类与加密](docs/PAYLOAD_PROTECTION.md)、[契约与 P1 运行门槛](docs/P0_SECURITY_ACCEPTANCE.md)、[ADR-010](docs/adr/010-deletion-scope-boundary.md) / [ADR-011](docs/adr/011-payload-protection.md)。Space 显式图删除仍须完成全部受控副本；跨 Space 来源/主体全面擦除明确拒绝。客户端 synthetic 不豁免全部生产内容加密，NoModel 可使用安全离线 key backend。当前只有设计与纯合成契约测试，无生产删除或密码实现。
