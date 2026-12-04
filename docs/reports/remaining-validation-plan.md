# MVP 剩余 7 项部分验收的处理方案

> 基线：v0.1.0（tag `72c9a8a`）；2026-12-01 复核 43✅ / 8🟡 / 0⛔  
> 日期：2026-11-30（更新 2026-12-01）  
> 关联：[mvp-acceptance-matrix.md](mvp-acceptance-matrix.md)、[Mvp.md](../Mvp.md) §7.5
>
> 执行状态：第 1 批 AUD-02、AUD-11、PL-03、PL-08、REL-07 已关闭，证据见 [validation-batch1.md](validation-batch1.md)；LIB-01 已于 2026-12-01 关闭，证据见 [lib-01-windows-validation.md](lib-01-windows-validation.md)。REL-08 已于 2026-12-01 完成回滚演练（见 [rel-08-rollback-drill.md](rel-08-rollback-drill.md)）。2026-12-01 第二轮本地复验补齐 REL-03 安装/卸载与覆盖升级、UI-15 播放 CPU、NET-04 18 分钟与 24h 零出站采样、SYS-10 同机拷贝证据（见 [windows-round2-verification.md](windows-round2-verification.md)）；UI-15 已于 2026-12-04 以 8.24h 连续播放数据关闭。本文件保留剩余 7 项及后续批次。

## 结论

这 7 项**不阻塞 v0.1.1 作为预览版发布**，但也不应把 🟡 直接改成 ✅。
处理原则：

1. **证据优先**：只有拿到可复现的命令、机器/系统、日期与结果，才更新矩阵。
2. **按缺口类型分批**：自动化能关的、需要硬件的、需要长时间运行的、需要补工程的，分开排期。
3. **不改发布语义**：0.1.0 已发布；证据补齐不重打 tag，代码修复走 0.1.1。
4. **公开透明**：release notes 与矩阵保留“部分完成”，不用“已验证”措辞替代。

## 剩余 7 项分解

| ID | 还缺什么 | 关闭方式 | 环境 | 估时 |
| --- | --- | --- | --- | ---: |
| AUD-04 | USB 声卡真机拔插 | 播放中拔出 USB DAC，断言 ≤2s 回退默认设备并恢复位置；再插回验证 | USB DAC + Win/macOS | 0.5d |
| UI-08 | 双屏 150% | 双显示器 150% 缩放，验证位置/尺寸恢复、无越界；记录截图 | 双屏环境 | 0.5d |
| SYS-10 | 便携跨机恢复 | 已补同机拷贝（库/设置随目录、恢复播放位置）；仍需第二台机器，并记录绝对路径失效后的重扫步骤 | 第二台机器/VM | 0.5d |
| NET-04 | 24h 零出站 | 已补 18 分钟 + 24.19h 连续播放采样（1438 次，TCP Established/Listen/远端均为 0）；仍需 pcap 抓包（需提权）与空闲/扫描场景隔离 | 管理员 + 24h | 0.5d |
| REL-03 | 干净机 NSIS 安装/升级/卸载 | 本机已复验安装/卸载 11/11 无残留（安装包与目录置于工作区外）；已用临时 0.1.1 构建复验 0.1.0→0.1.1 覆盖升级 14/14；仍需干净 Win VM + 真实 release 产物 | 干净 Win VM | 1d |
| REL-04 | dmg 双架构真机 | Intel 与 Apple Silicon 各打开一次，验证 Gatekeeper 绕过与启动 | 两台 Mac/VM | 0.5d |
| REL-05 | Ubuntu 24.04/Wayland | 24.04 Wayland 启动、播放、扫描、截图；记录 WebKitGTK 版本 | Ubuntu 24.04 VM | 1d |

剩余 7 项合计约 **5–7 人日**，另有 24h 墙钟时间。

## 分批执行

### 第 1 批：可自动化（已完成）

AUD-02、AUD-11、PL-03、PL-08、REL-07 已完成；LIB-01 于 2026-12-01 完成（`is_hidden` 读 `FILE_ATTRIBUTE_HIDDEN`、`notify` 目录监听增量索引、6 个 watch 测试与脚本化端到端验收，见 [lib-01-windows-validation.md](lib-01-windows-validation.md)），第 1 批全部关闭。

