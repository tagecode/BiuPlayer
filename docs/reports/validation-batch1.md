# Batch 1 验收证据：AUD-02 / AUD-11 / PL-03 / PL-08 / REL-07

日期：2026-11-30  
环境：macOS 26.5.1 (25F80)、Rust 1.99.1、Node 22.18、pnpm 10.11、Playwright 1.65.1（Chromium Headless 159）。

## AUD-02 损坏文件跳过

新增 `src-tauri/tests/queue_validation.rs::corrupt_file_is_skipped_for_next_playable_track`：

- `fixtures/audio/bad/truncated.flac` 调 `biu_audio::probe_path` 必须返回 `Err`；
- `fixtures/audio/m0/tone.flac` 必须解码成功；
- 队列放入 `[坏文件, 好文件]`，`AudioQueue::next_index()` 必须返回索引 1，且该轨可 probe 成功。

```
cargo test --manifest-path src-tauri/Cargo.toml -p biuplayer --test queue_validation
# 2 passed
```

说明：该用例覆盖“损坏解码失败 → 队列推进到可播放项”的核心逻辑；命令事件线程的自动跳曲仍由 `FailureTracker` 现有实现承担，未在 CI 中启动真实音频设备复现。

## AUD-11 播放控制延迟

新增 `src-tauri/crates/biu-audio/examples/control_latency.rs`，默认输出设备上加载 `tone.flac`，每项 100 次：

| 操作 | p95 |
|---|---|
| pause | 19.05 ms |
| play | 11.18 ms |
| seek_ms | 0.007 ms |
| set_volume | 0.002 ms |

```
cargo run --manifest-path src-tauri/Cargo.toml -p biu-audio --example control_latency
```

说明：这是 Player 核心调用到状态可见的延迟，不含 Tauri IPC 与 React 渲染；命令返回同帧快照，4Hz 事件只作兜底。100ms 预算有充足余量。

## PL-03 1 万条播放列表拖拽

`e2e/perf.spec.ts::playlist scroll and drag hold budget with 10k items` 在 Chromium + mock IPC 下：

- 10,000 条曲目，虚拟列表最多挂载 30 行；
- 3 秒滚动 **57.3 fps**；
- 首行拖到第 21 行耗时 **332 ms**；
- DOM 行数 `< 80`，滚动位移 33,029 px。

```
pnpm test:perf
```

## PL-08 队列 1000 项性能

`queue_validation.rs::queue_operations_stay_under_latency_budget_with_1000_items`：

- `replace` 1000 项：12.9 ms；
- `next_index` p95：75 ns；
- `jump` p95：20.7 ms（含 `player-session.json` 持久化）。

预算：replace < 50ms、next < 5ms、jump < 50ms，均通过。

## REL-07 SBOM 与来源证明

`.github/workflows/release.yml` 增加：

- `anchore/sbom-action@v0` 生成 `release/sbom.spdx.json`，纳入 `SHA256SUMS.txt`；
- `attest` 作业用 `actions/attest-build-provenance@v2` 对 checksums 资产签名，权限 `id-token: write` / `attestations: write`；
- `draft release` 依赖 `build + checksums + attest`。

验证命令：

```
gh attestation verify <asset> --repo tagecode/biu-player
```

已由 release run 46441447753 验证：`checksums` 与 `attest provenance` 均 success，`sbom.spdx.json` 进入 checksums 资产；`draft release` 因手动触发无 tag 而 skipped。

## 结论

AUD-02、AUD-11、PL-03、PL-08 的本机证据已补齐；REL-07 已由 release run 46441447753 验证 SBOM 与 attestation 作业成功。
