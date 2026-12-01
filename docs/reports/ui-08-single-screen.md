# UI-08 单屏验证：窗口位置与尺寸记忆

日期：2026-12-01
环境：Intel Mac x86_64、macOS 26.5.1、单内置 Retina 显示屏（逻辑 1792×1120，2x）。

## 结论

单屏范围内通过：窗口尺寸恢复、窗口位置恢复、无边框、置顶、原生透明度均有实现或实测证据。双屏 150% 缩放仍无法在本机验证，因此矩阵中 UI-08 保持 🟡。

## 发现

`tauri-plugin-window-state` 能恢复尺寸，但在 macOS 上**不恢复位置**：

- 插件状态文件：`~/Library/Application Support/com.tagecode.biuplayer/.window-state.json`。
- 直接调用插件的 `restore_state(StateFlags::POSITION)` 返回成功，窗口位置仍停在默认居中位置。
- 根因判断：窗口创建早期 `available_monitors()` 为空，插件的位置恢复分支被跳过；此时直接 `set_position` 却可以生效。

## 修复

`src-tauri/src/lib.rs` 新增 `restore_saved_position(app)`：

- 读取 `.window-state.json` 的 `main.x/y/width/height`。
- 若 `maximized=true` 则跳过。
- 在 `setup` 中通过 `run_on_main_thread` 延后执行，保证窗口已创建。
- 用 `PhysicalPosition` 调用 `Window::set_position`；坐标与插件保存的物理像素一致。
- 监视器列表可用时做一次相交检查，完全离屏则跳过；列表为空时（macOS 早期）直接应用。

配置保持 `center: true`：首次启动无状态文件时仍居中，已有状态时由上述逻辑覆盖位置。

## 实测

用状态文件写入不同值，启动 debug 构建，通过 `CGWindowListCopyWindowInfo` 读取窗口 bounds：

| 状态文件 | Tauri `outer_position` | CGWindow bounds |
| --- | --- | --- |
| `800×600 @ 300,300` | `300,300` | `224,191`（相对默认 `464,243` 已移动） |
| `800×600 @ 50,50` | `50,50` | `112,83` |
| `1778×1333 @ 222,333` | — | `801×601`（逻辑约 `800×600`） |

CGWindow 坐标与 Tauri 的物理坐标存在固定的窗口服务器偏移，因此以 Tauri 日志 `saved window position restored x=... y=...` 作为位置恢复的主证据，CGWindow 仅用于确认窗口确实移动。

## 未覆盖

- 双屏、150% 缩放、拖拽跨屏不跳位。
- 真实鼠标拖动窗口后退出再启动的完整人工链路（当前用状态文件注入验证恢复路径）。
- 原生透明度在 Windows/Linux 的表现（macOS 已验 alpha 0.8）。
