# 隐私与出站请求审计（NET-04）

> 归档日期：2026-11-25，2026-12-10 按签名应用内更新修订  
> 结论：应用代码默认零出站、无遥测、无账号体系；唯一出站行为是用户主动点击外链（交给系统浏览器），或在 `设置 → 关于 → 检查更新` 中主动触发的签名更新包下载。

## 审计方法

静态审计覆盖三处可能发起网络请求的地方：

1. 前端（`src/**`）：检查 `fetch(`、`XMLHttpRequest`、`WebSocket`、`sendBeacon`、`new Image()` 等。
2. Rust 依赖与源码（`src-tauri/**`）：检查 `reqwest`、`hyper`、`ureq`、`tauri-plugin-http`、`tauri-plugin-updater`、`sentry`、`telemetry`。
3. npm 依赖（`package.json`）：检查 `analytics`、`sentry`、`http`、`updater` 相关包。

复核命令（PowerShell）：

```powershell
Select-String -Path src\*.ts,src\*.tsx,src\**\*.tsx -Pattern 'fetch\(|WebSocket|XMLHttpRequest|sendBeacon'
Select-String -Path src-tauri\Cargo.toml -Pattern 'reqwest|http|updater|telemetry|sentry'
Select-String -Path package.json -Pattern 'updater|http|analytics|sentry'
```

2026-11-25 三条命令均无匹配。2026-12-10 起引入签名更新插件后：

- `Cargo.toml` 出现 `tauri-plugin-updater` / `tauri-plugin-process`，其传递依赖包含 `reqwest`，但只在用户点击“检查更新”时才会被调用；
- `package.json` 出现 `@tauri-apps/plugin-updater` / `@tauri-apps/plugin-process`，同样只在用户操作时 `invoke`；
- 前端仍然没有 `fetch(` / `WebSocket` / `XMLHttpRequest` / `sendBeacon`。

## 结论与证据

| 检查项 | 结果 |
| --- | --- |
| 遥测 / 崩溃上报服务 | 无。panic 只写本地 `crash-<ts>.log`，不发送 |
| 账号 / 登录 | 无 |
| 更新检查 | 仅“检查更新”按钮触发：请求 `https://github.com/tagecode/biu-player/releases/latest/download/latest.json`，有新版本时下载对应签名产物并用内置 minisign 公钥校验；不存在启动时自动检查，安装前需用户再次确认 |
| 网络请求库 | Rust 侧 `reqwest` 仅由 `tauri-plugin-updater` 引入，无其他 HTTP 调用方；Tauri 插件为 opener / single-instance / window-state / dialog / updater / process |
| 前端请求 | 无 fetch / XHR / WebSocket；所有数据来自 Tauri IPC |
| 启动行为 | 启动只读本地配置、数据库与队列文件，无网络调用 |
| 外链 | `Settings → 关于`、许可链接、更新说明；由系统默认浏览器打开 |
| 更新下载域名 | 仅 `github.com` / `objects.githubusercontent.com`（GitHub Releases 资产），无第三方更新服务器 |

## 已知边界

- `tauri.conf.json` 的 `security.csp` 为 `null`（未配置 CSP）。当前代码不发起请求，但缺少 CSP 意味着一旦引入远程内容就没有二次防线；建议在 P1 收敛为 `default-src 'self'`。
- WebView2 / WebKitGTK 运行时自身可能产生系统级更新或证书检查流量，不属于本应用代码行为，也不受应用控制。
- 本报告是静态审计；未做 24 小时抓包/DNS 观测（需真机与网络工具）。发布前建议补一次抓包并归档 pcap 摘要。
- 2026-12-10 之前的 `net04-pcap-validation.md` 抓包结论仍然成立：空闲/播放/扫描/主题等场景不会触达更新端点，因为更新检查只由按钮触发。
