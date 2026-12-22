# 52　航行指南、群岛供需与 Steam 本地集成

**0.11.0 试玩版**　Windows x64。独立包解压后打开 Soulwild.exe，系统需具备 WebView2 Runtime。首次试玩建议备份旧档，选择空槽开启完整旅程。新统计字段兼容格式 22，旧档中此前未记录的连续缺货天数从 0 开始。使用旧引擎回写可能丢失新统计。

## 五港新景和航行指南

- 城镇升级后，五岛出现各自的屋顶、塔楼、阶地与灯笼。开战时，五位首领和遗迹守卫各有独立轮廓、法阵和分段血条，首领带王冠。暂停或减少动态效果时停止战斗粒子移动。
- 在地图按 G，或从航海日志点「指南」。优先处理等待中的选择和潮窟行动，还可以查看战斗地点、战争封锁和连续缺货最久的两个品类。定位会退出跟随并放大目标区域。F 恢复跟随，M 查看全图。指南不会自动花钱、停战或更改旅人意愿。
- 本航程的九项成就从当前存档计算。换档后进度随航程改变。Steam 账号永久解锁状态需在实际客户端核对。

## 生产与对照

每次黎明记录粮、木、药、铜的库存。低于 9、5、5、4 时分别累计缺货港日和连续天数。下次生产前仍然短缺的品类中，连续天数最长者优先。只有当另一品类库存高于 24、15、14、12 中对应阈值且有村民产出，才能从中转出 1 单位产能。每港每日上限一次。恢复后连续天数清零，原有仓储上限、航路和结算规则继续生效。议会商会页显示晨间价差、调产次数和连续天数。

使用 `sixty_days`，三张地图各运行 60 天，每张共 300 港日。对照为 d19212a 的经济规则。表中为改动前后数据。

| 种子 | 木材缺货港日 | 铜矿缺货港日 | 商会交付 | 调产次数 |
|---|---|---|---|---|
| 741 | 18 → 18 | 18 → 18 | 261 → 261 | 20 |
| 19 | 33 → 22 | 14 → 16 | 251 → 251 | 21 |
| 49283 | 39 → 33 | 41 → 32 | 250 → 250 | 35 |
| 合计 | 90 → 73 | 73 → 66 | 762 → 762 | 76 |

粮、药在这组对照中均为零缺货。19 号地图铜矿多缺两天，需继续观察木材优先调产对其他品类的影响。合计缺货减少 24 个港日，不足以证明所有难度长期平衡。

独立的 `generations_and_campaigns` 测试使用 741 号种子、战术 1、首场可调停的战争和每 30 天重载。第 180 天在世 82 人，累计出生 24 人、离世 84 人，主线商队完成 641 次交付，五岛首领分别击败 5、5、5、4、4 次。商会交付和主线商队是两套统计。完整剧情实测还包含玩家选项和自动决议，应单独分析。

## DeepSeek Flash

默认离线。启用 OpenRouter 后，三位主角轮流请求，仍使用 `deepseek/deepseek-v4-flash`，每人间隔至少 300 秒。模型会看到角色性格、愿望、最近经历、上次决策结果、港口库存、缺货和可协作岛民编号。请勿在角色文本中填写隐私或密钥。

1. 首段使用原有性格、目标、岛号验证。兼容旧版三字段响应。失效回复计费但不改变计划。
2. 可选第二段在首段抵达后检查安全、是否有口粮或药草、当地是否缺货或有病患。超过 360 步、意愿或剧情版本变化、受伤、疲劳、风暴、航路受阻等会取消。下达仍受本地行动规则约束。监控中「已下达」表示交给行动系统，抵达另计。
3. 每次请求最多给一位编号 4 至 12 的旅人建议目的岛。协作仅影响下一次择路，180 步失效。远征队员、状态不足和封锁岛有额外检查。协作计数代表接收建议，岛民保留本地判断。第二段和协作建议不会随存档重放。
4. 「游玩监控与 API」显示第二段、取消和协作计数。原有次数限制和 0.05 美元预算保护继续生效。供应商账单以实际返回为准。手工执行 `python -B tests/deep_live.py --paid` 需要进程变量 OPENROUTER_API_KEY，只运行一次请求，使用临时世界。不要将真实凭据写入命令、文档或代码。此测试不属于默认测试集。
5. 本轮实测一次，输入 702、输出 43 token，回报 0.00005516 美元，耗时 1594 毫秒，采纳首段、暂存第二段、接收协作各一次。随后断开并退出。实际调用未等到第二段执行，抵达、超时、伤病、断开和非法岛号由离线测试验证。

## Steam 接入和打包

