## 变更

<!-- 一句话说明改了什么、为什么 -->

关联 issue：Closes #

## 验证

- [ ] `pnpm typecheck`
- [ ] `pnpm lint`
- [ ] `pnpm test`
- [ ] `pnpm build`
- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] 涉及界面：`pnpm test:e2e`
- [ ] 涉及性能：`pnpm test:perf`
- [ ] 手工验证步骤与结果：

## 风险与兼容性

- [ ] 不涉及数据格式 / IPC 契约 / 设置 schema
- [ ] 涉及，已附迁移与回滚说明
- [ ] 无新增联网、遥测或权限
- [ ] 已更新 CHANGELOG / 文档

## 截图或基准

<!-- 界面改动附前后对比；性能改动附命令与数字 -->
