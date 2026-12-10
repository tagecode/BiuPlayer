# 安装与卸载

## Windows

### 安装版

1. 下载 `BiuPlayer_0.1.0_windows_x64-setup.exe`。
2. 若 SmartScreen 提示，选择“更多信息 → 仍要运行”。
3. 按向导安装，默认当前用户目录，不需要管理员权限。

卸载：设置 → 应用 → 已安装的应用 → BiuPlayer → 卸载。

### 绿色版

1. 下载 `BiuPlayer_0.1.0_windows_x64-portable.zip` 并解压到任意目录。
2. 运行 `BiuPlayer.exe`。
3. 依赖 WebView2 Runtime；Win10 1809+ 通常已自带。

绿色版不带 `portable.flag` 时，数据写入 `%APPDATA%\BiuPlayer`；若在 `BiuPlayer.exe` 旁放一个空的 `portable.flag`，则配置、数据库与缓存全部落在 `<exe>/data`，可随 U 盘带走。

## macOS

1. 下载 `BiuPlayer_<version>_macos_universal.dmg`。同一镜像包含 Apple Silicon（arm64）和 Intel（x86_64），系统会运行对应切片。v0.1.1 及更早版本仍是分开的 `macos_x64` / `macos_arm64` 两个 dmg。
2. 打开 dmg，把 `BiuPlayer.app` 拖到“应用程序”。
3. 首次启动右键应用 →“打开”，或执行：

```bash
xattr -dr com.apple.quarantine /Applications/BiuPlayer.app
```

未签名、未公证，系统可能提示“无法验证开发者”。

卸载：把 `BiuPlayer.app` 移到废纸篓；如需清除数据，删除：

```bash
rm -rf ~/Library/Application\ Support/BiuPlayer
rm -rf ~/Library/Caches/BiuPlayer
rm -rf ~/Library/Logs/com.tagecode.biuplayer
```

## Linux

### AppImage

```bash
chmod +x BiuPlayer_0.1.0_linux_x64.AppImage
./BiuPlayer_0.1.0_linux_x64.AppImage
```

需要 FUSE2；没有 FUSE 时：

```bash
./BiuPlayer_0.1.0_linux_x64.AppImage --appimage-extract-and-run
```

### deb

```bash
sudo apt install ./BiuPlayer_0.1.0_linux_x64.deb
```

卸载：`sudo apt remove biuplayer`。

### rpm

```bash
sudo rpm -i BiuPlayer-0.1.0-1.x86_64.rpm
```

卸载：`sudo rpm -e biuplayer`。

Linux 需要 WebKitGTK 4.1；Ubuntu 22.04 已由 CI 在 Xvfb 下冒烟，Ubuntu 24.04/Wayland 尚未真机验证；Ubuntu 20.04 只有 4.0，不兼容。

## 更新

设置 → 关于 → 检查更新 会读取 GitHub Releases 的 `latest.json`，下载签名更新包、用内置公钥校验后安装，再提示重启。

| 安装方式 | 应用内更新 |
| --- | --- |
| Windows 安装版（NSIS） | 支持 |
| Windows 绿色版 zip | 不支持，请解压新版本覆盖 |
| macOS dmg / .app | 支持 |
| Linux AppImage | 支持（需要从 AppImage 启动） |
| Linux deb / rpm | 不支持，请用包管理器安装新版本 |
| 便携模式（`portable.flag`） | 视安装方式而定；数据在 `<exe>/data`，升级前先备份 |

v0.1.2 及更早版本没有内置 updater，需要手动下载一次新版本；从第一个带更新功能的版本起才能应用内升级。

## 数据位置

| 平台 | 数据 | 日志 |
| --- | --- | --- |
| Windows | `%APPDATA%\BiuPlayer` | `%LOCALAPPDATA%\BiuPlayer\logs` |
| macOS | `~/Library/Application Support/BiuPlayer` | `~/Library/Logs/com.tagecode.biuplayer` |
| Linux | `$XDG_DATA_HOME/BiuPlayer` | `$XDG_CACHE_HOME/BiuPlayer/logs` |
| 便携模式 | `<exe>/data` | `<exe>/data/logs` |

便携模式：在可执行文件旁放一个 `portable.flag` 文件。

## 校验下载

```bash
sha256sum -c SHA256SUMS.txt
# macOS
shasum -a 256 -c SHA256SUMS.txt
```

## 命令行添加

```bash
BiuPlayer --playlist <playlist-id> <file-or-dir>...
```

`playlist-id` 可在播放列表详情页地址 `#/playlists/<id>` 查看。文件会先入库再加入；目录会递归扫描。重复曲目不会重复加入。
