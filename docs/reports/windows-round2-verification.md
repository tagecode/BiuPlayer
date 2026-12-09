# Windows 第二轮复验：NSIS 安装包、播放 CPU、零出站、便携拷贝

日期：2026-12-01  
环境：Windows 10 专业版 10.0.19045（x64，DESKTOP-JVKHM19）、Rust 1.99.1、Node v24.9.0、pnpm 10.11.0  
代码：`main` @ `257437f`（工作树干净）；应用二进制 `cargo build -p biuplayer --release` 产物（20,649,472 字节，2026-12-01 20:32）  
关联：[mvp-acceptance-matrix.md](mvp-acceptance-matrix.md)、[remaining-validation-plan.md](remaining-validation-plan.md)、[windows-nsis-smoke.md](windows-nsis-smoke.md)

本轮只补证据，不改变矩阵状态：REL-03、UI-15、NET-04、SYS-10 仍为 🟡，但缺口范围已收窄。

## 1. REL-03：NSIS 安装 / 卸载 / 覆盖升级（本机，11/11 + 14/14 通过）

### 根因更正

2026-11-27 的记录把安装器静默安装失败归因于“宿主 `%TEMP%` ACL 异常”，该结论不成立。真实原因是当前会话的沙箱限制：**可执行映像位于工作区（`D:\project\BiuPlayer`）下时，进程只能写工作区内的路径**。NSIS 安装器解压临时文件、静默安装空操作均由该限制导致（把安装包和安装目录放到工作区外后，同样的脚本一次通过）。

### 复验命令

```powershell
Copy-Item src-tauri\target\release\bundle\nsis\BiuPlayer_0.1.0_x64-setup.exe D:\biu-nsis\
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\nsis-smoke.ps1 `
  -Installer D:\biu-nsis\BiuPlayer_0.1.0_x64-setup.exe -InstallDir D:\biu-nsis\install
# nsis smoke: 11 checks passed
```

### 结果

| 检查 | 结果 |
| --- | --- |
| 静默安装退出码 | 0 |
| `BiuPlayer.exe` / `uninstall.exe` | 已安装 |
| 开始菜单快捷方式 | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\BiuPlayer.lnk` 已创建 |
| `HKCU\...\Uninstall\BiuPlayer` | 已创建 |
| 安装后启动 | 进程存活，便携日志写入 `D:\biu-nsis\install\data\logs\biu.log.2026-12-01` |
| 静默卸载退出码 | 0 |
| 卸载后 exe / 快捷方式 / 注册表键 | 全部移除 |

安装前本机没有 BiuPlayer 快捷方式与卸载注册表键（`%APPDATA%\BiuPlayer`、`%LOCALAPPDATA%\BiuPlayer` 为历史开发数据，安装实例使用 `portable.flag`，不写这两处）。日志：`D:\biu-nsis\smoke.log`。

### 升级复验（0.1.0 → 0.1.1，14/14 通过）

用当前 HEAD 代码临时把版本号改为 0.1.1 构建安装包（构建后已还原，仓库仍为 0.1.0），在同一安装目录上做覆盖升级：

```powershell
pnpm tauri build --bundles nsis          # 临时 0.1.1，产物 BiuPlayer_0.1.1_x64-setup.exe
powershell -NoProfile -ExecutionPolicy Bypass -File D:\biu-nsis\upgrade-smoke.ps1 `
  -OldInstaller D:\biu-nsis\BiuPlayer_0.1.0_x64-setup.exe `
  -NewInstaller D:\biu-nsis\BiuPlayer_0.1.1_x64-setup.exe
# upgrade smoke: 14 checks passed
```

14 项覆盖：0.1.0 安装与版本号、二进制存在、0.1.1 覆盖安装、`DisplayVersion` 变为 0.1.1、`BiuPlayer.exe` 哈希替换、卸载项唯一、快捷方式保留、升级后启动、卸载成功与目录/快捷方式/注册表清理。日志：`D:\biu-nsis\upgrade.log`。

### 仍未覆盖

- **干净机**：本机已装 WebView2、已有历史开发数据；未验证“无 WebView2/全新用户”的安装路径。
- 系统级（`perMachine`）安装未测试。
- 真实 release 产物（打 tag 后 CI 构建的安装包）未跑。

## 2. UI-15：播放 CPU 与内存（18 分钟采样 + 8h 长稳）

### 方法

