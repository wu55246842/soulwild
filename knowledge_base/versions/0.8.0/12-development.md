# 12　开发环境、运行与故障处理

**适用版本**　Rust 2021 edition，包名 soulwild，工作区 0.1.0。以下命令在 Windows PowerShell 从项目根目录执行。该目录必须含 Cargo.toml、Cargo.lock、src 和 ui。本机验证环境为 rustc 1.75.0、Node v26.7.0，未验证最低版本。

## 最短可重复流程

需要可用的 Rust 与 Cargo、Windows 构建工具链。Node 仅用于界面逻辑测试。默认模式不要求下载模型或提供密钥。首次拉取需要获取 Cargo.lock 指定的依赖，已缓存时可加 --offline。

```powershell
rustc --version
cargo --version
node --version
cargo test --locked --release
node tests/ui.cjs
cargo build --locked --release
.\target\release\soulwild.exe --test-world
```

在浏览器打开 http://127.0.0.1:4388/ 。先确认页面上的三名旅人、地图和监控面板。若读到上次暂停的进度，点 1×。先试改一个测试旅人的愿望，观察下一站与手记，再试保存退出和重新启动。不要用正式世界进行覆盖测试。测试世界沿用已有设定，可能不再是默认模板。

| 运行方式 | 结果 |
|---|---|
| 双击 Play.cmd | 若 release 程序不存在，先执行锁定构建。存在时直接运行，不自动重编译 |
| soulwild.exe | 使用正式端口 4387、正式存档 world.json、Rust 规划器 |
| --test-world | 使用 4388 和 check.json，可与正式世界隔离 |
| --local | 尝试启动本地 CPU 模型。缺少依赖时退回规则模式。可选 setup-model.ps1 用于恢复开发环境 |
| --openrouter | 从进程环境读取 OPENROUTER_API_KEY。启动新一轮计数，会产生真实请求。与 --local 同时指定时优先云端 |
| --openrouter --resume-trial | 从匹配的试跑快照恢复累计用量。仅在世界与试跑文件配对、费用已核对时使用 |

不要把真实密钥写在源码、命令行参数、测试样例、提交消息或日志中。开发机本地配置与构建产物均不随源码分发。只需验证规则或页面时，使用默认模式。关闭浏览器不会终止模拟。需要暂停调用时先停用 API，等在途请求返回后再保存退出。

## 改动与调试

- 调整旅人偏好先写同种子对照测试，分别检查意图、目的地和最终结算。修改模型响应结构时同时更新 cloud.rs 的请求、校验、测试和监控。
- 修改地图必须验证新种子、固定种子与旧存档。改 UI 后先运行 Node 测试，保存退出正在使用同一程序文件的实例，再重新编译。Windows 可能锁定正在运行的 exe。
- 自动验证使用独立测试数据。运行 cargo fmt、cargo clippy、cargo test 与界面测试后检查 Git 差异，尤其注意当前工作区中已有的未提交改动。
- 调试监控可仅读取下列聚合数据，避免在终端展开旅人的个人设定。

```powershell
$state = Invoke-RestMethod -Uri 'http://127.0.0.1:4388/state'
$state | Select-Object tick, speed, saved, thinking
$state.cloud.stats
$state.progress | Select-Object actions, max_gap, chosen, arrivals, resolved
```

## 备份、恢复和隔离

保存退出后，把同一时刻的文件复制到本机忽略目录。以下命令新建备份，不覆盖已有备份。

```powershell
$backup = Join-Path 'saves' ('backup-' + (Get-Date -Format 'yyyyMMdd-HHmmss'))
New-Item -ItemType Directory -Path $backup -ErrorAction Stop
Copy-Item -LiteralPath 'saves/world.json' -Destination $backup -ErrorAction Stop
if (Test-Path -LiteralPath 'saves/world.trial.json') {
    Copy-Item -LiteralPath 'saves/world.trial.json' -Destination $backup
}
Get-ChildItem -LiteralPath $backup | Select-Object Name,Length
```

恢复前先备份当前状态，确认目标存档的种子与来源。优先在单独工作副本中把备份当作 check.json 运行，核对人物、时间和地点后再替换正式槽。恢复世界不代表服务商账单回滚，旧预算不得作为新的支付授权。没有匹配快照时用离线模式排查。

## 故障速查

| 症状 | 先核对 | 处理和复测 |
|---|---|---|
| 启动立即退出 | 端口占用、文件是否完整、是否正确运行 release | 使用控制台读简短错误，确认已有进程身份，优先打开已有实例。不要终止未知进程 |
| 页面返回 400 | Host、Origin、端口、Content-Type、字段长度 | 使用 127.0.0.1 的正确端口。按第 11 章检查参数 |
| 改了 HTML 没变化 | 是否仍运行旧 exe | 保存退出、重新编译、启动并刷新 |
| 角色不动 | 速度、tired、目标是否冷却、当前步数 | 先检查是否暂停，再比较连续两个快照。长期无互动用第 13 章流程复现 |
| 无云端决策 | 是否启用、预算、请求上限、错误码、等待周期 | 检查 stats，鉴权错误不反复重试。演示可回到离线模式 |
| 存档失败 | 目录权限、磁盘、是否被其他程序锁定 | 保持现有实例，修复环境后再存。确认 saved=true 和目标文件可读 |
| 读档失败 | 截断、版本或试跑 tick 不匹配 | 隔离原件，验证备份，禁止用空白世界覆盖证据 |

实际测试命令见 [质量验证](14-qa.md)。开发手册涉及本地构建，最终玩家交付标准另见 [发行检查](15-release.md)。

