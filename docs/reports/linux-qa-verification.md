# Ubuntu 22.04 单元 / 集成 / E2E 测试验证

日期：2026-11-30（本机实测，23:02–23:18）
基线：`main` @ `0a34c6e`（验证窗口内仓库有并发提交，详见 §4 第 5 条）
执行：QA（三名并发 agent 分层执行，最后在主 HEAD 复跑）

## 结论

在该 Ubuntu 22.04 机器上：

| 层级 | 判定 | 摘要 |
| --- | :---: | --- |
| 前端单元测试（Vitest） | ✅ 完成 | 16/16 通过；`theme.ts`、`lyricsTiming.ts` 覆盖率四项均 100% |
| 前端静态门（typecheck / lint / 版本一致性） | ✅ 完成 | 全部退出码 0 |
| Rust 单元测试（7 个 test binary） | ✅ 完成 | 28/28 通过 |
| Rust 集成测试（13 个 test binary） | ✅ 完成 | 41/41 通过；`output_smoke` 1 个 `#[ignore]`（本机无声卡，属预期） |
| `cargo test --workspace` 全量门 | ✅ 完成（空闲复跑） | **69 passed / 0 failed / 1 ignored**；并发负载首次运行曾因性能预算用例 flaky 一次 |
| 浏览器 E2E（`pnpm test:e2e`，mock IPC） | ✅ 完成 | 9/9 通过，0 失败/跳过/重试 |
| 性能预算 E2E（`pnpm test:perf`，独立 config） | ⚠️ 本机不稳定 | UI-15 空闲 58.7fps 通过、负载下 54.7fps 失败；PL-03 在 52.7–56.7fps 间抖动（阈值 55） |
| 原生窗口 E2E（真实 WebView） | ⛔ 本平台未覆盖 | 脚本仅支持 Windows（`.exe` + msedgedriver）；本机无 tauri-driver / WebKitWebDriver |

**一句话回答**：该平台上的**单元测试、功能集成测试、浏览器 E2E 已完成并全部通过**；
**性能预算类用例**（批 1 新增的 PL-03 / PL-08 / UI-15 墙钟阈值）在 2 vCPU 无 GPU 的 VirtualBox 无头环境里接近阈值、受负载影响会抖动；
**真实 WebView 原生 E2E 在 Linux 上没有可执行脚本**（仓库现有实现为 Windows-only）。

## 1. 环境

| 项 | 值 |
| --- | --- |
| OS | Ubuntu 22.04.5 LTS，内核 `6.8.0-149-generic #149~22.04.1-Ubuntu` x86_64 |
| 机器 | VirtualBox VM，2 vCPU（Intel Xeon E5-2678 v3），7.8 GiB RAM，无 GPU |
| 会话 | `XDG_SESSION_TYPE=wayland`，`DISPLAY=:0`，`WAYLAND_DISPLAY=wayland-0`；Chromium 以 headless/软件渲染跑 E2E |
| 音频 | 无声卡（`aplay -l`：no soundcards found）→ 真实输出用例按设计跳过 |
| WebKit | libwebkit2gtk-4.1 2.50.4-0ubuntu0.22.04.1（Tauri 2 所需 4.1 已装） |
| Node | v24.22.3（CI 固定 Node 22，版本不完全一致，但全部用例通过） |
| pnpm / Rust | pnpm 12.21.0；rustc/cargo 1.99.1（与 `rust-toolchain.toml` 一致） |
| Playwright | 1.65.1，已缓存 Chromium 1255（headless shell） |

## 2. 命令与结果

| 命令 | 结果 | 退出码 | 备注 |
| --- | --- | :---: | --- |
| `pnpm typecheck` | PASS | 0 | `tsc --noEmit` 无错误 |
| `pnpm lint` | PASS | 0 | ESLint 无告警 |
| `pnpm test:coverage` | PASS | 0 | Vitest 2 files / 16 tests 全过；阈值文件 100% |
| `pnpm check:version` | PASS | 0 | 0.1.0 在 package/tauri.conf/Cargo 三处一致 |
| `cargo fmt --all --check` | PASS | 0 | |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS | 0 | 耗时约 5m16s（2 vCPU） |
| `cargo test --workspace`（空闲复跑） | PASS | 0 | 69 passed / 0 failed / 1 ignored |
| `pnpm test:e2e` | PASS | 0 | 9/9；负载下 58.9s，空闲 15.3s |
| `pnpm test:perf` | FAIL（阈值） | 1 | 见 §3.4；DOM/滚动/拖拽行为断言均通过 |
| `pnpm test:e2e:native` | 不可执行 | 1 | `missing .../biuplayer.exe`（脚本 Windows-only） |

证据日志（本地、gitignore）：`logs/qa-linux/frontend-unit.log`、`logs/qa-linux/rust-tests.log`、`logs/qa-linux/e2e.log`。

