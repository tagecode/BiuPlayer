# NET-04 零出站 pcap 验收（Windows）

- 日期：2026-12-09
- 环境：Windows 10 Pro 10.0.19045（DESKTOP-JVKHM19）；BiuPlayer `0.1.1` release 构建（`D:\biu-soak\app`，便携模式，`data\library.db`）
- 工具：Windows 内置 `pktmon`（提权）+ ETW `Microsoft-Windows-Kernel-Network`（`logman`）+ `pktmon etl2pcap`

## 结论

**达标（NET-04）**：10 分钟连续抓包覆盖「空闲/播放」「10k 目录扫描」「设置（主题）变更」「搜索」四个场景，pcap 共 3,899,130 包；用 ETW 按进程树归属后，**应用自身 0 条外部连接、0 次 DNS、0 个外连 SYN**；应用树唯一的 12 条网络事件全部是 `127.0.0.1` 回环（WebView2 IPC）。

时长维度由既有的 24.19h 采样（1,438 次全 0）与 WFP 审计覆盖；24h pcap 因 ETL 4GB 环形缓冲被覆盖，不作为主证据（见 §5）。

## 1. 方法

1. 提权启动抓包：`pktmon start --capture --pkt-size 128 --file-size 4096 --file-name D:\biu-soak\net04-scenario.etl`；同时 `logman create trace kn -p "Microsoft-Windows-Kernel-Network" 0xffffffffffffffff 0xff -o D:\biu-soak\net04-scenario-kn.etl -ets`。
2. 场景执行（见 §2），期间应用保持运行。
3. 停止后 `pktmon etl2pcap` 生成 `net04-scenario.pcap`（pcapng）。
4. 归属：读取 `net04-scenario-kn.etl` 事件，取 `biuplayer` 进程树全部 PID（含 `msedgewebview2` 子进程），只保留 ID 10/12/13/42/43 且 `ProcessId` 属于该树的事件；`ProcessId` 即发起进程。
5. 正对照：同一窗口内 20:54:44 用 PID 13128 发起 `Invoke-WebRequest https://example.com`，ETW 记录到 5 条事件（TCP connect + UDP send，发往本机代理 `127.0.0.1:26895`），证明管线对已知进程的主动请求敏感。

> 说明：本机 HTTP(S) 经本机代理出网，因此「外连」在 ETW 中可能表现为回环连接；判定同时检查外部地址、代理端口 26895 与 DNS 端口 53。

## 2. 场景时间线（2026-12-09，+08:00）

| 时间 | 场景 | 说明 |
| --- | --- | --- |
| 20:51:34.963 | 抓包开始 | window_start，应用已在播放 `long-10min` |
| 20:51–20:53 | 空闲/播放 | 无应用网络事件 |
| 20:53:29 | 目录扫描 | UIA 触发添加 10k 目录 `D:\biu-soak\scan-10k`；20:53:50 前后库内已为 10,004 首 |
| 20:54:39 | 设置变更 | 切换深色主题 |
| 20:54:41 | 搜索 | 搜索框输入 `long` |
| 20:54:44 | 正对照 | PID 13128 `Invoke-WebRequest`（5 条 ETW 事件） |
| 20:56:46 | 单实例转发 | 再次启动 exe，新进程转发后退出 0，无网络 |
| 20:58:03–07 | WebView2 IPC | 12 条回环事件（`127.0.0.1:63248/63504/53790`） |
| 21:01:34.976 | 抓包结束 | window_end；21:02:23 转换完成，8 个包丢弃 |

## 3. pcap 统计

- 包数 3,899,130，时长 600.408 s，文件 494,758,940 B（抓包截断 128 B，原始长度合计 2,662,602,994 B）
- 协议：TCP 3,824,414、UDP 72,497、其他 270；DNS 5,950；TCP SYN 5,812
- 外部目标 top：`125.88.175.35:12001` 1,049,950、`120.226.34.132:443` 270,040、`182.140.248.155:443` 133,720、`117.141.255.10:443` 121,490、`171.214.25.232:443` 51,160、`223.5.5.5:443` 7,980
- 说明：以上为系统内浏览器等背景流量，证明抓包链路有效；应用侧归属见 §4
- SHA256：`1a03f31cf54b42f1d928c6c90e22e0cd925c906060f58b2a0f8c7e2669de5e58`

## 4. ETW 应用归属

- 窗口内 ETW 事件 802,107 条；应用树 PID：20588（biuplayer）、10092、13624、26028、25480、23376、12472（WebView2 子进程）
- 应用树事件共 12 条，全部为回环：

| 时间 | ID | 端点 |
| --- | --- | --- |
| 20:52:09.868 | 13 ×2 | `127.0.0.1:35596 ↔ 53790` |
| 20:58:03.781 | 12 ×2 | `127.0.0.1:53790 → 63248 / 63504` |
| 20:58:03–07 | 10 ×8 | `127.0.0.1:53790 → 63248 / 63504` |

- 外部地址连接：0；DNS(53)：0；代理端口 26895：0
- 明细见 [assets/net04/app-etw.csv](assets/net04/app-etw.csv)

## 5. 24h pcap（未作为主证据）

- `pktmon etl2pcap D:\biu-soak\net04-24h.etl` 成功：19,571,610 包、2,392,816,956 B、1,424 丢弃。
- 但 ETL 为 4GB 环形缓冲（文件已满 4,294,967,296 B），且停止后 `pktmon` 仍继续写入到 2026-12-07 21:27；转换出的 pcap 时间跨度为 2026-12-05T12:10Z–2026-12-07T13:27Z（49.3h），与标称 24h 窗口不一致，期间应用未运行。
- 因此 8h/24h 时长维度仍以 [windows-round2-verification.md](windows-round2-verification.md) §3 的每分钟采样（1,438 次全 0）与 WFP 审计（5,156/5,157）为准；本次 pcap 用于场景隔离。

## 6. 复现命令

```powershell
# 管理员 PowerShell
pktmon start --capture --pkt-size 128 --file-size 4096 --file-name D:\biu-soak\net04-scenario.etl
logman create trace kn -p "Microsoft-Windows-Kernel-Network" 0xffffffffffffffff 0xff -o D:\biu-soak\net04-scenario-kn.etl -ets
Start-Sleep -Seconds 600
pktmon stop
logman stop kn -ets
pktmon etl2pcap D:\biu-soak\net04-scenario.etl -o D:\biu-soak\net04-scenario.pcap

# 归属（普通权限即可读取 ETL）
$ev = Get-WinEvent -Path D:\biu-soak\net04-scenario-kn.etl -Oldest
# 过滤 ProcessId ∈ biuplayer 进程树、Id ∈ 10,12,13,42,43
```

## 7. 证据文件

| 文件 | 说明 |
| --- | --- |
| [assets/net04/app-etw.csv](assets/net04/app-etw.csv) | 应用树 12 条网络事件 |
| [assets/net04/scenario-pcap-summary.json](assets/net04/scenario-pcap-summary.json) | pcap 解析摘要 |
| [assets/net04/scenario-marks.txt](assets/net04/scenario-marks.txt) | 场景标记（主题/搜索/正对照 PID） |

原始抓包不入库（体积）：`D:\biu-soak\net04-scenario.pcap`（494,758,940 B，SHA256 见 §3）、`D:\biu-soak\net04-scenario-kn.etl`（92,758,016 B，SHA256 `527e1eb7b298419a938513f0f3c1fed1ab6b8dae6a4b7ae944784e6f699966b3`）。
