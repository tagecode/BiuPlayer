# Changelog

本项目遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 与语义化版本。

## [Unreleased]

### Added

- 应用内更新：接入 `tauri-plugin-updater`（minisign 签名校验）。「设置 → 关于 → 检查更新」会读取 GitHub Releases 的 `latest.json`，下载签名更新包、校验后安装并提示重启；启动时不检查，保持零后台出站。deb/rpm/绿色版不在应用内更新范围，失败时引导到发布页。
- 发布产物新增签名更新包（Windows `setup.exe.sig`、macOS `*.app.tar.gz` + `.sig`、Linux `AppImage.sig`）与更新清单 `latest.json`（`windows-x86_64`、`darwin-aarch64`、`darwin-x86_64`、`linux-x86_64`）。

### Known limitations

- 应用内更新从下一个版本开始生效；v0.1.2 及更早版本没有内置 updater，需手动下载一次升级。

### Changed

- `release.yml` 构建改用 `src-tauri/tauri.release.conf.json` 开启 `createUpdaterArtifacts`；`TAURI_SIGNING_PRIVATE_KEY` secret 缺失时构建提前失败并给出配置提示。
- Ubuntu 22.04 冒烟作业新增 AppImage `--appimage-extract-and-run` 启动检查（不依赖 FUSE）。

### Docs

- `docs/RELEASE.md` 新增签名密钥准备、`latest.json` 结构与密钥轮换说明；`docs/Arch.md` §17.6 与 ADR-014 修订为“签名应用内更新、不静默安装”；`docs/reports/privacy-egress.md` 记录更新端点与触发条件。

## [0.1.2] - 2026-12-10

### Changed

- NET-04 验收关闭：以管理员 `pktmon` 抓 10 分钟场景 pcap（空闲/播放、10k 扫描、主题变更、搜索），并用 ETW 按进程树归属，应用 0 条外部连接；剩余未验收 P0 从 7 项降至 6 项，见 `docs/reports/net04-pcap-validation.md`。
- 发布资产只保留安装包、`LICENSE`、`NOTICE`、`THIRD_PARTY_LICENSES.md`、`SHA256SUMS.txt` 与 `sbom.spdx.json`；许可证正文仍在仓库 `LICENSES/`，不再把 `README.md` 等重复文件作为 Release 资产上传。
- Windows 绿色版 zip 内附 `LICENSE`、`NOTICE` 与 `THIRD_PARTY_LICENSES.md`，便于离线分发时保留署名与 MIT 许可声明。
- macOS 改为单个 universal dmg（`BiuPlayer_<version>_macos_universal.dmg`），打包后挂载 dmg 用 `lipo` 校验 arm64 + x86_64 双架构；v0.1.1 及更早版本仍是 x64/arm64 两个 dmg。
- `@tauri-apps/*` npm 包与 `tauri*` crate 锁定到当前补丁线（api 2.12.5 / cli 2.12.6 / tauri 2.12.7 等），Dependabot 忽略这两组依赖，改由人工成对升级。

### Fixed

- 新增 `retry starved runners` 工作流：ci 因托管 runner 未分配而失败或取消时，自动重跑从未拿到机器的 job。`gh run rerun --failed` 不会重跑 cancelled 的 job，因此按 job 逐个重跑，并限制最多重试到第 3 次。

### CI

- build 作业新增产物校验：deb/rpm 必须包含 `usr/bin/biuplayer` 并打印元数据与 glibc 符号版本，AppImage 可执行，绿色 zip 含 `biuplayer.exe` + `portable.flag`，macOS 挂载 dmg 后 `lipo` 校验 `x86_64` + `arm64`（tauri 生成 dmg 后会删除中间 `.app`）。
- 新增 `linux-smoke` 作业：在 `ubuntu-22.04` 安装 deb、检查 `ldd` 无缺失、`dbus-run-session + xvfb-run` 启动 20 秒不崩溃，失败会阻塞 release，证明 Linux 产物能在 22.04 运行时依赖下启动。
- checksums 步骤断言每个平台恰好一个产物（Windows setup/绿色版 zip、macOS universal dmg、Linux AppImage/deb/rpm），缺少、重名或出现多余文件直接失败。
- 新增每周一 03:00 UTC 的 macOS universal 构建冒烟 `macos-smoke.yml`（可手动触发），挂载 dmg 后校验双架构，弥补 ci 不再跑 macOS 的空白。
- `ci.yml` 不再跑 macOS：托管 arm64 runner 会在 15 分钟内以 “not acquired by Runner” 取消（run 47835454585，两次），Rust 检查保留 Ubuntu/Windows 两平台。

