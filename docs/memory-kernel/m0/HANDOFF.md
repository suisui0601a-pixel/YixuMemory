# M0.1 审查交接

入口：M0_SCOPE_AND_REQUIREMENTS、M0_ARCHITECTURE、M0_DATA_MODEL_AND_LIFECYCLE、M0_ACCEPTANCE_PLAN、REUSE_MATRIX、M0_1_IMPLEMENTATION_REPORT。

重点审查：

1. 新端口是否维持最小后端边界，而非重复实现已有事务。
2. 私有适配器是否实际复用授权、来源、加密与 CAS，是否泄漏到正常 all-features 装配。
3. 元数据查询的作用域、授权、排序和 limit 是否符合冻结语义。
4. M0 子进程是否真实重新打开密文和数据库、重新授权，是否保留 stop/resume 及 Unknown 拒绝语义。
5. 原保护文件及测试是否未变化；新正文是否只存在于受控进程内。

独立审查仅决定本轮合成切片，不关闭 S2 历史审计，不开放生产，不进入 DG01/S4、A3/R12，也不提前授予分类检索/导出/删除或 PostgreSQL 能力。

后续完整功能顺序：M0.2 记忆提取/分类/重要性 → M0.3 授权检索和关联 → M0.4 生命周期（复用 M2/B3 契约）→ M0.5 模型无关策略。每批先冻结可测范围、实施和自验、固定 SHA，再集中独立审查。