## 3. 分层细节

### 3.1 前端单元 + 静态门

- Vitest 5.1.2 / jsdom：`src/theme.test.ts` 11 例 + `src/lyricsTiming.test.ts` 5 例 = **16 passed / 0 failed**。
- v8 覆盖率（仅对阈值文件计）：`src/theme.ts` 行/分支/函数/语句 = 100/100/100/100（阈值 85/75/85/85）；
  `src/lyricsTiming.ts` = 100/100/100/100（阈值 90/85/90/90）。全仓 "All files" 行覆盖 1.97% 属预期（只对两个纯逻辑模块设门槛）。
- 非阻塞提示：Vitest 建议 jsdom 用 `pool: 'vmThreads'` / `isolate: false` 提速，不影响结果。

### 3.2 Rust 单元 + 集成

`cargo test --workspace` 共 20 个 test binary：

- **单元（7 个 binary，28 passed）**：`biu_audio` 3、`biu_core` 9、`biu_ipc` 0、`biu_library` 0、`biu_lyrics` 3、`biuplayer_lib` 13、`biuplayer` bin 0；
  其中 `biuplayer`（应用壳 crate）测试在 Linux 上可正常加载，**此前文档记录的 Windows `STATUS_ENTRYPOINT_NOT_FOUND` 问题不影响 Linux**。
- **集成（13 个 binary，41 passed / 1 ignored）**：`formats` 1（7 格式）、`probe_errors` 5、`catalog` 2、`migrations` 4、
  `playlists` 4、`scan` 6、`tag_formats` 2、`views` 2、`ipc.rs` 8、`lyrics.rs` 3、`mvp_workflow.rs` 2、`queue_validation.rs` 2；
  `output_smoke` 为 `#[ignore]`（真实声卡输出冒烟，本机无声卡）。
- 批 1 新增 `queue_validation.rs` 的 **AUD-02 损坏文件跳过**功能用例通过；同一文件的 **PL-08 1000 项延迟预算**用例见 §3.4。

### 3.3 浏览器 E2E（mock Tauri IPC）

`pnpm test:e2e`（`e2e/app.spec.ts`，Chromium headless，`webServer` 绑定 `127.0.0.1:4173`）：

| # | 用例 | 空闲耗时 |
| --- | --- | --- |
| 1 | shell 加载、导航、空闲播放条 | 2.0s |
| 2 | 960×680 布局无横向滚动 | 1.1s |
| 3 | 媒体库搜索过滤 + 播放联动 | 1.6s |
| 4 | 设置分类导航 URL/highlight | 1.5s |
| 5 | 三语切换 | 1.1s |
| 6 | 播放列表详情 | 1.3s |
| 7 | 主题切换持久化 | 1.3s |
| 8 | 首帧主题（无白闪） | 0.9s |
| 9 | 专辑艺术家详情页 | 1.2s |

结果：**9 passed / 0 failed / 0 skipped / 0 flaky**（含并发 cargo 负载导致 loadavg 峰值 ~10 的一次运行，仍全过）。

### 3.4 性能预算用例（独立于 CI 的墙钟阈值）

批 1 新增的三条“性能门槛”用例（`docs/reports/validation-batch1.md` 中的通过记录来自 **macOS 26.5.1**，不是本 Ubuntu 机器）：

| 用例 | 空闲/负载表现 | 判定 |
| --- | --- | --- |
| PL-08 queue 1000 项（Rust，`queue_validation.rs`） | 空闲复跑 3 次全过：replace 13.34ms、next p95 52ns、jump p95 17.67ms（预算 50/5/50ms）；并发 QA 负载下曾 50.4ms（jump）与 84.0ms（replace）触线失败 | 本机空闲通过；负载敏感 |
| UI-15 media library 100k 行滚动 55fps（Playwright perf） | 并发负载下 54.7fps FAIL；空闲复跑 **58.7fps PASS**（DOM 26 行、滚动 42480px） | 空闲通过；负载下临界 |
| PL-03 playlist 10k 行滚动 55fps + 拖拽 | 3 次空闲复跑：54.3fps FAIL、54.7fps FAIL、56.7fps PASS；DOM 30 行、滚动 31k px、拖拽 212–317ms（预算 2000ms）均通过 | 本机在 55fps 阈值附近抖动、不稳定 |

判断：这三条是**墙钟/帧率预算断言**，不是功能回归信号；在 2 vCPU、无 GPU、软件渲染的 VM 上，
rAF 上限本身就在 55–59fps 区间，fps 判定无法稳定通过。另注意 `output_smoke` 同样因无硬件被跳过。

### 3.5 原生窗口 E2E（未覆盖）

- `pnpm test:e2e:native` 在本机直接失败：`missing src-tauri/target/debug/biuplayer.exe`。
  `scripts/native-e2e.mjs` 硬编码 Windows 路径与 `msedgedriver`，WebDriver capability 也用 `ms:edgeOptions`。