### Validation

- 发布矩阵自检（临时 tag，run 48330047450）：Windows setup/绿色版、Linux AppImage/deb/rpm（22.04 冒烟启动）、macOS universal dmg（双架构）、checksums、SBOM attest 全部通过；验证后临时 tag 已删除，流程见 `docs/RELEASE.md`。
- 媒体库目录监听与 Windows 隐藏属性（LIB-01）、8h/24h 长稳、NSIS 安装/升级/卸载、AUD/PL 性能项的既有证据见 `docs/reports/`。

### Known limitations

- 仍有 6 项 P0 因环境/硬件未完成验收（功能已实现，不是缺陷）：AUD-04（USB 声卡热插拔）、UI-08（双屏 150%）、SYS-10（跨机便携启动）、REL-03（干净机安装）、REL-04（Apple Silicon 真机）、REL-05（Ubuntu 24.04/Wayland）；详见 `docs/reports/remaining-validation-plan.md`。
- 安装包未做代码签名：Windows SmartScreen、macOS Gatekeeper 会提示。
- 空库冷启动 ≤2s 与连续切歌 1000 次的基准脚本已就绪（`scripts/bench-cold-start.ps1`、`scripts/bench-track-switch.ps1`），尚无正式证据文件。

## [0.1.1] - 2026-12-04

### Added

