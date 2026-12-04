> R1 · 2026-12-04 · 当前权威设计，原始设计保留于 Git `7be3a3b60bebdcfe400e7b16636df87d85efe2ea`；原独立复审未覆盖。六项决策 PENDING / NOT SIGNED，CODE NOT AUTHORIZED。

# ADR-M03-001 R1：当前授权候选、全工作量与可审计发布

状态：推荐，待D03/D04/D05/D06确认，NOT IMPLEMENTED。

保留元数据、授权先行、当前资格、固定Q、不透明cursor和正文独立guard。改变原“权威扫描+短事务即可有界”的不足：原始隐藏扫描/重复Evidence/SQL VM也必须计量；250ms busy不证明持锁界，2s不证明强制取消；每次成功页和重放audit均须容量预留，不能无限append。

推荐候选投影A：可信Owner同库维护完整授权候选域和generation/epoch/watermark；缺失/不完整/过期拒绝，更新与安全写同序；自然expiry需全链membership/最早Grant到期处理。代价为可信投影维护/覆盖证明和额外状态。共享扫描B成本低但隐藏负载可使可见查询成功变ResourceUnavailable，资源侧信道须D04明确接受；统一错误不等于消除差异。两者均无严格时延/全局可用性非干扰证明。

推荐首先研究计量可证明的单有界事务A；快照外计算+短写发布B仅在全部Q/权限/依赖generation/membership/registry版本witness可证明且最终核对时允许。当前witness覆盖未证，B默认不准入。超时只能请求合作取消；确认事务终态前保留连接及Owner安全排序权，不归池未知连接。

审计推荐固定容量A，原记录不自动删除，80%预警、双计数/字节拒绝阈值和独立Stop/Resume/恢复reserve。归档B仅研究，有可信连续档案及活动交接证明才可轮换，不直接删除。具体所有权、阈值、空间和取消合同以资源预算为准，所有者不签则不能编码。磁盘free值不是reserve硬证明。

游标使用提交前staged预留、DB审计COMMIT、提交后Registry激活再发布，链锁+revision CAS串行并发重放；成功重放每次新audit且同next，不允许分叉。崩溃使进程内cursor全部失效。自然expiry不变epoch也可使整链失效。完整语义见检索合同。

不采用全库TopK后过滤、无状态可读token、跨库auth预检查、跨页WAL读事务或FTS/Embedding。旧M2 token/DTO、P13 authority都不能被当成已满足新能力投影。实施证据须覆盖AT01..09/15..22/27..28/36..39；本轮未运行，不作性能/隔离证明。