1. `cargo build -p biuplayer --release` 构建 release 二进制，复制到 `D:\biu-soak\app` 并写 `portable.flag`；
2. 首次启动创建便携库，向 `folders` 写入 `D:\biu-soak\music`，再放入 4 个音频（含 10 分钟 22.05kHz 正弦 WAV）；
3. 启动应用，在媒体库点击第一首（`long-10min`）开始播放；
4. 每 30 秒采样一次工作集/私有内存/CPU/线程/句柄/响应状态。

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\soak.ps1 `
  -Hours 0.3 -IntervalSeconds 30 -ProcessName biuplayer -OutFile D:\biu-soak\soak.csv
# samples=36 avg_cpu=0.6% max_cpu=1% max_working_set=47.8MB unresponsive=0
```

原始数据：[soak-2026-12-01.csv](assets/ui15/soak-2026-12-01.csv)。截图：[playing-long-wav.png](assets/ui15/playing-long-wav.png)。

### 结果

| 窗口 | 样本数 | CPU 均值 | CPU 峰值 | 工作集 | 私有内存 |
| --- | ---: | ---: | ---: | --- | --- |
| 连续播放 10 分钟（20:39:41–20:49:19） | 20 | 0.65% | 1.0% | 46.4MB 全程持平 | 19.6 → 19.5MB |
| 全程 18 分钟（含播放结束后的空闲） | 36 | 0.62% | 1.0% | 46.4 → 47.7MB | 19.6 → 20.4MB |

- 无未响应样本；进程从 20:33:48 持续运行到 21:00 采样结束（约 26 分钟），无 `crash-*.log`、无崩溃转储。
- 播放 10 分钟期间工作集完全持平，符合“无持续增长”的预期。

### 8h 长稳（2026-12-03 21:42 → 2026-12-04 05:56）

为补齐“8h 长稳”，用同一便携目录连续播放一整夜：播放队列循环（10 分钟 WAV + flac/mp3/ogg 三个短样例），
`scripts\soak.ps1` 每 60 秒采样一次。

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\soak.ps1 `
  -Hours 8.25 -IntervalSeconds 60 -ProcessName biuplayer -OutFile D:\biu-soak\soak-8h.csv
# samples=495 avg_cpu=0.7% max_cpu=1.1% max_working_set=47.8MB unresponsive=0
```

| 指标 | 结果 |
| --- | --- |
| 采样窗口 / 样本数 | 8.24h（21:42:12 → 05:56:20），495 次，间隔无 >60s 断档 |
| CPU 均值 / 峰值 / P95 | 0.70% / 1.10% / 0.90% |
| 工作集 | 45.5 – 47.8MB（首 45.6 → 末 47.6，按曲目在 47.0/47.6 间有界波动） |
| 私有内存 | 19.8 – 21.9MB（首 20.0 → 末 21.9） |
| 线程 / 句柄 | 45–53 / 479–491 |
| 响应状态 | 495/495 `True`，未响应 0 次 |
| 日志异常 | 无 WARN/ERROR；无 `crash-*.log`、无崩溃转储 |
| 循环证据 | 日志中 ogg 解复用器每 10.07 分钟触发一次，共 49 次（13:51:40Z–21:56:37Z），说明整夜持续播放 |

原始数据：[soak-2026-12-03-8h.csv](assets/ui15/soak-2026-12-03-8h.csv)；启动信息 `D:\biu-soak\round3-start.txt`（HEAD `1e0ca24`，二进制 SHA256 `0D86EDE2…7533`）。

结论：8h 连续播放 CPU 稳定在 0.7%，工作集在 45.5–47.8MB 有界波动、无单调增长，无未响应与崩溃，满足“CPU ≤3%、8h 长稳”的验收口径。

### 仍未覆盖

- 负载为单文件循环解码 + 空闲 UI，未叠加滚动/扫描/歌词动画等混合负载。
- 音频内容为 10 分钟正弦 WAV + 三个 2 秒样例，不代表真实音乐解码复杂度。

## 3. NET-04：零出站（18 分钟 + 24h 采样；2026-12-09 pcap 后关闭）