- 媒体库目录监听：基于 notify 9 递归监听已添加目录，新增/修改的音频文件增量入库、删除的文件与目录自动移出曲库，并通过 `library:changed` 事件刷新媒体库页面；监听在添加/移除目录、扫描完成、排除项变更后自动重启，可在 `settings.json` 的 `library.watch` 关闭。
- Windows 隐藏属性识别：扫描与监听同时跳过带 `FILE_ATTRIBUTE_HIDDEN` 的文件和目录，此前只忽略点号前缀。
- 删除曲目/目录时兼容 `\\?\` 规范化路径，修复 Windows 上删除后记录仍留在曲库的问题。

### Fixed

- 启动时恢复上次窗口位置与尺寸，此前总是回到默认位置。

### Validation

- LIB-01（隐藏属性 + 目录监听）：Windows 10 本机验收通过，见 `docs/reports/lib-01-windows-validation.md`。
- 8h 连续播放长稳：CPU 均值 0.70%、内存 45.5–47.8 MB；24.19h 连接采样 1438 次零出站，见 `docs/reports/windows-round2-verification.md`。
- NSIS 静默安装/卸载 11 项、覆盖升级 0.1.0 → 0.1.1 共 14 项通过，见 `docs/reports/windows-nsis-smoke.md`。
- 补齐 AUD-02 损坏文件队列跳过、AUD-11 播放控制延迟、PL-03 1 万条播放列表拖拽/滚动、PL-08 1000 项队列性能的本机证据，见 `docs/reports/validation-batch1.md`。
- release workflow 增加 SPDX SBOM 与 `attest-build-provenance` 来源证明（REL-07），release run 46441447753 验证通过。

### Known limitations

- 仍有 7 项 P0 因环境/硬件未完成验收，功能已实现、不是缺陷：AUD-04（USB 声卡热插拔）、UI-08（双屏 150%）、SYS-10（跨机便携启动）、NET-04（pcap 抓包）、REL-03（干净机安装）、REL-04（Apple Silicon 真机）、REL-05（Ubuntu 24.04/Wayland）；详见 `docs/reports/remaining-validation-plan.md`。
- 安装包未做代码签名：Windows SmartScreen、macOS Gatekeeper 会提示。
- 空库冷启动 ≤2s 与连续切歌 1000 次尚无证据文件，待补测。

## [0.1.0] - 2026-11-30

### Added

- Windows 原生 WebDriver 冒烟（`pnpm test:e2e:native`）：经 tauri-driver + msedgedriver 驱动真实 WebView2 窗口，8 项检查覆盖启动、标题、播放条、主题切换、库导航与默认 960×680 宽度不溢出；未接入 CI，需本机驱动。
- 全局搜索页与顶栏搜索入口，支持高亮命中与队列播放。
- 启动时检测上次崩溃日志，提示导出诊断包。
- 媒体库支持手动排序（上移/下移并持久化）。
- 设置中心分类导航与 URL 锚点，分类口径与 MVP 实现对齐。
- 无边框窗口与自定义窗口控制按钮。
- macOS/Windows 原生窗口透明度，Linux 自动降级为内容透明度。
- 媒体库扫描默认跳过隐藏文件/目录，支持设置页配置排除目录；文件夹详情可整体移出媒体库。
- 搜索结果在标题/艺术家/专辑列高亮命中词。
- 侧栏可折叠并记忆状态；800×600 窗口使用紧凑布局；托盘 tooltip 与播放菜单随播放状态更新。
- 播放列表本身支持拖拽手动排序，顺序持久化并参与启动加载。
- 队列面板支持拖拽调整曲目顺序，当前播放项保持选中。
- 将文件/目录拖到播放列表详情页时直接加入该列表，不再触发播放或扫描。
- 播放列表复制、拖拽排序、多选批量删除、撤销与“下一首播放”插播。
- 曲目右键加入播放列表，以及 `--playlist` 命令行入口。
- 媒体库新增流派、年代、文件夹视图；艺术家页展示专辑；10 万条搜索基准。
- 全前端三语本地化：主界面、媒体库、播放列表、播放页、桌面歌词与 M0 验证台。
- 后端错误码到用户文案的映射（`E_INVALID_ARGUMENT`/`E_AUDIO_DEVICE`/`E_INTERNAL`/`E_WINAMP`）。

- 曲目表虚拟滚动与标题/艺术家/专辑/时长/添加时间/路径列排序。
- 拖放音频播放、拖放目录扫描，以及第二实例文件参数转交原窗口。
- 设置页音频输出设备枚举与切换，切换后恢复当前曲目位置。
- 全局播放栏停止按钮。
- 设置页“关于”：版本、系统、Tauri 版本、检查更新、开源许可；新增 MIT LICENSE。
- Windows 绿色版写入 `portable.flag`，便携模式生效。
- 断点续播：常驻保存当前曲目、进度与播放状态（`player-progress.json`，最多每秒一次），启动后按设置恢复曲目、进度、输出设备与播放状态。
- 前端质量门：`pnpm typecheck`、`pnpm lint`（ESLint + typescript-eslint）、`pnpm test`（Vitest），CI 三个平台同步执行。
- 媒体库列表新增“添加时间”“路径”两列与排序入口，补齐 7 列排序；空目录输入框旁新增“浏览…”原生目录选择器。
- 播放列表详情页改为窗口化渲染，万级列表不再一次性挂载全部行。
- 托盘菜单、播放状态与 tooltip 支持简体中文/繁体中文/英文，切换语言立即生效；启动时按 `settings.json` 应用语言。
- 发布产物统一为 `BiuPlayer_<version>_<os>_<arch>`，新增版本一致性检查（`pnpm check:version`，CI + 发布流程）；Release 正文从 CHANGELOG 对应版本段落提取。
- 新增 51 项 MVP 验收矩阵（`docs/reports/mvp-acceptance-matrix.md`）、零出站静态审计（`docs/reports/privacy-egress.md`）与 8 小时长稳采样脚本（`scripts/soak.ps1`）。
- 媒体库新增“专辑艺术家”视图：schema v5 增加 `tracks.album_artist`，扫描读取 `AlbumArtist` 标签，按专辑艺术家聚合并可进入详情页播放。
- 标签格式夹具测试：ID3v1、ID3v2、APEv2、Vorbis Comments、MP4 atoms、WAV ID3 均由 lofty 写入后扫描回读（`cargo test -p biu-library --test tag_formats`）。
- UI-15 基准：`pnpm test:perf` 在生产构建上以 10 万行媒体库测滚动帧率（本机 60fps、DOM 行数 <80）。
- 覆盖率门禁：前端 `pnpm test:coverage`（`theme.ts`/`lyricsTiming.ts` 行覆盖阈值），CI 新增 `cargo llvm-cov` 行覆盖率作业（audio/library/lyrics/core，阈值 45，实测 66.44%）。
- 媒体库新增“添加文件…”多选导入（`library_import_files`）；拖入多个目录时一次提交 `library_scan_start_many`，按目录顺序扫描。
- 播放列表支持按名称 A→Z / Z→A 排序，并保留“默认顺序”回退。
- 专辑/艺术家/专辑艺术家/流派/年代/文件夹列表改为分页加载（每页 120，`useLoadMore`），大库不再一次性渲染。
- 拼音查询命中时整行标题高亮（`isPinyinQuery` + `markAllIfMiss`）。
- 设置 → 数据新增便携模式开关（写/删 `portable.flag`）与数据目录展示；关于页新增构建 commit 展示、致谢与 `docs/THIRD_PARTY_LICENSES.md` 入口。
- 新增 `docs/USER_GUIDE.md` 用户手册。
- 真实音频输出冒烟：`cargo test -p biu-audio --test output_smoke -- --ignored` 在默认设备上枚举并播放 0.3s 正弦波（`docs/reports/windows-audio-smoke.md`）。
- Windows 原生 WebDriver E2E 与 NSIS 冒烟脚本：`pnpm test:e2e:native`、`scripts/nsis-smoke.ps1`，并补充对应报告（`docs/reports/windows-native-e2e.md`、`docs/reports/windows-nsis-smoke.md`）。

### Fixed

- 修复默认输出设备优先返回 `U8` 配置时播放失败的问题：配置选择只接受 `F32/I16/U16` 并按优先级取最优，回退路径同样校验格式。

- 默认 960×680 窗口下播放栏不再把页面撑出横向滚动条（网格最小列宽与音量滑块收窄），并新增 960×680 视口回归测试。
- `settings.json` 在 Windows 上不再先删后改名：改为 rename 失败时把旧文件移到旁路并回滚，避免写入中断丢失配置；损坏配置按验收要求备份为 `settings.json.bak`。
- 无边框开关现在会写入设置并在重启后恢复（此前 `settings_update` 丢弃 `frameless` 字段）。
- 主题切换与设置页、系统主题保持同步，并回写 `settings.json`；首帧由 `index.html` 内联脚本决定主题，避免浅色主题启动时闪深色。
- 浅色主题补齐全部语义色变量与硬编码颜色，侧栏边框、hover、输入框、卡片与封面不再残留深色值。
- `cargo test -p biuplayer` 在 Windows 可运行：测试目标不再启用 `common-controls-v6`，避免未带 comctl32 v6 manifest 的测试二进制在加载 `TaskDialogIndirect` 时以 `STATUS_ENTRYPOINT_NOT_FOUND` 退出；CI 不再 `--exclude biuplayer`。
- 设置页移除尚未实现的 Gapless、交叉淡化、列表密度与减少动效开关，并为“启动时最小化”标注需重启。
- 搜索结果补齐艺术家与专辑字段（此前统一显示“未知艺术家/未知专辑”），并支持按文件名检索。
- 诊断包与崩溃日志脱敏：数据/缓存/日志目录、用户名与家目录替换为占位符，settings.json 与日志同样处理；崩溃文件名改用毫秒时间戳，避免同秒 panic 互相覆盖。
- 播放页歌词偏移真正生效，并以 100ms 插值推进当前行（此前固定 +80ms 且 `lyricsOffsetMs` 只在桌面歌词生效）。
- 媒体库打开失败时自动从 `library.db.bak` 还原（schema 版本过新的库不还原，避免降级）。
- 连续播放失败改为独立 `FailureTracker`，连续 3 次后停止并有单测覆盖；任意一次成功播放会重置计数。
- 扫描被取消后可直接“继续”，从上次目录断点续扫，不再要求重输路径。
- 首帧主题由 `index.html` 记录 `__biuThemeBoot`，E2E 断言浅色启动时首帧背景为 `#f6f7f9`，防止回退成白闪。

