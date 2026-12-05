> R2 · 2026-12-05 · YM-M03-R2-DESIGN-REMEDIATION-001。直接基线 `e5e791bf5713dd6f0c20ef0db05fd62e3c0ff39e`。六项所有者决策 PENDING / NOT SIGNED，CODE NOT AUTHORIZED。

# ADR-M03-001 R2：当前授权候选、全工作量与可审计发布

状态：推荐，待D03/D04/D05/D06确认，NOT IMPLEMENTED。

保留元数据、授权先行、当前资格、固定Q、不透明cursor和正文独立guard。改变原“权威扫描+短事务即可有界”的不足：原始隐藏扫描/重复Evidence/SQL VM也必须计量；250ms busy不证明持锁界，2s不证明强制取消；每次成功页和重放audit均须容量预留，不能无限append。

推荐候选投影 A。权威独立枚举、双向恰一验证、启动和写者 fencing 由 [ADR-M03-004](ADR-M03-004-AUTHORITATIVE-CANDIDATE-COVERAGE.md) 约束。投影 B 留待 D04 明确签选，共享扫描的工作量和残余可用性风险随决策评审。

推荐首先研究计量可证明的单有界事务A；快照外计算+短写发布B仅在全部Q/权限/依赖generation/membership/registry版本witness可证明且最终核对时允许。当前witness覆盖未证，B默认不准入。超时只能请求合作取消；确认事务终态前保留连接及Owner安全排序权，不归池未知连接。

审计首版只推荐 small，无自动删除。规范链、独立锚及受控 Stop/Resume 见 [ADR-M03-003](ADR-M03-003-TRUSTED-AUDIT-TAIL-AND-CONTROLLED-RECOVERY.md)，容量与恢复物理准入见 [资源预算](M0.3_RESOURCE_BUDGET.md)。

游标使用提交前staged预留、DB审计COMMIT、提交后Registry激活再发布，链锁+revision CAS串行并发重放；成功重放每次新audit且同next，不允许分叉。审计提交、激活、传输和实际收件由 operationId 分别取证。崩溃使进程内cursor全部失效。自然expiry不变epoch也可使整链失效。完整语义见检索合同。

不采用全库TopK后过滤、无状态可读token、跨库auth预检查、跨页WAL读事务或FTS/Embedding。旧M2 token/DTO、P13 authority都不能被当成已满足新能力投影。实施证据须覆盖AT01..09/15..22/27..28/36..39；本轮未运行，不作性能/隔离证明。
