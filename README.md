# 灵野 · 风栖群岛

[设计与开发知识库](knowledge_base/README.md) · [离线阅读版](knowledge_base/index.html) · [商业版开发定义和验收条件](knowledge_base/01-commercial.md) · [候选版评审表](knowledge_base/92-review.md) · 当前为内部试玩。

三名旅人在五座岛屿间航行。你可以为他们写下性格和心愿，分配风暴前的最后一艘船，兑现同伴的承诺，决定下一季要留下什么。游戏逻辑、寻路、存档和推理调度使用 Rust，地图使用 Canvas，试玩版提供简体中文和英文。

## Windows x64 桌面试玩

**0.39.0 内部试玩**　完成 E08 后按 G，打开[潮境远征](knowledge_base/94-tidewilds.md)。探索五港、培养领队，在三轮灾害中建立能跨季传承的聚落。[查看登陆画面](knowledge_base/qa/rc390-landing.png)

在完整群岛世界完成 E02 后，按 G 打开[《绿色太阳》](knowledge_base/93-sunletters.md)。读五封来信，让旅人表决，收集三种跨季印记。[检修后传承及冒险队换季问题](knowledge_base/91-crossing-seasons.md)已修复。读取旅程后可查[上次决定与当前要事](knowledge_base/88-recap.md)，支持[全屏与切后台暂停](knowledge_base/87-display.md)。见[十三阶段进展与限制](knowledge_base/54-rc.md)。

本地包 `dist/Soulwild-0.39.0-playtest.zip` 需要 Windows x64 和 WebView2 Runtime。退出旧程序并备份 `%LOCALAPPDATA%\Soulwild\saves`，解压到新目录，运行 Soulwild.exe。按住 Shift 启动可[备份与恢复全部槽位](knowledge_base/84-backups.md)。

进入「群岛生活」后按 G 打开指南，前六幕可体验[第一次带队](knowledge_base/83-mentor.md)，继续[卖货、分账或自定义地图快捷键](knowledge_base/85-controls.md)，第八幕后通过年表[复盘派船](knowledge_base/86-study.md)，在本航程成就中[追踪目标](knowledge_base/76-goals.md)。另可查阅[物品图鉴](knowledge_base/62-catalog.md)和[事件手册](knowledge_base/66-events.md)，按 O 打开[七岛航图](knowledge_base/53-frontier.md)，[回访地标](knowledge_base/67-finds.md)、筹建[常驻商站](knowledge_base/63-outposts.md)并处理[岛上消息](knowledge_base/64-petitions.md)，前往「群岛 → 世界管理」批准扩建和安排[荒野巡护](knowledge_base/72-rangers.md)，暂停后可在「群岛 → 商会与产业」参加终章后的[潮汐船坞](knowledge_base/78-drydock.md)挑战、预订[商船货单](knowledge_base/68-waybills.md)、建设[专职工坊](knowledge_base/55-trades.md)并安装[工坊工具](knowledge_base/65-tools.md)，在「城镇议会」安排[城镇储备](knowledge_base/58-reserves.md)，在「遗迹远征」应对[首领变招](knowledge_base/73-signals.md)，使用[战利品工坊](knowledge_base/57-armory.md)和[远征补给包](knowledge_base/61-satchel.md)，在「家庭与往来」处理[学堂来信](knowledge_base/71-pupils.md)，在「势力外交」处理[双边使团](knowledge_base/70-envoys.md)，在「委托」回复[邻里来问](knowledge_base/69-questions.md)、接单、处理[港口来信](knowledge_base/56-letters.md)并参与[岛民公议](knowledge_base/60-forum.md)，结局后在「群岛 → 世界管理」建设[五港接力](knowledge_base/75-stations.md)设施、处理[旧日邀约](knowledge_base/74-echoes.md)并查看[港口预警](knowledge_base/59-hazards.md)，在「群岛 → 世界管理 → 邻里互助」查看居民选择与送出三天建议。默认离线，无需密钥或 Steam 登录。指南里可挑战 18 张[引航图](knowledge_base/80-pilotage.md)和 9 场[三人救援](knowledge_base/81-lifeboat.md)，支持[写入暂停与重试](knowledge_base/77-save.md)，存档升级到格式 52，回退要用旧程序和升级前的完整存档副本。

**0.12.0 试玩版**　解压本地 Windows x64 试玩包，运行 `Soulwild.exe`，需要 WebView2。进入完整旅程按 **O** 打开[外岛航图](knowledge_base/53-frontier.md)，派船探索霜镜岛、萤沼岛和赤帆岛。升级前请先备份存档。

