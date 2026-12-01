# REL-04 部分验收：macOS dmg 双架构

日期：2026-12-01  
主机：Intel Mac（`uname -m` = `x86_64`），macOS 26.5.1（25F80），单内置 Retina 显示器（3072×1920）。  
资产：v0.1.0 的 `BiuPlayer_0.1.0_macos_x64.dmg`、`BiuPlayer_0.1.0_macos_arm64.dmg`。

## 校验和

两份 dmg 均从 GitHub Release 下载，并按 `SHA256SUMS.txt` 校验：

```
BiuPlayer_0.1.0_macos_arm64.dmg: OK
BiuPlayer_0.1.0_macos_x64.dmg: OK
```

## x64 dmg（本机原生）

- 挂载后二进制：`Mach-O 64-bit executable x86_64`。
- 签名：`codesign -dv` 报 `code object is not signed at all`；`spctl --assess --type execute` 返回 `rejected` / `source=no usable signature`。
- 加 `com.apple.quarantine` 后 `open -n`：进程从 AppTranslocation 路径启动（`.../AppTranslocation/.../d/BiuPlayer.app/Contents/MacOS/biuplayer`），说明 Gatekeeper 未阻止启动；未截取可能出现的首次确认对话框。
- 移除 quarantine 后从 `/tmp/biu-rel04/BiuPlayer.app` 启动成功，日志：

```
INFO biuplayer_lib::logging: BiuPlayer logging initialized
INFO biuplayer_lib: application paths resolved portable=false
INFO biuplayer_lib::commands::windowing: window decorations updated frameless=false
```

- 未做屏幕截图：本机 `screencapture` 报 `could not create image from display`（屏幕录制权限不可用）。

## arm64 dmg

- 挂载后二进制：`Mach-O 64-bit executable arm64`（thin）。
- 包标识：`com.tagecode.biuplayer`，版本 0.1.0，`LSMinimumSystemVersion=10.13`。
- 本机为 Intel，无法执行 arm64 二进制，因此**未做启动验证**；仅确认产物架构正确、校验和通过。

## 结论

REL-04 仍为部分达标：

- x64：产物校验、未签名状态、Gatekeeper 拒绝评估、quarantine 下启动、正常启动与日志均已验证。
- arm64：只验证了产物架构与校验和，缺少 Apple Silicon 真机/VM 启动验证。

## UI-08 顺带结论

本机只有一块内置显示器，无法构造“双屏 150% 缩放”环境；UI-08 的双屏部分未验收，保持 🟡。