### 18 分钟

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File D:\biu-soak\net-sample.ps1 -Minutes 18 -IntervalSeconds 30
# net samples=36
```

| 指标 | 结果 |
| --- | --- |
| TCP Established（36 次采样） | 0 |
| TCP Listen（36 次采样） | 0 |
| 空闲时 UDP 端点 | 0 |
| 外部地址记录 | 无 |

原始数据：[net-2026-12-01.csv](assets/ui15/net-2026-12-01.csv)。静态侧（无 http/updater 插件、无 `fetch`）见 `privacy-egress.md`。

### 24h 采样（2026-12-03 21:42 → 12-04 21:53）

与 8h soak 同步启动，覆盖整晚 + 整个工作日播放：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File D:\biu-soak\net-sample.ps1 `
  -Minutes 1452 -IntervalSeconds 60 -ProcessName biuplayer -OutFile D:\biu-soak\net-24h.csv
# net samples=1438
```

| 指标 | 结果 |
| --- | --- |
| 采样窗口 / 样本数 | 24.19h（21:42:16 → 21:53:46），1438 次，最大间隔 61s，无断档 |
| 进程 | 全程同一 pid（23148），采样结束时应用仍在运行（工作集 47.9MB，累计 CPU 596s ≈ 0.69%） |
| TCP Established | 0（最大值 0，1438 次） |
| TCP Listen | 0 |
| 远端地址记录 | 无 |
| 播放持续性 | 应用日志共 143 次 ogg 解复用切换，跨 23.91h（每 ≈10.04 分钟一次），说明 24h 内持续播放 |
| 崩溃 | 无 `crash-*.log`、无 WARN/ERROR |

原始数据：[net-2026-12-04-24h.csv](assets/ui15/net-2026-12-04-24h.csv)。

说明：应用日志按 UTC 日期切分且带写缓冲，`biu.log.2026-12-04` 在运行期间显示 0 字节，进程退出后才落盘为 17,712 字节；因此 24h 日志证据以退出后的文件为准。

### pcap 场景隔离（2026-12-09，关闭项）

以管理员 `pktmon` + ETW `Microsoft-Windows-Kernel-Network` 抓 10 分钟，覆盖空闲/播放、10k 目录扫描、主题变更、搜索四个场景：pcap 3,899,130 包；按 `biuplayer` 进程树归属，应用 **0 条外部连接、0 DNS、0 外连 SYN**，唯一 12 条为 `127.0.0.1` 回环（WebView2 IPC）。方法、时序、哈希与复现命令见 [net04-pcap-validation.md](net04-pcap-validation.md)。

说明：24h 的 pcap 转换虽成功（19,571,610 包），但 ETL 4GB 环形缓冲已被后续写入覆盖，时间跨度与标称窗口不符，故时长维度仍以上面的每分钟采样为准。

### 仍未覆盖

- 24h/8h 连续 pcap 未保留（ETL 环形缓冲仅保留约 49h 且停止未生效）；场景隔离已由 10 分钟 pcap 覆盖。
- 抓包为单机单网卡；多网卡/VPN 环境未做。

## 4. SYS-10：便携目录拷贝（同机）

```powershell
Stop-Process -Name biuplayer -Force
Copy-Item D:\biu-soak\app D:\biu-soak2\app -Recurse
Start-Process D:\biu-soak2\app\biuplayer.exe
```

启动日志与结果：

- `application paths resolved portable=true data_dir=D:\biu-soak2\app\data`；
- 库中 4 首曲目全部可见，`restored previous playback ... position_ms=21470`。

**发现**：曲目 `path` 存的是绝对路径（`\\?\D:\biu-soak\music\...`）。便携目录拷到另一台机器后，若目标机没有相同绝对路径，曲目会全部失效，需要重新扫描；因此“便携”目前保证的是设置/库文件随目录走，不保证媒体文件路径可迁移。

### 仍未覆盖

- 没有第二台机器/干净用户，跨机实测未做。

## 结论

- REL-03 的“本机安装器空操作”已澄清并复验通过（11/11），但升级与干净机仍是缺口，保持 🟡。
- UI-15 拿到了连续播放 CPU（均值 0.65%）与内存持平数据，8h 长稳仍缺，保持 🟡。
- NET-04 拿到 18 分钟零 TCP/UDP 出站快照与 24.19h 采样；2026-12-09 以提权 pktmon pcap + ETW 进程归属补足场景隔离，应用零外部连接，**已关闭为 ✅**（[net04-pcap-validation.md](net04-pcap-validation.md)）。
- SYS-10 同机拷贝可用，但曲目绝对路径限制了真正的跨机迁移，保持 🟡。