**0.11.0 试玩版**　进入完整旅程后按 G，在[航行指南](knowledge_base/52-platform.md)中查看当前要事、九项成就、供需对照、AI 监控和 Steam 本地打包步骤。独立版不需要 API 密钥或 Steam 登录。

**源码开发版**　重新构建后运行 `Play.cmd`，在完整旅程的航海日志里打开[群岛新纪元](knowledge_base/51-eras.md)、[群岛自治](knowledge_base/50-society.md)、[村庄](knowledge_base/49-villages.md)、[生计](knowledge_base/48-living.md)或[潮窟与锻坊](knowledge_base/47-caves.md)。旅程存档将升级为格式 52，旧程序无法读取。请使用空槽或在游戏退出后先备份 `%LOCALAPPDATA%\Soulwild\saves`。

**0.10.0-preview.5**　退出游戏并备份 %LOCALAPPDATA%\Soulwild\saves。将本地 dist/Soulwild-0.10.0-preview.5.zip 解压到独立目录，双击 Soulwild.exe，需要 WebView2。旅程存档升级为格式 16，旧程序不能读取。请用空槽开始完整旅程，在集市找到[五港药船](knowledge_base/46-pharmacy.md)。另见[药船对照报告](knowledge_base/qa/pharmacy-0100/ferry.html)与[现场表](knowledge_base/field-0100-5/playtest.html)。

### 历史版本 0.8.9

可直接查看[0.8.9 旅人航迹对照](knowledge_base/routes-089.html)及[现场测试说明](knowledge_base/14-qa.md)。回放由离线引擎实测数据生成。

在本地生成的 dist/Soulwild-0.8.9-preview 文件夹内运行 Soulwild.exe。升级前退出游戏，复制整个 %LOCALAPPDATA%\Soulwild\saves 目录。本版故事存档格式为 15。进入空槽位，选择主动模式的完整旅程。需要 WebView2 运行时，默认离线。桌面包不进源码仓库。详见[港务站、存档升级与试玩核验](knowledge_base/37-services.md)。

旧版 0.8.5 R2 的[目录管理器与存档恢复指南](knowledge_base/31-installation.md)只适用于该旧版本。0.8.6 管理器也不适用于本版。新版请使用独立 ZIP，保留旧程序和升级前的备份。试验版 MSI 已撤除。

## 开发环境与原沙盒

