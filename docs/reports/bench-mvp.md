# MVP 基准测量：冷启动 / 1000 次切歌

> 对应 [docs/Mvp.md](../Mvp.md) §1.2：**冷启动（无缓存）到可交互 < 2s**；**切歌 1,000 次无卡顿**。
> 状态：脚本已就绪并完成本机 smoke（2026-12-09），**正式数据待执行窗口填写**。

## 脚本

| 脚本 | 测量内容 | 主要输出 |
| --- | --- | --- |
| [scripts/bench-cold-start.ps1](../../scripts/bench-cold-start.ps1) | 每次先删 WebView2 缓存，测“进程启动→主窗口出现”“→首个可交互元素（媒体库按钮）出现” | `docs/reports/assets/bench/cold-start.json` |
| [scripts/bench-track-switch.ps1](../../scripts/bench-track-switch.ps1) | UI Automation 连续点“下一首”1000 次，逐次记录耗时、失败、存活/响应/日志错误、CPU/内存 | `docs/reports/assets/bench/track-switch.json` |

两个脚本都通过 UI Automation 定位元素，默认按**中文界面**匹配 `媒体库`、`下一首`、`暂停`、`播放`；英文界面需同步改脚本中的名称。

## 前置条件

- 已退出正在运行的 BiuPlayer（单实例，脚本启动的新实例会被转发退出）。
- 有可用的默认音频输出设备；切歌基准走真实播放路径。
- 冷启动脚本默认删除 `%LOCALAPPDATA%\com.tagecode.biuplayer\EBWebView`（装好后的 WebView2 缓存目录）；便携版数据目录为 `<exe 目录>\data`，可用 `-WebViewCache` 覆盖。
- 建议 PowerShell 7；脚本为 UTF-8 BOM，Windows PowerShell 5.1 也可运行。

## 运行命令

```powershell
# 冷启动：5 次，删除缓存后逐次测量
pwsh -File scripts\bench-cold-start.ps1 -AppExe D:\biu-soak\app\biuplayer.exe -Runs 5

# 1000 次切歌：先确保在播放，再连续“下一首”
pwsh -File scripts\bench-track-switch.ps1 -AppExe D:\biu-soak\app\biuplayer.exe -Target 1000 -IntervalMs 250
```

## 判定标准

- 冷启动：5 次全部成功，`readyMs` 最大值 **< 2000 ms**（同时记录窗口出现时间）。
- 切歌：`completed == 1000`、`failures == 0`、`alive/responsive/stillPlaying == True`、单次 UIA 调用 `max < 1000 ms`、`newLogErrors == 0`；另需人工观察播放界面无明显卡顿。

## 记录表（执行后填写）

### 冷启动

| # | 窗口出现 (ms) | 可交互 (ms) | 备注 |
| --- | ---: | ---: | --- |
| 1 | | | |
| 2 | | | |
| 3 | | | |
| 4 | | | |
| 5 | | | |

结论：max = ______ ms，判定 ______。

### 1000 次切歌

| 指标 | 数值 |
| --- | --- |
| 完成/目标 | /1000 |
| 失败次数 | |
| 单次最大 UIA 耗时 | |
| 平均 UIA 耗时 | |
| 期间应用 CPU 秒 | |
| 结束时工作集 | |
| 存活/响应/仍在播放 | |
| 新增 ERROR 日志 | |
| 人工观察卡顿 | 无 / 有（描述） |

## 已知限制

- **未清 OS 文件缓存**：脚本只删 WebView2 缓存，不重启系统；严格“冷启动”应在重启后立即执行并注明。
- **UIA 延迟≠帧时间**：切歌基准以“每次点击返回耗时 + 存活 + 日志错误”作为卡顿代理，真正的帧级平滑需人工观察或补 ETW GPU 抓帧。
- **本机 smoke 数值**（2026-12-09，10k 曲库，非正式证据）：冷启动单次 `窗口 238 ms / 可交互 1557 ms`；切歌 10 次 `10/10 通过、max < 1s`。
