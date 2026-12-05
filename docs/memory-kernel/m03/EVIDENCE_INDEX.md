# M0.3 R2 证据索引

YM-M03-R2-DESIGN-REMEDIATION-001 · 2026-12-05

## 输入身份与取证

R1-20261204-205854.zip 来自 2026-12-04 的独立复审交付。直接按 ZIP 成员原始字节读取八份文件，确认无重复、CRC 通过，对 manifest 列出的七个成员逐一计算 SHA-256 并全部匹配，同时与原交付目录的原件逐字节核对。manifest 依据自己的规则不自哈希，由本轮单独计算。审查内容来自交付原件，原包和成员未改。ZIP SHA-256 为 `33250d9bf93c019d7d079156cec69b9da01ba553857ccdc32facbb6fd3b4e7e2`。

|原始成员|字节数|SHA-256|结果|
|---|---:|---|---|
|M03_R1_ADR_REVIEW.md|3,904|`2996f48d8aa402facc44e105bb30da1bbf68bfd000b01887e4ef4563c16ef43f`|匹配 R1 manifest|
|M03_R1_AT01_AT39_TRACEABILITY.md|31,914|`e3cf8adb090a703feb49b985b34c963f8a735eb41c7d78f2a4125b256ab4c5f3`|匹配 R1 manifest|
|M03_R1_EVIDENCE_ACQUISITION_LOG.md|13,856|`ba054167895ac19760b5e2401c205d70ba3f9ebaa1de3cc663944fd25958c501`|匹配 R1 manifest|
|M03_R1_FINDINGS.md|3,484|`f534fd2ea2a898c548a2ed8793f61e5879f670d0f6c30f5b30a47898f492e79b`|匹配 R1 manifest|
|M03_R1_INDEPENDENT_REVIEW_REPORT.md|3,754|`95ad2070fc1fe3d943c8b8928f3f2f5ff9663351b3fd9d7bb5f9e7598ffc122f`|匹配 R1 manifest|
|M03_R1_MANIFEST.json|1,064|`439e52ce0833c1d76f15cfa52937c4c64419a0ef94b42df4060e6e3ff06e3847`|manifest 自身单独取哈希|
|M03_R1_OWNER_DECISION_REVIEW.md|1,928|`cc4396bfaf75c9ccfe8ad658b5efcee8e4b65911fd5ec7c33582a63d612e80aa`|匹配 R1 manifest|
|M03_R1_RESOURCE_RECALCULATION.md|2,883|`74c46e02817b94e54447e35981ace1f6df47270cc86b104eea775277eec62d47`|匹配 R1 manifest|

## 固定 Git 输入

|事项|Git 对象或分支|
|---|---|
|固定 R1，R2 唯一直接父|`e5e791bf5713dd6f0c20ef0db05fd62e3c0ff39e` · `docs/memory-kernel-m03-remediation-20261204`|
|R1 直接父、原 M0.3 设计|`7be3a3b60bebdcfe400e7b16636df87d85efe2ea` · `feat/memory-kernel-m03-20261203`|
|原设计父、M0.2 源码|`59b47597e06af2e560772256879844c5b01004d8`|
|阶段前服务器 main|`d9109f4f73362bfdee419843bb2fe92e5478235e`|
|R2 独立分支|`docs/memory-kernel-m03-remediation-r2-20261205`|

## 交付与验证

|交付|入口|
|---|---|
|修订结论与待证事项|[R2 报告](M0.3_R2_REMEDIATION_REPORT.md)、[最终报告](FINAL_REPORT.md)|
|审计、尾部与恢复|[ADR-M03-003](ADR-M03-003-TRUSTED-AUDIT-TAIL-AND-CONTROLLED-RECOVERY.md)|
|权威候选及写者|[ADR-M03-004](ADR-M03-004-AUTHORITATIVE-CANDIDATE-COVERAGE.md)|
|核心合同|[架构](M0.3_ARCHITECTURE.md)、[数据模型](M0.3_DATA_MODEL.md)、[检索](M0.3_RETRIEVAL_CONTRACT.md)、[关联](M0.3_ASSOCIATION_CONTRACT.md)、[范围](M0.3_SCOPE_AND_REQUIREMENTS.md)|
|问题与验收|[问题证据矩阵](M0.3_R2_FINDINGS_CLOSURE_MATRIX.md)、[验收计划](M0.3_ACCEPTANCE_PLAN.md)、[逐项追踪](M0.3_R2_AT01_AT39_TRACEABILITY.md)|
|准入与签署|[资源](M0.3_RESOURCE_BUDGET.md)、[所有者决策](M0.3_OWNER_DECISION_INPUT.md)|
|R2 提交文档 SHA-256|[SHA256SUMS.txt](SHA256SUMS.txt) 校验相对于同目录的原始字节，涵盖全部 R2 文档变更（清单自身除外）和两份关键冻结关联文档。|

提交后另取服务器 ref、提交父关系、路径差异和自动 CI 观察，随交付快照记录。R1 历史证据索引和 manifest 仍定位固定 R1 提交。任何未来验收证据键均为计划键。
