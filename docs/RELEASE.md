# 发布流程

## 版本号

- 应用版本在 `package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 三处保持一致。
- 本文以 `0.1.0` 为例；发布新版本时同步替换。

## 发布前检查

```bash
pnpm install --frozen-lockfile
pnpm build
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

- 更新 `CHANGELOG.md`，把 `[Unreleased]` 改为新版本并补日期。
- 更新 `docs/release-notes/vX.Y.Z.md`。
- 确认 `release.yml` 中矩阵与产物名仍匹配。
- 人工冒烟：安装/绿色版启动、扫描、播放、歌词、托盘。

## 触发

```bash
git tag v0.1.0
git push origin v0.1.0
```

或在 Actions 页面手动运行 `release`。手动运行只构建产物和校验文件，不创建 Release。

## 工作流

`release.yml`：

1. `build`：Windows NSIS + 绿色 zip、macOS universal dmg（同一文件含 Apple Silicon 与 Intel）、Linux AppImage/deb/rpm。产物名为 `BiuPlayer_<version>_<os>_<arch>`，macOS 为 `BiuPlayer_<version>_macos_universal.dmg`。版本取自 `package.json`，`pnpm check:version` 保证三处清单一致。构建后在 runner 内校验产物：deb/rpm 包含 `usr/bin/biuplayer` 并打印元数据与 glibc 符号版本，AppImage 可执行，绿色 zip 含 `biuplayer.exe` + `portable.flag`，macOS 挂载 dmg 后对 app 内二进制 `lipo` 校验同时含 `x86_64`/`arm64`（tauri 出 dmg 后会删除中间 `.app`，不能直接检查 `bundle/macos`）。
2. `checksums`：汇总各平台安装包、`LICENSE`、`NOTICE`、`THIRD_PARTY_LICENSES.md` 与 `sbom.spdx.json`，生成 `SHA256SUMS.txt`；并断言每个平台恰好一个产物（Windows setup/绿色版 zip、macOS universal dmg、Linux AppImage/deb/rpm），缺失或重名直接失败。完整许可证正文仍留在仓库 `LICENSES/`，不再上传 `README.md` 等重复文本。
3. `linux-smoke`：在 `ubuntu-22.04` 上安装 deb，检查 `ldd` 无未解析库，再用 `dbus-run-session + xvfb-run` 启动 20s 不崩溃；证明 Linux 产物能在 22.04 运行时依赖下启动。该作业失败会阻塞 `release`。
4. `release`：仅在 tag 上运行，校验 tag 与 `package.json` 版本一致，从 `CHANGELOG.md` 提取对应版本段落作为正文，创建 **draft** Release，只附安装包、`LICENSE`、`NOTICE`、`THIRD_PARTY_LICENSES.md`、`SHA256SUMS.txt` 和 `sbom.spdx.json`。

`macos-smoke.yml`：每周一 03:00 UTC（也可手动触发）构建 universal dmg，挂载 dmg 后用 `lipo` 校验二进制同时含 arm64 与 x86_64。`ci.yml` 不再跑 macOS，发版前的 macOS 回归由这条冒烟覆盖。

> GitHub 托管的 macOS arm64 机器偶尔在排队阶段被平台取消（日志只有 “not acquired by Runner”），不是构建失败；在 Actions 页面或 `gh run rerun --failed` 重跑该 job 即可。

## 构建矩阵自检

改完 `release.yml` 后不必等正式发版：在**临时 tag** 上跑一遍完整矩阵即可（`release` 作业会因 tag 与版本不符而失败，这属于预期，build/checksums/linux-smoke/attest 都会真实执行），验证完删除 tag：

```bash
git tag -f v<version>-ci-check && git push -f origin refs/tags/v<version>-ci-check
# 检查 Actions 结果后
git push origin :refs/tags/v<version>-ci-check && git tag -d v<version>-ci-check
```

2026-12-09 的验证结果（run 48330047450）：Windows setup/绿色版、Linux AppImage/deb/rpm（22.04 冒烟启动通过）、macOS universal dmg（挂载后 `lipo` 含 `x86_64` + `arm64`）、checksums、attest 全部通过；产物仅保留安装包 + `LICENSE`/`NOTICE`/`THIRD_PARTY_LICENSES.md`/`sbom.spdx.json` + `SHA256SUMS.txt`。

2026-12-10 正式发布 v0.1.2（run 48346888483）：同一矩阵全部通过，Release 共 11 个资产；发布后逐一下载并校验 `SHA256SUMS.txt`，setup、绿色版 zip、deb、rpm、macOS universal dmg 的 SHA256 均一致（AppImage 因本机网络多次截断未能本地复算，其发布资产大小 86,845,944 字节与构建产物一致）。

## 发布草稿

- 打开 GitHub Releases，检查 draft 的产物、标题与正文（正文来自 CHANGELOG 对应版本；为空会直接失败）。
- 确认 `SHA256SUMS.txt` 与产物一一对应。
- 手动 Publish。

## 未签名说明

本项目不签名、不公证：

- macOS Gatekeeper 会拦截，需要右键打开或 `xattr -dr com.apple.quarantine`。
- Windows SmartScreen 会提示，需要“更多信息 → 仍要运行”。
- 发布说明必须保留上述提示。

## 回滚与撤回

已按 [rel-08-rollback-drill.md](reports/rel-08-rollback-drill.md) 在真实 Release 上演练：

1. **撤回有问题的发布**：`gh release edit vX.Y.Z --draft`。Release 立即从公开页面消失（URL 变为 untagged），但 tag 仍保留；不要为了撤回而强推/删除 tag。
2. **标记为预发布**：`gh release edit vX.Y.Z --prerelease`，保留可下载性但不会成为 Latest。
3. **修复**：从修复提交打新 patch tag（如 `v0.1.1`），生成新 Release；不覆盖旧资产。
4. **清理演练/废弃 tag**：`gh release delete <tag> --cleanup-tag --yes`。
5. **公告**：在 Release notes / 仓库公告说明问题范围、受影响版本、建议升级版本。

原则：已发布版本不可变；撤回只改 Release 可见性，修复走新版本。
