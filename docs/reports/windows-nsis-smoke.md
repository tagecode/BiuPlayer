# Windows NSIS 安装包冒烟（2026-11-27 构建，2026-12-01 复验通过）

日期：2026-12-01（初版 2026-11-27）  
范围：REL-03（NSIS 安装/升级/卸载无残留）、REL-02（绿色版数据随目录）。  
复验结果见 [windows-round2-verification.md](windows-round2-verification.md) §1。

## 构建

`pnpm tauri build --bundles nsis` 首次失败在 `Downloading nsis-3.13.zip` 超时。
手动补齐 bundler 期望的工具链后构建成功：

- NSIS 3.13 解压 `%LOCALAPPDATA%\tauri\NSIS`（`makensis.exe` 必须在根层）；
- `nsis_tauri_utils.dll` 0.5.3 放到 `NSIS\Plugins\x86-unicode\additional\`；
- 产物：`src-tauri/target/release/bundle/nsis/BiuPlayer_0.1.0_x64-setup.exe`（4,729,825 字节）。

## 冒烟脚本

`scripts/nsis-smoke.ps1`（Windows PowerShell 5.1 兼容）流程：

1. 静默安装 `/S /D=<目标目录>`，等待安装器退出；
2. 断言 `BiuPlayer.exe`、`uninstall.exe`、开始菜单快捷方式、`HKCU\...\Uninstall` 键存在；
3. 在安装目录写 `portable.flag`，启动 6 秒，断言 `data\logs` 被创建（便携模式数据随程序目录）；
4. 静默卸载，断言 exe/快捷方式/注册表键均被移除。

## 根因更正（2026-12-01）

初版把“安装器静默安装为空操作”归因于宿主 `%TEMP%` ACL 异常，该结论**不成立**。
真实原因是当前会话的沙箱限制：**可执行映像位于工作区 `D:\project\BiuPlayer` 下时，进程只能写工作区内的路径**。

证据：

- 同一个 rustc 探针程序放在 `%TEMP%` 下运行可正常创建目录/写文件；复制到工作区 `src-tauri\target` 后再运行，写 `%TEMP%` 返回 `Os { code: 5, kind: PermissionDenied }`；
- 初版“`TEMP` 指到可写目录后 `/S` 返回 0 但不创建文件”，是因为安装目标目录仍在工作区外，文件写入被沙箱拒绝，NSIS 静默忽略；
- 把**安装包与安装目录都放到工作区外**（`D:\biu-nsis\`）后，同一脚本一次通过 11/11 项检查。

## 复验结果（2026-12-01，本机）

| 检查 | 结果 |
| --- | --- |
| 静默安装退出码 | 0 |
| `BiuPlayer.exe` / `uninstall.exe` | 已安装 |
| 开始菜单快捷方式 | 已创建 |
| `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\BiuPlayer` | 已创建 |
| 安装后启动 | 进程存活，日志写入安装目录 `data\logs` |
| 静默卸载退出码 | 0 |
| 卸载后 exe / 快捷方式 / 注册表键 | 全部移除 |

安装前本机无 BiuPlayer 快捷方式与卸载注册表键。日志：`D:\biu-nsis\smoke.log`。

## 升级复验：0.1.0 → 0.1.1（2026-12-01）

为了验证覆盖升级，用当前 HEAD 代码临时把三个清单版本号改为 `0.1.1`，构建出
`BiuPlayer_0.1.1_x64-setup.exe`（4,815,961 字节）后**立即还原版本号**——该安装包只是本地
测试产物，不代表已发布 0.1.1。

脚本 `D:\biu-nsis\upgrade-smoke.ps1`：先静默安装 0.1.0 并校验版本/二进制，再在**同一目录**上
覆盖安装 0.1.1，逐项断言版本号替换、卸载项唯一、快捷方式保留、应用可启动，最后静默卸载并检查残留。

| 检查 | 结果 |
| --- | --- |
| 0.1.0 静默安装退出码 / 版本号 | 0 / 0.1.0 |
| 0.1.1 覆盖安装退出码 | 0 |
| 注册表版本号 | 0.1.1 |
| `BiuPlayer.exe` 哈希 | 已被替换 |
| 卸载项数量 | 1（无重复残留项） |
| 开始菜单快捷方式 | 保留 |
| 升级后启动 | 进程存活 6 秒 |
| 静默卸载 / 目录 / 快捷方式 / 注册表 | 退出 0，全部清除 |

结果：**14/14 项通过**，日志 `D:\biu-nsis\upgrade.log`。说明 NSIS 覆盖升级会替换程序文件、
更新 `DisplayVersion`、保留单条卸载项并正常清理，`/D=` 指定的自定义目录也能沿用。

注意：以上是本地临时构建；0.1.1 已于 2026-12-04 正式发布，发布产物复验见下一节。

## 正式发布产物复验：v0.1.1（2026-12-04）

0.1.1 由 tag `v0.1.1` 触发 release 工作流构建，发布地址
<https://github.com/tagecode/biu-player/releases/tag/v0.1.1>，共 16 个资产，含
`BiuPlayer_0.1.1_windows_x64-setup.exe`（4,814,190 字节）与 `SHA256SUMS.txt`。

拿到 CI 产物后在本机复核哈希并复跑安装冒烟：

```powershell
gh release download v0.1.1 --pattern "BiuPlayer_0.1.1_windows_x64-setup.exe" --dir D:\biu-nsis\release-011
(Get-FileHash D:\biu-nsis\release-011\BiuPlayer_0.1.1_windows_x64-setup.exe -Algorithm SHA256).Hash
# c3b07985296a9f5c405d8068745410afaca54ee0c81b7b0af44f5e2d2ad069c6 == SHA256SUMS.txt 对应行

powershell -ExecutionPolicy Bypass -File scripts\nsis-smoke.ps1 `
  -Installer D:\biu-nsis\release-011\BiuPlayer_0.1.1_windows_x64-setup.exe -InstallDir D:\biu-nsis\install-ci
# nsis smoke: 11 checks passed
```

结果：SHA256 与 `SHA256SUMS.txt` 一致；已发布安装包静默安装→开始菜单快捷方式 / HKCU 卸载项→
便携启动并写日志→静默卸载，**11/11 通过**；安装目录、快捷方式、卸载注册表项卸载后
`Test-Path` 均为 False（无残留）。CI 产物与本机构建体积差 1.6 KB（构建环境不同），行为一致。

## 仍未覆盖

- **干净机**：本机已装 WebView2、存在历史开发数据，未验证“无 WebView2 / 全新用户”的安装路径；
- 系统级（`perMachine`）安装未测试；
- 发布产物已复验，但“干净机 + 正式 release 产物”的组合仍未跑。

因此 REL-03 在矩阵中保持 🟡，缺口收窄为上述三项。

## 复现方式

```powershell
# 安装包与安装目录都不要放在工作区内（沙箱限制），管理员/普通用户均可
Copy-Item src-tauri\target\release\bundle\nsis\BiuPlayer_0.1.0_x64-setup.exe D:\biu-nsis\
powershell -ExecutionPolicy Bypass -File scripts\nsis-smoke.ps1 `
  -Installer D:\biu-nsis\BiuPlayer_0.1.0_x64-setup.exe -InstallDir D:\biu-nsis\install
```
