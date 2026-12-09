# BiuPlayer MVP 验收矩阵（51 项 P0）

> 归档日期：2026-11-25（第四轮：代码类缺口闭环）
> 复核：2026-11-30（第七轮：关闭 AUD-02/11、PL-03/08、REL-07，41✅ / 10🟡 / 0⛔）
> 复核：2026-12-01（第九轮：关闭 REL-08，43✅ / 8🟡 / 0⛔）
> 复核：2026-12-01（第十轮：REL-03 补升级复验，UI-15/NET-04/SYS-10 补证据，状态不变）
> 复核：2026-12-04（第十一轮：关闭 UI-15，44✅ / 7🟡 / 0⛔）
> 复核：2026-12-04（第十二轮：NET-04 24h 采样补证，状态不变）
> 复核：2026-12-04（第十三轮：v0.1.1 正式发布，REL-03 对发布产物复验 11/11，状态不变）
> 复核：2026-12-09（第十四轮：对照 Mvp.md §7.5 复核完成度，修正门禁表与 v0.1.1 状态描述）
> 复核：2026-12-09（第十五轮：关闭 NET-04，提权 pktmon pcap + ETW 进程归属，45✅ / 6🟡 / 0⛔）
> 对应文档：`docs/Mvp.md` §3 验收口径、§7.5 发布门禁  
> 状态口径：✅ 达标（有自动化或本地复验证据）；🟡 部分达标（代码完成或仅静态验证，仍有明确缺口）；⛔ 未达标

## 汇总

| 模块 | 项数 | ✅ | 🟡 | ⛔ |
| --- | ---: | ---: | ---: | ---: |
| AUD 播放 | 6 | 5 | 1 | 0 |
| PL 列表/队列 | 7 | 7 | 0 | 0 |
| LIB 媒体库 | 5 | 5 | 0 | 0 |
| TAG 标签 | 1 | 1 | 0 | 0 |
| LRC 歌词 | 3 | 3 | 0 | 0 |
| UI 界面 | 6 | 5 | 1 | 0 |
| SYS 系统 | 2 | 1 | 1 | 0 |
| DATA 数据 | 3 | 3 | 0 | 0 |
| SET 设置 | 3 | 3 | 0 | 0 |
| I18N 国际化 | 1 | 1 | 0 | 0 |
| NET 隐私 | 1 | 1 | 0 | 0 |
| REL 发布 | 9 | 6 | 3 | 0 |
| QA 质量 | 4 | 4 | 0 | 0 |
| **合计** | **51** | **45** | **6** | **0** |

## 明细

