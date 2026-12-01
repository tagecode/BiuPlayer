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

## 仍未覆盖

- **升级安装**：没有 0.1.1 安装包，未测 0.1.0 → 0.1.1 覆盖升级；
- **干净机**：本机已装 WebView2、存在历史开发数据，未验证“无 WebView2 / 全新用户”的安装路径；
- 系统级（`perMachine`）安装未测试。

因此 REL-03 在矩阵中保持 🟡，缺口收窄为上述三项。

## 复现方式

```powershell
# 安装包与安装目录都不要放在工作区内（沙箱限制），管理员/普通用户均可
Copy-Item src-tauri\target\release\bundle\nsis\BiuPlayer_0.1.0_x64-setup.exe D:\biu-nsis\
powershell -ExecutionPolicy Bypass -File scripts\nsis-smoke.ps1 `
  -Installer D:\biu-nsis\BiuPlayer_0.1.0_x64-setup.exe -InstallDir D:\biu-nsis\install
```