本轮没有分配应用和 Depot 编号。独立包不带平台 DLL 和项目编号，不依赖 Steam 登录。桌面端只有在构建配置与 Steam 启动环境的 App ID 相同、初始化成功且有使用权时，才进入账号目录。初始化失败会使用独立档，指南会显示「本地存档」。切换账号前退出游戏。

- 启动项为 Soulwild.exe。独立档位于 `%LOCALAPPDATA%\Soulwild\saves`。Steam 模式根据账号数字 ID 隔离。游戏不会把独立档自动复制进账号档。
- 参考 [Steam Cloud 配置](https://partner.steamgames.com/doc/features/cloud)，在 Steamworks 中设置 Windows Auto-Cloud，Root 选 WinAppDataLocal，子目录为 `Soulwild/steam/{Steam3AccountID}/saves`，分别匹配 world.json、world.slot1.json、world.slot2.json、world.slot3.json，不递归。不要使用通配符上传日志、试验统计、备份、临时文件或浏览器数据。review.json 是人工核对清单。
- 参考 [Steam 用户统计与成就](https://partner.steamgames.com/doc/api/ISteamUserStats)，在后台配置下表 API 名、显示文案和图标并发布配置。启动器在主线程处理回调，读取当前用户统计，每三秒只拉取本地成就 ID，去重后批量提交。失败或超时保留待提交项。退出后未确认的解锁需要重新进入相应存档。
- 参考 [SteamPipe 构建说明](https://partner.steamgames.com/doc/sdk/uploading)，脚本仅生成预览 VDF，Preview 为 1。没有 App ID 时只生成 .vdf.in 模板。有编号后以 `--app` 和 `--depot` 同时传入，另指定新 `--tag`。不要提交平台运行库、构建目录、登录凭据或 steam_appid.txt。平台发行前需核对运行库许可和合作伙伴权限。

| API 名 | 解锁条件 |
|---|---|
| FIRST_CHOICE | 完成一次剧情选择 |
| LANDFALL | 达成航行结局 |
| TWELVE | 三名主角和九名岛民旅人到齐 |
| NEW_LIFE | 有新生儿 |
| TRADE_WINDS | 商会交付 100 单 |
| FIVE_TOWNS | 五港成为城镇 |
| DELVER | 攻克一处遗迹 |
| FIVE_CROWNS | 每岛至少击败一次首领 |
| LONG_TIDE | 自治历史达到 180 天 |

成就中英文名称和解锁说明位于 `desktop/achievements/catalog.csv`，同目录含 18 张 64 × 64 原创图标。文件名对应 API 名，灰阶版带 `_locked` 后缀。目录中的 catalog.png 为对照图。这个表用于人工录入与核验，后台操作可查阅 [Steamworks 成就说明](https://partner.steamgames.com/doc/features/achievements)。

### Windows 本地复现

在项目根使用 PowerShell。依赖 Rust、.NET 8 SDK、Python 和 Node.js。当前打包脚本按本机 .NET 8.0.21 的许可文件布局收集声明。变更运行时后同步核对第三方文件清单。

```powershell
$env:RUSTFLAGS="--remap-path-prefix=$((Get-Location).Path)=game --remap-path-prefix=$HOME=user -C strip=symbols"
$env:RUST_MIN_STACK="33554432"
$env:TOKIO_WORKER_THREADS="1"
cargo build --release --locked -j 1
cargo test --release --locked -j 1 -- --test-threads=1
dotnet restore desktop/Soulwild.csproj --locked-mode --disable-parallel
dotnet publish desktop/Soulwild.csproj -c Release --no-restore -m:1 -p:UseSharedCompilation=false -p:IncludeSourceRevisionInInformationalVersion=false -o target/steam-win
python -B desktop/steam_package.py --tag local
python -B tests/steam_live.py dist/Soulwild-0.11.0-local.zip
```

地图和界面可使用单独的测试依赖。在 target/shore-art 下安装 @napi-rs/canvas，执行 `node desktop/award_art.cjs` 可在 target/award-art 重新生成图标。执行 `python -B tests/society_live.py` 验证存档迁移、60 天模拟和双语议会。执行 `npm install --prefix target/guide-browser --ignore-scripts playwright-core@1.66.1` 后可通过 `python -B tests/guide_live.py` 用本机 Edge 检查中文 1280 × 780 和英文 960 × 640 下的 G 键、成就布局和要事跳转。各测试依次运行，使用临时存档。

同名产物不会覆盖。检查独立 ZIP 校验值、启动器离线队列、两个模拟账号存取、重启、非法账号路径和预览配置。Steam 客户端成就、断网恢复、两台机器同步和冲突、真实 Depot 安装及更新仍需在获得编号后联调。当前包用于内部试玩，尚未提交商店审核。