- 前四项补测试/基准，产出 `docs/reports/validation-*.md`。
- REL-07 改 CI，先只上传 attestation/SBOM，不阻塞构建。
- LIB-01 作为独立代码改动提交，未与纯测试改动混杂；代码随 `0.1.1` 发布。

### 第二轮本地复验（2026-12-01，未关闭任何项）

在同一台 Windows 机器上补齐四类可复现证据（[windows-round2-verification.md](windows-round2-verification.md)）：

- REL-03：安装包与安装目录放到工作区外后，`scripts/nsis-smoke.ps1` 11/11 通过，卸载无目录/快捷方式/注册表残留；同一 HEAD 临时构建 0.1.1 安装包做覆盖升级 14/14 通过（版本号/二进制/卸载项/启动/清理），版本号已还原；同时更正了初版“宿主 `%TEMP%` ACL 异常”的错误归因。
- UI-15：release 版连续播放 10 分钟，CPU 均值 0.65%/峰值 1.0%，工作集 46.4MB 持平，18 分钟无未响应。
- NET-04：播放+空闲 18 分钟，36 次采样 TCP Established/Listen 均为 0，UDP 端点 0；2026-12-03→04 加跑 24.19h / 1438 次采样，仍全 0（见 §3）。
- SYS-10：便携目录同机拷贝后可启动并载入曲目；发现曲目路径为绝对路径，跨机需重扫。

### 第三轮本地复验（2026-12-04，关闭 UI-15）

2026-12-03 21:42 → 2026-12-04 05:56 通宵连续播放 8.24h（495 次采样，60s 间隔，无断档）：
CPU 均值 0.70%、峰值 1.1%、P95 0.90%；工作集 45.5–47.8MB 有界波动、私有内存 20.0→21.9MB；
线程 45–53、句柄 479–491；495/495 次响应正常；无 WARN/ERROR、无崩溃转储；日志显示 49 次
队列循环（每 10.07 分钟一次）。按“播放 CPU ≤3% + 8h 长稳”口径，**UI-15 关闭为 ✅**，
证据见 [windows-round2-verification.md](windows-round2-verification.md) §2，原始数据
[soak-2026-12-03-8h.csv](assets/ui15/soak-2026-12-03-8h.csv)。遗留说明：负载为循环队列
（正弦 WAV + 三个短样例），未叠加滚动/扫描混合负载。

### 第 2 批：环境/硬件（第 2 周）

REL-03、REL-04、REL-05、AUD-04、UI-08、SYS-10。

- 统一用一张“环境矩阵”表记录：机器、OS 版本、显示缩放、音频设备、安装方式。
- 无法获得的硬件（USB DAC、双屏、第二台 Mac）标 `needs-hardware`，不阻塞代码合并。

### 长跑项：第 1 天就启动

NET-04 的 24h 采样已完成（2026-12-03 21:42 → 12-04 21:53，1438 次全 0）；剩余缺口是 pcap 抓包与场景隔离。

## 完成定义（DoD）

每项关闭必须同时满足：

- [ ] 有脚本或明确手工步骤；
- [ ] 有结果文件（路径、命令、日期、机器）；
- [ ] 矩阵行改为 ✅ 并链接证据；
- [ ] PR/issue 说明“改变了什么、没改变什么”；
- [ ] 不把“代码已实现”当成“验收已通过”。

## 版本策略

| 情况 | 处理 |
| --- | --- |
| 只补证据，不改代码 | 更新矩阵/文档，不重发版本 |
| LIB-01、REL-07 等代码/CI 改动 | 发 `0.1.1` |
| 只有硬件项未完成 | 保持 🟡，在 release notes 标注 `needs-hardware` |
| 全部 🟡 关闭 | 才考虑把 MVP 标为“完成”，并进入 1.0 门槛评估 |

## 建议的跟踪方式

在 GitHub 建 3 个 epic（不必 15 个独立 issue）：

1. `validation: performance & soak` — AUD-11、PL-03、PL-08、NET-04
2. `validation: platform & install` — AUD-04、UI-08、SYS-10、REL-03、REL-04、REL-05
3. `validation: release hardening` — AUD-02、LIB-01、REL-07

每个 epic 用 checklist 列对应项，关一项勾一项；矩阵作为唯一事实来源。