| ID | 验收要求（摘要） | 状态 | 证据 / 复验方式 | 剩余缺口 |
| --- | --- | :---: | --- | --- |
| AUD-01 | 7 格式解码 | ✅ | `cargo test -p biu-audio --test formats`（7/7 probe 通过）；`cargo test -p biu-audio --test output_smoke -- --ignored` 默认设备真实播放 0.3s 通过（修复 U8 配置选择，见 `docs/reports/windows-audio-smoke.md`） | 扬声器听感未人工验证 |
| AUD-02 | 文件头探测 / 损坏容错 | ✅ | `tests/probe_errors.rs` 5 例；`queue_validation.rs` 用 `bad/truncated.flac` + 好文件验证 `probe_path` 失败后 `next_index` 推进并可解码；见 `docs/reports/validation-batch1.md` | 命令事件线程的自动跳曲未在真实音频设备复现 |
| AUD-04 | 设备枚举/切换/拔出 2s 回退 | 🟡 | `player_set_device`、`recover_output`、前端 `device_lost` 提示；真实设备枚举/播放冒烟通过 | USB 真机拔插未测 |
| AUD-11 | 播放控制 ≤100ms | ✅ | `examples/control_latency.rs`：pause p95 19.05ms、play p95 11.18ms、seek/volume <0.01ms（n=100，默认设备） | 不含 Tauri IPC 与 React 渲染 |
| AUD-16 | 4 模式 + 重启保持 | ✅ | `queue.rs` 模式单测；`Session.mode` 持久化，`persists_queue_for_restart` 断言恢复为 `Shuffle` | 重启后自动继续播放由 A1-05 的 `resume_on_start` 控制，属另一项 |
| AUD-20 | 连续 3 坏文件不卡死 | ✅ | `FailureTracker` + 单测 `skips_two_bad_files_and_stops_on_the_third`、`a_successful_track_resets_the_failure_streak`；日志含 `stopped after three consecutive playback failures` | — |
| PL-01 | 多列表 CRUD/排序/持久化 | ✅ | `playlist_*` 命令 + `tests/playlists.rs`；播放列表页「名称 A→Z / Z→A / 默认顺序」排序并写回 `sort_order` | 无按创建时间排序 |
| PL-02 | 文件/文件夹/拖放/右键/命令行添加 | ✅ | 拖放（多目录一次性 `libraryScanStartMany`）、目录选择器、「添加文件…」多选 `libraryImportFiles`、曲目右键加入播放列表、`--playlist` 命令行、单实例转交 | — |
| PL-03 | 拖拽排序/多选/批量/撤销 | ✅ | `e2e/perf.spec.ts` 10k 播放列表：57.3fps、拖拽 332ms、DOM 行数 30；见 `validation-batch1.md` | mock IPC，非原生拖放 |
| PL-05 | 7 列排序 + 恢复手动 | ✅ | 标题/艺术家/专辑/添加时间/时长/路径/手动 7 个排序键，后端 `list_tracks_sorted`；手动排序持久化 | 窄屏（<1100px）隐藏添加时间/路径列，属响应式取舍 |
| PL-06 | 即时过滤 + 拼音 | ✅ | `librarySearch` 即时触发；`bench_100k` p50 32ms/p95 44ms | — |
| PL-08 | 队列下一首/插播/调整/清空/重启恢复 | ✅ | `queue_validation.rs` 1000 项：replace 12.9ms、next p95 75ns、jump p95 20.7ms | 未测 10k 队列 |
| PL-11 | 10 万虚拟滚动 ≥55fps | ✅ | `Library.tsx` 与 `PlaylistDetail.tsx` 均窗口化；`pnpm test:perf` 10 万行实测 60.0fps、DOM 26 行 | 播放列表页自身 1 万行未单独跑 fps |
| LIB-01 | 多目录/递归/排除/隐藏/重扫 | ✅ | `is_hidden` 读 `FILE_ATTRIBUTE_HIDDEN` + `notify` 监听增删改增量索引；`scripts/lib01-windows-acceptance.ps1` 4 项检查通过（新建 459ms、删除 444ms、隐藏文件/目录不索引）；媒体库页监听 `library:changed` 自动刷新；见 [lib-01-windows-validation.md](lib-01-windows-validation.md) | 无 `library.watch` 开关 UI；`clean_missing` 仍为空；离线删除需全量扫描发现 |
| LIB-02 | 全量+增量/进度/暂停/继续/断点 | ✅ | `scan_bench` 1 万 11.35s、重扫 0.54s；暂停/继续单测；取消后 UI 可直接「继续」并从 `session.status.root` 续扫 | 仍为每文件一个事务（1 万条 11.35s 已低于 60s 目标） |
| LIB-04 | 7 视图 + 分页/虚拟 + 占位封面 | ✅ | 歌曲虚拟滚动；专辑/艺术家/专辑艺术家/流派/年代/文件夹列表分页加载（`useLoadMore`，每页 120）；专辑艺术家由 schema v5 `album_artist` 聚合 | 列表命令层无 limit/offset，分页在前端 |
| LIB-06 | 搜索 + 拼音 + 10 万 ≤100ms + 高亮 | ✅ | FTS5 + bm25，`bench_100k` max 56ms；拼音查询整行高亮（`isPinyinQuery`），中文按字面高亮；搜索行已补齐 artist/album | 高亮为整行而非拼音音节定位 |
| LIB-11 | WAL/迁移/幂等/崩溃可恢复 | ✅ | `tests/migrations.rs`；强杀进程后 integrity ok | — |
| TAG-01 | ID3v1/v2/APEv2/Vorbis/MP4/WAV | ✅ | `cargo test -p biu-library --test tag_formats`：6 类容器写入后扫描回读（含中文标题/艺术家/专辑与 albumartist）；ID3v1 用 Latin-1 ASCII | ID3v1 无 albumartist、无法存中文（格式限制） |
| LRC-01 | 标准/增强/多标签/offset | ✅ | 解析单测 + `[offset:-200]` → 800ms；`activeLineIndex` 边界/偏移单测；播放页 100ms 插值，offset 生效 | 误差上界由 100ms 插值决定，未在真机音频上抽测 |
| LRC-03 | 同名 .lrc + GBK/UTF-8 | ✅ | `biu-lyrics` 3 单测 + 占位不阻塞 | — |
| LRC-05 | 滚动/高亮/点击跳转 | ✅ | `scrollIntoView` + 行按钮 `playerSeek` | 无 GUI 点击自动化 |
| UI-01 | 侧栏/播放栏/折叠/调宽/持久化 | ✅ | `Shell.tsx` + `settingsUpdate`；min 760×520；`docs/reports/assets/mvp-fixes/light-800.png` 为 800×600 基线；Windows 原生 WebDriver 在 960×680 实测 `scrollWidth == innerWidth`（`docs/reports/windows-native-e2e.md`），Chromium 侧有 960×680 回归用例 | 800×600 仅截图，无自动化断言 |
| UI-03 | 浅/深主题 + 跟随系统 + 无白闪 | ✅ | 浅色变量补齐 + 首帧内联脚本（记录 `__biuThemeBoot`）；E2E `theme is applied before the bundle paints` 断言首帧为 light 且背景 `#f6f7f9` | 未做 500ms 内逐帧采样 |
| UI-08 | 无边框/置顶/透明度/尺寸记忆 | 🟡 | frameless/置顶/原生透明度；`restore_saved_position` 补位置恢复，单屏实测见 `docs/reports/ui-08-single-screen.md` | 双屏 150% 未测 |
| UI-09 | 托盘菜单/关闭到托盘/状态同步 | ✅ | `tray.rs` 六项菜单 + tooltip 同步 + 三语 | — |
| UI-12 | 文件/文件夹拖放 + 高亮 | ✅ | `onDragDropEvent` + `.drop-overlay`；多目录一次 `libraryScanStartMany` | — |
| UI-15 | 动画 60fps、CPU ≤3% | ✅ | `pnpm test:perf`（生产构建、10 万行）：滚动 60fps、DOM 行数 <80；release 版 18 分钟采样 CPU 均值 0.65%、峰值 1.0%、工作集 46.4MB 持平；2026-12-03→04 通宵 **8.24h 连续播放**（列表循环）495 次采样：CPU 均值 0.70%、峰值 1.1%、工作集 45.5–47.8MB 有界波动、私有内存 20.0→21.9MB、线程 45–53、句柄 479–491、无未响应/无 WARN/无崩溃，见 [windows-round2-verification.md](windows-round2-verification.md) §2 | 未叠加扫描/滚动混合负载；音频为 10 分钟正弦 WAV + 3 个短样例，非真实音乐库 |
| SYS-02 | 单实例 + 参数转交 | ✅ | single-instance 插件 + `startupArgs` | — |
| SYS-10 | 便携模式 + 拷机恢复 | 🟡 | 设置 → 数据可勾选便携模式（`portable_flag_set` 写/删 `portable.flag`），并显示当前数据目录；便携目录同机拷贝后启动可载入 4 首曲目并恢复播放位置（[windows-round2-verification.md](windows-round2-verification.md) §4） | 跨机未实测；曲目 `path` 为绝对路径，目标机路径不同需重扫 |
| DATA-01 | 三平台目录 + 卸载不删音乐 | ✅ | `paths.rs` + 单测 | — |
| DATA-02 | settings 原子写 + 损坏备份 .bak | ✅ | `replace_file` + `settings.json.bak` + 单测 | — |
| DATA-03 | 迁移 + 回滚 + 迁移前备份 | ✅ | 各版本事务 + `library.db.bak` + 4 测试；打开失败自动从 `.bak` 还原（`SchemaTooNew` 除外） | 还原为整库覆盖，非增量修复 |
| SET-01 | 8 分类 + 仅显示已实现 + 需重启标注 | ✅ | 移除 gapless/crossfade/density/reduceMotion；“需重启”badge | — |
| SET-02 | 主题/音量/设备即时生效 | ✅ | 即时 `applyTheme`/`settingsUpdate` | — |
| SET-06 | 关于页版本/构建/许可/检查更新 | ✅ | 关于页显示版本/os/arch/Tauri/构建 commit（`BIU_GIT_COMMIT`）、致谢、`docs/THIRD_PARTY_LICENSES.md` 外链、检查更新外链 | 许可清单为文档级，未内嵌依赖版本 |
| I18N-01 | 三语运行时切换、无硬编码 | ✅ | React + Rust 托盘三语；启动读 `settings.language` | — |
| NET-04 | 零遥测、默认零出站 | ✅ | 无 http/updater 插件、无 fetch；见 `privacy-egress.md`；18 分钟播放+空闲 36 次采样全 0；**2026-12-03→04 连续播放 24.19h、1438 次采样：TCP Established/Listen 均 0、远端地址 0**（见 [windows-round2-verification.md](windows-round2-verification.md) §3）；**2026-12-09 提权 `pktmon` 抓包 10 分钟（空闲/播放、10k 扫描、主题变更、搜索），pcap 3,899,130 包；ETW 按进程树归属：应用 0 条外部连接/0 DNS/0 外连 SYN，唯一 12 条为 127.0.0.1 回环 IPC**，见 [net04-pcap-validation.md](net04-pcap-validation.md) | — |
| REL-01 | v* tag 产出四平台 | ✅ | `v0.1.0` 已发布；run 46425047178 四平台构建 + checksums + draft 全 success；资产 15 个 | — |
| REL-02 | Win 绿色 zip 配置随目录 | ✅ | `portable.flag` + `paths.rs` | 文档 INSTALL 已纠偏 |
| REL-03 | NSIS 安装/升级/卸载无残留 | 🟡 | `BiuPlayer_0.1.0_x64-setup.exe` 构建通过；2026-12-01 本机复验（安装包与安装目录置于工作区外）静默安装→快捷方式/注册表→便携启动→静默卸载 **11/11 通过，无残留**，见 [windows-nsis-smoke.md](windows-nsis-smoke.md)（初版“`%TEMP%` ACL 异常”结论已更正为沙箱限制）；同日以 HEAD 代码临时构建 0.1.1 安装包做 **0.1.0→0.1.1 覆盖升级 14/14 通过**（版本号/二进制替换/单条卸载项/快捷方式/启动/卸载清理），见 [windows-nsis-smoke.md](windows-nsis-smoke.md#升级-010--0112026-12-01)；**0.1.1 已于 2026-12-04 正式发布**（16 个资产），对 CI 产物核对 SHA256 后复跑安装冒烟 **11/11 通过、无残留**，见同文档“正式发布产物复验” | 干净机（无 WebView2/全新用户）未测；`perMachine` 未测；干净机 + 正式发布产物组合未跑 |
| REL-04 | dmg 双架构未签名可打开 | 🟡 | x64 已在本机 Intel Mac 验证：校验和、未签名 `spctl rejected`、quarantine 下启动、正常启动与日志；arm64 仅验证 thin arm64 产物与校验和，见 [rel-04-macos-dmg.md](rel-04-macos-dmg.md) | 缺 Apple Silicon 真机/VM 启动验证 |
| REL-05 | AppImage/deb/rpm + 22.04/24.04 | 🟡 | 三包 + CI Xvfb 冒烟 | 24.04/Wayland 未测 |
| REL-06 | `BiuPlayer_<version>_<os>_<arch>` | ✅ | 产物统一重命名 + `pnpm check:version` | — |
| REL-07 | SHA256SUMS + 来源证明 | ✅ | release run 46441447753：SBOM (`sbom.spdx.json`) + SHA256SUMS + `attest` 作业 success；见 `validation-batch1.md` | 未执行 `gh attestation verify`（下载 93MB 资产中断） |
| REL-08 | tag→draft→人工确认→发布+CHANGELOG | ✅ | `v0.1.0` 已完成完整发布；2026-12-01 用一次性 tag 演练 draft→prerelease→撤回 draft→补丁 prerelease→清理，见 [rel-08-rollback-drill.md](rel-08-rollback-drill.md) | 未演练二进制/资产级回滚与用户公告 |
| REL-10 | CI 质量门 fmt/clippy/test/lint/typecheck/build | ✅ | ci.yml 增加 typecheck/lint/test/version | E2E 仅在 ubuntu 作业 |
| QA-01 | 滚动日志 + 诊断包 + 脱敏 | ✅ | 按天滚动 + zip 诊断包；`Redactor` 脱敏 data/cache/log 目录、用户名、家目录（含 `/` 与 JSON 转义变体）；测试断言 zip 内无原始路径 | 无日志保留期上限 |
| QA-02 | panic 捕获/转储/下次提示 | ✅ | `install_panic_hook` 写 `crash-<millis>.log` + `latest_crash` 横幅；新增 catch_unwind 自动化用例 | 崩溃后自动恢复播放未做 |
| QA-03 | 单测 + 覆盖率达标 | ✅ | Rust 67 + Vitest 16 + Playwright 8；`pnpm test:coverage` 对 `theme.ts`/`lyricsTiming.ts` 设 100% 阈值；CI 跑 `cargo llvm-cov`（audio/library/lyrics/core，实测行覆盖 66.44%，阈值 45） | 应用壳 crate 不做插桩（tauri 插桩测试会挂起），阈值按基线设定 |
| QA-08 | README/构建指南/用户手册 | ✅ | README/INSTALL/RELEASE + `docs/USER_GUIDE.md`（导入/播放/搜索/歌词/设置/便携/诊断/FAQ） | 无截图版手册 |

## 发布门禁（§7.5）判定

| 门禁项 | 判定 | 说明 |
| --- | --- | --- |
| 51/51 P0 有验收记录 | 🟡 | 本表覆盖 51 项；6 项仍为部分达标（AUD-04、UI-08、SYS-10、REL-03、REL-04、REL-05） |
| 7 格式 / 10 万库 / 8h 长稳 | ✅ | 7/7 格式解码 + 默认设备真实出声；10 万曲目搜索 p95 44ms、1 万扫描 11.35s；8.24h 连续播放 CPU 均值 0.70%、峰值 1.1%，无崩溃/未响应 |
| 三平台安装包 | 🟡 | v0.1.1 已发布（16 个资产）；Windows 对发布产物复验安装/卸载 11/11、覆盖升级 14/14；macOS 仅 Intel 本机打开、Apple Silicon 未启动；Linux 仅 CI Xvfb 冒烟；缺干净机安装 |
| 默认零出站 / 隐私说明 | ✅ | 静态审计 + 说明已归档；24.19h 连接采样 1438 次全 0；2026-12-09 提权 pktmon pcap + ETW 进程归属确认应用零外部连接，见 `net04-pcap-validation.md` |
| S1/S2 = 0 | 🟡 | 审计未发现 S1；未单独维护 S2/S3 缺陷清单，6 项部分达标均为环境/硬件缺口，需在发布说明中与缺陷区分 |
| 新人可构建 / 回滚演练 | ✅ | 构建文档齐全；回滚演练已完成，见 `docs/reports/rel-08-rollback-drill.md` |
