# REL-08 回滚演练

日期：2026-12-01  
仓库：`tagecode/biu-player`，演练基线 `4011713`（`v0.1.0` 仍为 Latest）。  
目的：在不触碰已发布 `v0.1.0` 的前提下，演练“发布预发布版 → 发现问题 → 撤回 → 发补丁预发布 → 清理”的完整 Release 状态流转。

## 前置

- `v0.1.0` 为 Latest，15 个资产。
- 为避免 `v*` tag 触发真实构建，演练前临时执行 `gh workflow disable release.yml`；演练后已重新 enable。
- 使用一次性 tag：`v0.1.1-rc.1-drill`、`v0.1.1-rc.2-drill`。

## 步骤与结果

### 1. 创建 rc.1 draft

```
gh release create v0.1.1-rc.1-drill --target 4011713 --draft --prerelease \
  --title "Rollback drill 0.1.1-rc.1" --notes-file /tmp/rollback-notes.md
```

结果：`isDraft=true`、`isPrerelease=true`，release URL 为 `untagged-2d066fec4cdc9a4e6807`（draft 尚未绑定可访问 tag URL）。

### 2. 发布为 prerelease

```
gh release edit v0.1.1-rc.1-drill --draft=false --prerelease
```

结果：

- `isDraft=false`、`isPrerelease=true`
- URL：https://github.com/tagecode/biu-player/releases/tag/v0.1.1-rc.1-drill
- `publishedAt=2026-12-01T02:45:55Z`
- tag 指向 `401171309cc3a3e6e1d8ab426156ab73d7f1eb25`

### 3. 模拟发现问题并撤回到 draft

```
gh release edit v0.1.1-rc.1-drill --draft
```

结果：命令 exit 0；`isDraft=true`、`isPrerelease=true`，URL 变为 `untagged-6a1446c96244637245a0`，公开的 tag 页面不再可访问；**tag 本身仍保留**（`refs/tags/v0.1.1-rc.1-drill`）。说明撤回以“隐藏 Release”实现，不自动删除 tag。

### 4. 发补丁预发布

```
gh release create v0.1.1-rc.2-drill --target 4011713 --draft --prerelease \
  --title "Rollback drill 0.1.1-rc.2" --notes-file /tmp/rollback-notes2.md
gh release edit v0.1.1-rc.2-drill --draft=false --prerelease
```

结果：`isDraft=false`、`isPrerelease=true`，`publishedAt=2026-12-01T02:46:35Z`；`gh release view --json tagName` 仍返回 `v0.1.0`，**Latest 未被 prerelease 改写**。

### 5. 清理

```
gh release delete v0.1.1-rc.1-drill --cleanup-tag --yes
gh release delete v0.1.1-rc.2-drill --cleanup-tag --yes
gh workflow enable release.yml
```

结果：无 drill release、无 drill tag，`release.yml` 恢复 active；`v0.1.0` 仍为 Latest、15 个资产。

## 结论

REL-08 的回滚/撤回路径已在真实 GitHub Release 上演练：

- 已发布 Release 可以 `--draft` 撤回，公开页面立即变为 untagged；
- 撤回不会删除 tag，需显式 `--cleanup-tag` 或保留 tag 走补丁；
- prerelease 不会抢占 Latest；
- 补丁可用新 tag 重发，不覆盖旧资产。

## 边界

- 本次只演练 Release 状态流转，未上传构建产物，未验证“二进制回滚/旧版本下载链接保留”。
- 未在事故窗口内演练“撤回后通知用户/回滚公告”；这部分写入 `docs/RELEASE.md` 的 runbook。
- 演练期间临时禁用 release workflow，避免一次性 tag 触发真实构建；生产事故中不应禁用，直接让 tag 构建失败/停止即可。