- 本机 `tauri-driver` 与 `WebKitWebDriver` 均未安装（`webkit2gtk-driver` 未安装，apt 需要 sudo 密码，本会话不可用）。
- 因此 Linux 上**没有**真实 WebView 窗口的点击级 E2E；浏览器 E2E 的 Tauri IPC 是 mock，
  不覆盖原生窗口、托盘、文件对话框、系统拖放、真实音频输出。仓库现有原生冒烟见
  `docs/reports/windows-native-e2e.md`（Windows 8 项检查通过）。

## 4. 关键说明与限制

1. **功能层全绿**：单元（Vitest 16 + Rust 28）、功能集成（Rust 41）、浏览器 E2E（9）在最终 HEAD 全部通过；
   Rust 全量门空闲复跑 69 passed / 0 failed / 1 ignored。
2. **首次 Rust 全量门曾红**：三名 QA agent 并发（2 vCPU）时 `queue_validation.rs::queue_operations_stay_under_latency_budget_with_1000_items`
   出现 `jump_p95=50.4ms`（预算 50ms）与第二次 `replace=84.0ms`；空闲隔离复跑 3 次 + 全量门均通过。
   说明该用例的 50ms 墙钟预算对机器负载/IO 抖动敏感，**不适合作为普通 CI 门禁的硬阈值**。
3. **CI 潜在风险**：`ci.yml` 的 `check` 作业在 ubuntu-22.04 上跑 `cargo test --workspace`，会包含这条 PL-08 墙钟用例；
   `e2e` 作业只跑 `pnpm test:e2e`，**不跑** `pnpm test:perf`，所以 fps 阈值不进 CI。
   若要纳入 CI，建议改为相对基线/放宽阈值或标记为 bench 单独跑，避免 flaky。
4. **原生 E2E 缺口**：Linux 真实 WebView 未被自动化覆盖（tauri-driver 官方支持 Linux，但需要
   `webkit2gtk-driver` + Linux 版脚本，当前仓库没有）。如需要，可另开任务补 Linux native e2e。
5. **验证窗口内仓库有并发提交**：QA 启动时 HEAD 为 `d3e4df5`，期间批 1 提交（含 `queue_validation.rs`、新版 `e2e/perf.spec.ts`）进入工作树，
   最终以 `0a34c6e` 为主 HEAD 复跑了 Rust 全量门、Vitest 与功能 E2E；前端/功能 E2E 用例文件未变，结论不受影响。
6. **环境与 CI 不完全一致**：Node 24（CI 用 22）、VirtualBox 2 vCPU/无 GPU、无声卡；
   前端覆盖率门槛、Rust 功能测试不受影响，但 fps/音频类证据不可外推到真实硬件。
7. **未执行**：`cargo llvm-cov` Rust 覆盖率作业（本机未装 cargo-llvm-cov，未联网安装）；
   它只在 CI 的 coverage 作业运行，本报告不覆盖。
8. 工作树卫生：QA 未修改任何源码/配置；`git status` 仍只有验证前就存在的 ` M pnpm-workspace.yaml` 与 `?? tests/`
   （`tests/example.spec.ts` 是 Playwright 脚手架误生成文件，不在 `testDir: ./e2e` 内，未计入任何结果）。

## 5. 复现

```bash
# 前端
pnpm typecheck && pnpm lint && pnpm test:coverage && pnpm check:version

# Rust 单元 + 集成
cd src-tauri
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace          # 建议在机器空闲时跑，避免墙钟性能用例抖动

# 浏览器 E2E（Chromium 已缓存；首次先 pnpm exec playwright install chromium）
cd ..
pnpm test:e2e

# 性能预算（独立 config，非 CI 门禁）
pnpm test:perf
```

## 6. 建议

1. 把本报告作为 Ubuntu 22.04 的功能层验证证据（QA-03 / REL-05 的 22.04 部分）；矩阵是否改 ✅ 由负责人按“证据优先”原则决定。
2. 将 `queue_validation.rs` 的 PL-08 墙钟断言与 `e2e/perf.spec.ts` 的 55fps 断言改为**基准/软阈值**（或 `#[ignore]`/单独 perf job），
   避免在 2 vCPU CI runner 与低配 VM 上 flaky；性能数字保留在 `pnpm test:perf` 输出中作为证据。
3. 如需闭环 Linux 原生窗口 E2E：安装 `webkit2gtk-driver` + `cargo install tauri-driver`，为 `scripts/native-e2e.mjs` 增加 Linux 分支
   （WebKitWebDriver capability），再在流水线或手动冒烟中执行。
4. 真实音频输出（`output_smoke`）仍需有声卡机器补测；本轮 Ubuntu 为无声卡 VM。