### Known limitations

- 安装包与二进制未签名/未公证；macOS 需右键打开或清除 quarantine，Windows SmartScreen 会提示。
- 发布验收仍有 16 项部分完成：真实 USB 热插拔、双屏 150%、8 小时长稳、24h 抓包、干净机 NSIS、Ubuntu 24.04/Wayland、attestation/SBOM 等。
- 不支持内嵌 CUE 分轨、DSD 原生输出、独占/位完美输出。
- 插件/皮肤运行时、CUE、格式转换、音频工具仍是后续版本范围。
- 歌词不支持逐字、双语、打轴编辑器；桌面歌词不支持点击穿透。
- 已启用选择性 Winamp2 DSP 兼容作为 Windows 可选组件，但未在真实第三方插件上验收。

### Planned

- 设置中心补齐 DSP 与快捷键分节。
- CUE 分轨、DSD 原生输出、独占/位完美输出与音频工具。
- 插件/皮肤运行时（P1）。
- 8 小时长稳、24 小时零出站抓包、双屏/热插拔等发布证据。

## [0.1.0-rc.1] - 2026-11-24

首个可用的 MVP 预览版，未签名、未公证。

### Added

- 本地媒体库：添加目录、递归扫描、暂停/取消/断点续扫、增量跳过未变化文件。
- 7 种格式解码：MP3、FLAC、WAV、AAC/M4A、ALAC、OGG Vorbis、AIFF。
- 播放内核：cpal 共享输出、seek、音量、暂停/继续、播放队列、上一首/下一首、顺序/列表循环/单曲循环/随机。
- 播放列表：创建、重命名、删除、加入/移除、上移/下移、整列表播放。
- 曲库浏览：曲目表、专辑/艺术家聚合与详情、拼音全拼/首字母搜索（FTS5）、内嵌封面提取与缓存。
- 歌词：同名 LRC 优先、内嵌歌词回退、编码回退、播放页同步滚动、全局偏移、桌面置顶歌词窗口与字号/颜色设置。
- 设置：常规/播放/歌词/界面分节、`settings.json` 原子写入、主题跟随系统、语言切换。
- 系统集成：托盘菜单、单实例、关闭到托盘、启动最小化。
- 诊断：按日滚动日志、panic 崩溃文件、诊断 zip（不含曲库/音频）。
- 三平台构建：Windows NSIS + 绿色 zip、macOS x64/arm64 dmg、Linux AppImage/deb/rpm。

### Fixed

- Windows 下 SQLite 测试临时目录删除失败。
- Windows 测试二进制缺少 `WebView2Loader.dll`。
- 封面 `cover_path` 为 NULL 时的读取错误。
- 队列切歌后状态事件乱序（`seq`）。
- Linux 运行冒烟日志路径与超时。

### Known limitations

- 安装包未签名：macOS 需右键打开或手动移除隔离属性；Windows SmartScreen 会提示。
- 不支持内嵌 CUE 分轨、DSD 原生输出、独占/位完美输出。
- 歌词不支持逐字、双语、打轴编辑器。
- 桌面歌词不支持点击穿透与位置记忆。
- 未实现插件/皮肤运行时，相关页面为占位。
- 未做 10 万真实曲库与 24 小时长稳测试。

[Unreleased]: https://github.com/tagecode/biu-player/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/tagecode/biu-player/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/tagecode/biu-player/releases/tag/v0.1.1
[0.1.0]: https://github.com/tagecode/biu-player/releases/tag/v0.1.0
[0.1.0-rc.1]: https://github.com/tagecode/biu-player/releases/tag/v0.1.0-rc.1
