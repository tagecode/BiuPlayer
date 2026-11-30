# MVP 剩余 9 项部分验收的处理方案

> 基线：v0.1.0（tag `72c9a8a`）；2026-12-01 复核 42✅ / 9🟡 / 0⛔  
> 日期：2026-11-30（更新 2026-12-01）  
> 关联：[mvp-acceptance-matrix.md](mvp-acceptance-matrix.md)、[Mvp.md](../Mvp.md) §7.5
>
> 执行状态：第 1 批 AUD-02、AUD-11、PL-03、PL-08、REL-07 已关闭，证据见 [validation-batch1.md](validation-batch1.md)；LIB-01 已于 2026-12-01 关闭，证据见 [lib-01-windows-validation.md](lib-01-windows-validation.md)。本文件保留剩余 9 项及后续批次。

## 结论

这 9 项**不阻塞 v0.1.1 作为预览版发布**，但也不应把 🟡 直接改成 ✅。
处理原则：

1. **证据优先**：只有拿到可复现的命令、机器/系统、日期与结果，才更新矩阵。
2. **按缺口类型分批**：自动化能关的、需要硬件的、需要长时间运行的、需要补工程的，分开排期。
3. **不改发布语义**：0.1.0 已发布；证据补齐不重打 tag，代码修复走 0.1.1。
4. **公开透明**：release notes 与矩阵保留“部分完成”，不用“已验证”措辞替代。

## 剩余 9 项分解

| ID | 还缺什么 | 关闭方式 | 环境 | 估时 |
| --- | --- | --- | --- | ---: |
| AUD-04 | USB 声卡真机拔插 | 播放中拔出 USB DAC，断言 ≤2s 回退默认设备并恢复位置；再插回验证 | USB DAC + Win/macOS | 0.5d |
| UI-08 | 双屏 150% | 双显示器 150% 缩放，验证位置/尺寸恢复、无越界；记录截图 | 双屏环境 | 0.5d |
| UI-15 | 播放 CPU ≤3%、8h 长稳 | 启动 `scripts/soak.ps1 -Hours 8`，采样 CPU/RSS/句柄/播放错误 | Win 真机 + 音频 | 1d + 8h |
| SYS-10 | 便携跨机恢复 | 便携目录拷到另一台机器/干净用户，验证设置、库、播放列表、相对路径 | 第二台机器/VM | 0.5d |
| NET-04 | 24h 零出站 | 空闲/播放/扫描各场景跑 24h 抓包，确认无外部连接；保留 pcap 摘要 | 本机 + 24h | 0.5d + 24h |
| REL-03 | 干净机 NSIS 安装/升级/卸载 | 干净 Win VM 跑 `scripts/nsis-smoke.ps1`，检查文件/快捷方式/注册表/卸载残留 | 干净 Win VM | 1d |
| REL-04 | dmg 双架构真机 | Intel 与 Apple Silicon 各打开一次，验证 Gatekeeper 绕过与启动 | 两台 Mac/VM | 0.5d |
| REL-05 | Ubuntu 24.04/Wayland | 24.04 Wayland 启动、播放、扫描、截图；记录 WebKitGTK 版本 | Ubuntu 24.04 VM | 1d |
| REL-08 | 回滚演练 | 用预发布 tag 演练“发布→发现问题→撤回/标记→发补丁”，写 runbook | 仓库 | 0.5d |

剩余 9 项合计约 **7–9 人日**，另有 8h/24h 墙钟时间。

## 分批执行

### 第 1 批：可自动化（已完成）

AUD-02、AUD-11、PL-03、PL-08、REL-07 已完成；LIB-01 于 2026-12-01 完成（`is_hidden` 读 `FILE_ATTRIBUTE_HIDDEN`、`notify` 目录监听增量索引、6 个 watch 测试与脚本化端到端验收，见 [lib-01-windows-validation.md](lib-01-windows-validation.md)），第 1 批全部关闭。

- 前四项补测试/基准，产出 `docs/reports/validation-*.md`。
- REL-07 改 CI，先只上传 attestation/SBOM，不阻塞构建。
- LIB-01 作为独立代码改动提交，未与纯测试改动混杂；代码随 `0.1.1` 发布。

### 第 2 批：环境/硬件（第 2 周）

REL-03、REL-04、REL-05、AUD-04、UI-08、SYS-10。

- 统一用一张“环境矩阵”表记录：机器、OS 版本、显示缩放、音频设备、安装方式。
- 无法获得的硬件（USB DAC、双屏、第二台 Mac）标 `needs-hardware`，不阻塞代码合并。

### 长跑项：第 1 天就启动

UI-15 的 8h soak 与 NET-04 的 24h 抓包并行跑，避免最后一周才暴露问题。

### 最后：REL-08

发布演练放在证据基本齐后，用 `v0.1.1-rc.1` 之类预发布 tag 演练回滚，不碰已发布的 `v0.1.0`。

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

1. `validation: performance & soak` — AUD-11、PL-03、PL-08、UI-15、NET-04
2. `validation: platform & install` — AUD-04、UI-08、SYS-10、REL-03、REL-04、REL-05
3. `validation: release hardening` — AUD-02、LIB-01、REL-07、REL-08

每个 epic 用 checklist 列对应项，关一项勾一项；矩阵作为唯一事实来源。