1. 在 Windows 上双击 [Play.cmd](Play.cmd)。默认直接使用 Rust 规划器，启动不依赖本地模型或 API。
2. 打开 [风栖群岛](http://127.0.0.1:4387/)。游戏服务只监听本机，地址请使用 127.0.0.1。
3. 选择旅人，点击「修改 Soul 与提示词」。保存后会清除旧路线，保留所在位置和背包。若世界暂停，点击 1× 继续。
4. 滚轮或加减号缩放，拖动地图或点击小地图跳转。「跟随」回到旅人。虚线指示下一段路线，手记显示最近的互动。
5. 顶栏可以暂停或以 1×、3×、8× 推进。关闭标签页后世界仍在运行，包括已启用的云端请求。使用「保存退出」停止游戏和后续调用。再次双击 Play.cmd 并刷新页面继续。

## 监控和云端 API

在旅人下方点击「游玩监控与 API」，可以对比本次运行中三人的主要活动、互动次数、最长间隔。超过 300 步未互动时会提示检查路线。换世界或重启会重置行为统计。

1. 支持 OpenRouter 的 [DeepSeek V4 Flash](https://openrouter.ai/deepseek/deepseek-v4-flash) 和阿里云百炼北京区的 Qwen Flash。仅在本机游戏密码框中填写对应密钥，确认服务商与次数上限后点击「启用付费 API」。以 sk-or- 开头的密钥发往 OpenRouter，其他支持的密钥发往百炼。变更服务商前先保存退出。密钥不写入存档、监控记录或状态接口。
2. 云端会收到旅人的 Soul、提示词、最近三条手记、生命、物资等。DeepSeek 还会收到各岛距离、赠药量与灯塔和遗迹的恢复时间，并建议下一站。Rust 负责校验、寻路和结算，优先处理明确地名、疗伤、补给和即将完成的交付。监控中的到达数按完成目标互动时距所选村庄不超过 19 格统计，分母为已结算的建议数。到达不等于模型改变了原定路线。
3. 每人约 5 分钟一次，修改设定、重建世界或重新接入会提前请求。倍速不改变周期，暂停阻止新请求。已发出的请求仍可能结算。默认全体共用 90 次请求，失败也计数。换世界或在本次运行重新接入沿用计数。次数用尽后旅人继续自主行动。鉴权失败或连续三次失败会停用云端。点击「停用 API」停止后续调用。
4. OpenRouter 显示 [usage.cost](https://openrouter.ai/docs/guides/guides/usage-accounting) 回报的累计费用。应用内预算为 0.05 美元，下一次请求和每笔未知费用各预留 0.002 美元。此限制只作用于本次游戏试跑，无法限制其他应用或代替服务商的账户限额。百炼按[北京短上下文标价](https://help.aliyun.com/zh/model-studio/model-pricing)估算，每百万输入和输出 tokens 分别为 0.15 元和 1.5 元。
5. 开发时可通过进程环境变量 `OPENROUTER_API_KEY` 和启动参数 `--openrouter` 开启新一轮试跑。密钥不能写进启动参数或源码。附加 `--resume-trial` 可从同一时刻的 `saves/world.trial.json` 恢复本轮统计和预算，世界进度不符时拒绝恢复。默认启动会重新计数。每个云端响应的累计用量与行为摘要保存在 `saves/world.metrics.jsonl`。不要把各行的累计费用相加。

## 试试这些组合

| Soul | 提示词 | 可观察的行为 |
|---|---|---|
| 好奇的航海者 | 去松针湾探索遗迹 | 穿过水道，优先探索失落花园 |
| 仁慈的草药师 | 采药送给村民 | 采集月光草后回村赠药，积累声望 |
| 谨慎的工匠 | 修复归帆灯塔 | 准备两份木材和一份铜矿，再去点灯 |
| 勇敢的猎手 | 努力赚钱 | 追踪荒原狼，受伤后回村休整 |
| 谨慎的渔夫 | 努力赚钱 | 优先捕鱼，把富余食物带回村庄出售 |
| 精明的行商 | 努力赚钱 | 优先采矿，卖出货物时有额外收益 |

也可以写「先狩猎再助人」。每完成三次地点互动切换一段并循环。地点偏好可用苇风镇、松针湾、云岬港、橡木集、琥珀村或地图上标注的灯塔和遗迹名称。资源恢复、途中补给和受伤会影响实际路线。雨天渡海更慢。灯塔点亮后可维持 620 步，之后可再次维护。

## AI 的能力和边界

- 若另行选择本地模型模式，可执行 `target\release\soulwild.exe --local`，使用 Qwen2.5 1.5B Instruct Q4_K_M 在本机 CPU 上推理。每次修改设定后以及每 150 个模拟步重新判断目标与性格。推理期间世界继续运行。
- 支持探险、赚钱、修灯塔、狩猎、钓鱼、采药、伐木、采矿、助人、采果，以及谨慎、勇敢、好奇、仁慈、精明五种性格。明确的目标词、部分否定句和顺序指令由规则校正。Rust 规划器据此选择地点、拆解行动并用 A* 寻路。提示词不能添加游戏中尚未实现的行动，复杂或相互冲突的要求可能被误读。
- 没有模型时，规划器按关键词和世界状态运行。界面显示当前旅人的决策来源。
- 设定和旅程保存在本机明文文件 `saves/world.json`，请勿输入密码。每 12 步自动存档，修改设定、切换速度、退出时也会保存。点击「新世界」会保留旅人设定并覆盖本次世界进度。要备份，请保存退出后复制存档。

## 开发与验证

在项目根目录使用 PowerShell。只有使用本地模型且缺少 runtime 目录时才需要运行 `.\setup-model.ps1` 下载并核对 [Qwen 模型](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF) 和 [llama.cpp Windows CPU 版](https://github.com/ggml-org/llama.cpp/releases/tag/b13368) 的 SHA-256。模型文件约 1.12 GB。

```powershell
cargo build --release --locked
cargo test --locked --release
cargo test --locked --release gameplay_report -- --nocapture
cargo test --locked --release real_model -- --ignored
node tests/ui.cjs
.\target\release\soulwild.exe --test-world
```

real_model 测试需要本地模型。replay_trial 仅适用于开发机上特定的脱机回放快照。Node 测试使用内存中的界面和画布替身，检查绘制调用和操作逻辑。测试世界使用 4388 端口与 `saves/check.json`。修改内嵌界面后须重新编译并重启。Windows 下请在重新编译前先点击「保存退出」。
