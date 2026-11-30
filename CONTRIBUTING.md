# 参与贡献

感谢你愿意改进 BiuPlayer。这个项目优先保证**本地优先、离线可用、数据自主**，
所有贡献都应尊重这三条底线。

## 先读这些

- [README.md](README.md)：构建与运行
- [docs/Arch.md](docs/Arch.md)：架构与 crate 边界
- [docs/USER_GUIDE.md](docs/USER_GUIDE.md)：用户可见行为
- [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)：社区行为准则

## 开发环境

| 依赖 | 版本 |
| --- | --- |
| Node.js | 22 |
| pnpm | 10 |
| Rust | 1.99.1（`rust-toolchain.toml` 已固定） |
| Tauri 2 系统依赖 | 见 README 的“环境要求” |

```bash
pnpm install
pnpm tauri dev
```

## 提交前必须通过

```bash
pnpm typecheck
pnpm lint
pnpm test
pnpm build

cd src-tauri
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

涉及界面时再跑：

```bash
pnpm test:e2e
```

涉及列表性能时：

```bash
pnpm test:perf
```

## 代码约定

- Rust：`cargo fmt` + clippy `-D warnings`；错误用 `thiserror`，IPC 错误用 `CommandError`。
- TypeScript：strict；不要绕过 `src/bindings.ts` 手写 IPC 类型。
- 前端文案必须走 `src/i18n.tsx` 的 `t()`，三份资源同时补齐。
- 用户数据目录、SQLite schema、IPC 契约的改动必须同步文档与迁移测试。
- 不引入遥测、账号、后台联网；新增网络请求必须在 PR 中说明理由。
- 不提交密钥、签名文件、个人路径或受版权保护的音乐。

## 提交与 PR

1. 从 `main` 开短分支，分支名如 `fix/scan-resume`、`feat/queue-drag`。
2. 提交信息用 Conventional Commits：`feat(library): ...`、`fix(player): ...`、`docs: ...`。
3. 每个提交保持可构建；不要在一个 PR 里混入无关重构。
4. 使用 DCO 签名：

   ```bash
   git commit -s -m "feat(library): add playlist sort"
   ```

   即提交信息末尾包含 `Signed-off-by: Your Name <you@example.com>`。
   本项目不要求 CLA。
5. PR 描述填写模板：变更、测试命令、截图/基准、风险、CHANGELOG。
6. 至少一个维护者 review；CI 全绿后合并。

## Issue

- Bug 请附版本、系统、安装方式、复现步骤、期望/实际、诊断包或日志。
- 功能请求请先说明使用场景，不要只给实现方案。
- 安全问题不要开公开 issue，见 [SECURITY.md](SECURITY.md)。

## 文档与翻译

- 用户文档在 `docs/`，产品/架构文档也在同一目录；改动行为时同步更新。
- 界面文案在 `src/i18n.tsx`，新增 key 必须同时补 `zh-CN`、`zh-TW`、`en`。
- 翻译 PR 可以只改语言资源，但不要改动 key 名。

## 发布

发布由维护者执行，流程见 [docs/RELEASE.md](docs/RELEASE.md)。
版本号、CHANGELOG、tag 和产物命名必须一致。
