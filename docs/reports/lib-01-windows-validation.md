# LIB-01 验收证据：Windows 隐藏属性与目录监听

日期：2026-12-01  
环境：Microsoft Windows 10 专业版 10.0.19045（build 19045，AMD64，`DESKTOP-JVKHM19`）、Rust 1.99.1、Node 24.9.0、pnpm 10.11.0、BiuPlayer 0.1.0（便携模式 debug 构建，源码基线 `4bd3924` + 本项改动）。  
关联：[mvp-acceptance-matrix.md](mvp-acceptance-matrix.md) LIB-01、[remaining-validation-plan.md](remaining-validation-plan.md)、[Mvp.md](../Mvp.md) F-LIB-01。

## 改变了什么

- **Windows 隐藏属性**：`biu-library` 新增 `is_hidden` / `is_hidden_within`。除原有的 dotfile 约定外，Windows 下读取 `FILE_ATTRIBUTE_HIDDEN`（`0x2`），扫描时隐藏文件与隐藏目录整体跳过；库根目录自身即使带隐藏属性也仍会被扫描。
- **目录监听**：新增 `biu-library::watch` 模块（`notify = "9"`）。`LibraryWatcher` 用 `RecursiveMode::Recursive` 监听所有已添加目录，400 ms 防抖窗口内的事件合并后增量处理：新增/修改文件走 `import_file_into`，删除文件执行 `remove_track`，删除目录按前缀执行 `remove_tracks_under`；隐藏与排除路径的事件直接跳过。
- **路径兼容**：Windows 下 `canonicalize` 会产出 `\\?\D:\...` 形式，而 `notify` 事件是普通 `D:\...`。新增 `Database::path_variants`，`remove_track` / `remove_tracks_under` 同时尝试普通路径、canonical 路径及其 `\\?\` 变体，并对大小写做不敏感回退。
- **应用接线**：`LibraryState` 在 setup 时挂上 `AppHandle`；启动、添加/移除目录、扫描完成、设置中修改排除目录后都会重启监听（`library.watch = false` 时不启动）。监听回调发出 Tauri 事件 `library:changed`，媒体库页监听后自动刷新，无需手动点“刷新”。
- **测试**：新增 `src-tauri/crates/biu-library/tests/watch.rs` 6 个用例（增量增删改、隐藏/排除跳过、新目录递归、Windows 隐藏属性、真实 notify 集成、canonical 路径回归）。

## 没改变什么

- 扫描算法与 glob 语法未变（仍只支持 `*`、`**/`、`/**` 的简化形式，非完整 glob）。
- `settings.library.clean_missing` 仍未实现：删除只清理监听事件能覆盖到的文件/目录；库离线期间删除的文件需下次全量扫描才能发现。
- 设置界面仍只暴露“排除目录”，`library.watch` 开关存在于配置但无 UI（关闭需手改 `settings.json`）。
- 监听不覆盖：文件内容变化但 `mtime`/`size` 未变的替换（导入时会按“未变更”跳过）、网络盘/UNC 路径、极端事件风暴下的压力表现。

## 自动化验证

### 1. 单元 / 集成测试

```
cd src-tauri
$env:CARGO_TARGET_DIR='D:\biu-target-lib01'   # 见下方说明
cargo test -p biu-library
# 26 passed; 0 failed（catalog 2、migrations 4、playlists 4、scan 6、tag_formats 2、views 2、watch 6）
```

```
cargo test --workspace
# 75 passed; 0 failed（27 个测试二进制）
```

说明：本机 DSH 沙箱会限制“镜像位于仓库目录内”的进程写 `%TEMP%`，导致依赖 `std::env::temp_dir()` 的测试在默认 `target/` 下 `create_dir_all` 返回 `Os { code: 5, kind: PermissionDenied }`。把 `CARGO_TARGET_DIR` 指到仓库外（如 `D:\biu-target-lib01`）后测试二进制不受该限制，测试代码本身未因沙箱改动。

### 2. 静态检查

```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
# 均 exit 0
```

### 3. 脚本化端到端验收（真实应用进程）

脚本：`scripts/lib01-windows-acceptance.ps1`。它在临时目录准备便携模式应用（复制 `biuplayer.exe` + 空 `portable.flag`），用 Python `sqlite3` 预置一条库目录记录，然后依次启动应用、在磁盘上创建/删除文件并查询 `tracks` 表。

```
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\lib01-windows-acceptance.ps1 `
  -AppExe D:\biu-target-lib01\debug\biuplayer.exe `
  -WorkDir D:\biu-lib01-acceptance `
  -PythonExe <python.exe>
# acceptance PASSED (4 checks)
```

| 检查 | 结果 | 观测耗时 |
|---|---|---|
| 新建 `watched-add.mp3` → 曲目 +1 | 通过 | 459 ms |
| 删除该文件 → 曲目 -1 | 通过 | 444 ms |
| 隐藏属性文件（`FILE_ATTRIBUTE_HIDDEN`）→ 不索引 | 通过（3 s 窗口内 0 曲目） | 3000 ms |
| 隐藏目录及其内部文件 → 不索引 | 通过（3 s 窗口内 0 曲目） | 3000 ms |

应用日志 `D:\biu-lib01-acceptance\app\data\logs\biu.log.2026-11-30` 显示 `portable=true`、两次启动（建库后首次启动 + 预置目录后的二次启动）均正常，无监听相关 warning/error。用全新 `-WorkDir` 复跑：新建 457 ms、删除 442 ms，4 项检查同样通过。

### 4. 界面联动（手工）

1. 启动便携应用，打开“媒体库”，保持页面在前台；
2. 向库目录复制一个新的 `.mp3`；
3. 不点“刷新”，约 2.5 s 内页面曲目数 +1 并出现新行（`library:changed` → 前端 `refresh()`）。

截图（左：新增前 `1 首曲目`；右：新增后 `2 首曲目`，新行 `live-added`）：

![新增前](assets/lib01/library-before.png)
![新增后](assets/lib01/library-live-added.png)

## 结论

LIB-01 达标：Windows 隐藏属性跳过、目录增/改/删的增量索引、真实进程与界面联动均在本机可复现，证据齐全。残留限制见“没改变什么”，不影响本项关闭；按版本策略，本项代码改动随 `0.1.1` 发布。
