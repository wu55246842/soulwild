# 11　接口、数据与存档

## 格式 10 的调查与拓印

Begin 的 survey_priority 可选。完整旅程的新界面传 1。未指定则保留旧选择。SurveyPolicy 携带 instance、generation、id、revision、priority 和 lamps。调查方针 0、1、2 依次为性格、准时、取证。Scout 可显式选 lamp，用当前策略修订号和世界世代约束操作。departure 中 tick 与 expected 均为绝对步，saved 是预计节约步数。它与 HTTP 回执的存盘标志 saved 含义不同。

RestorePrint 在抵达后、报告前生效。instance、generation、id 与拓印自身的 revision 均需匹配。op 为 0、1、2 时 cell 取按行编号的格子，从零开始，分别为擦除、涂黑、排除。op 为 3、4、5 时 cell 固定为 0，分别为清空、提示、核对。每次成功写入增加修订号。核对正确时与奖励同时保存。恢复时以服务端记录为准。见[第 29 章](29-surveys.md)。

## 0.8.3 请求变更

存档格式仍为 9。PreviewWish 和 Edit 需要 index、persona、generation、revision。generation 取当前世界的值，revision 取当前旅人的修订号。旧请求、执行专属任务的旅人和无效人格会被拒绝。PreviewWish 只在副本上计算，返回 mind、stages、blocked、first、reason、tick 和 departure。Edit 与 Ban 先落盘再更新内存。提交方必须检查 saved，失败保留输入，切换世界后需重新打开设置。

E07 等待决定时，状态中的每个 options 元素包含 crossing。eta 按药箱、灯芯顺序给出绝对步数，deadline 为风暴步数。winner 的 0 表示药箱，1 表示灯芯。on_time 含截止步当步。yielded 表示新产生让船人情。enabled 独立判断能否执行，预演不可直接提交为结算结果。

## 格式 9 的增量

Mandate 携带 instance、version、revision 和 value。version 对应私信册当前版本，revision 对应独立的 mandate_revision，value 是授权开关。每次变更授权增加修订号，重开后重放最早的授权请求也会失败。收回授权不会撤销已签委托、正在运输的货物或回礼。旧档升级时修订号从零开始。未引入私信册的旧旅程不开放该指令。

## 格式 8 的增量

完整旅程在 Begin 增加可选布尔量 delegate_letters，默认关闭。仅在自动决策也开启时，旅人才可能代签、动用公账雇人、延期和派遣。短旅程和升级前的存档保留原规则。新一季仅保留授权偏好，清空签约和回礼记录。

GET /state 返回 voyage.pledges、threads、advice 和 offers。私信索引为 0–5，advice 依次用 0、1、2 表示亲送、雇人、等待。threads 给出收件人、目的港、开信及回访事件、回礼事件、费用、状态和是否志愿帮忙。通过 Letter 选 0 或 1，通过 Notify 携带 instance、id、version 延期一次。version 为整册版本，变动后须重新读取。Dispatch 和 Recall 沿用订单序号。offers 每港有按旅人排列的 deposit 列表。签约需要先结束同一旅人的同港在途订单。所有期限由引擎按事件结算，客户端不能指定送达时间和奖励。

读取时核对主线历史、收件人、状态转换总数、订单序号、最近 16 笔收据、押金和回礼时间。版本较旧时保留历史语义，避免升级产生新违约。完整流程和测试见[第 26 章](26-pledges.md)。

## 现有本机 HTTP 合约

基础地址为 http://127.0.0.1:4387，测试端口为 4388。Host 必须与实际监听地址和端口匹配。POST 要求 Origin 为同一完整地址，Content-Type 精确为 application/json，请求体必须能确定长度上限且不超过 10,000 字节。不要追加 charset。当前不提供远程身份认证，禁止当作公网服务。

| 方法与路径 | 返回及用途 |
|---|---|
| GET / | 编译时内嵌页面，UTF-8 |
| GET /map | w、h、seed、tiles。按种子缓存，地图数据与当前状态种子需一致 |
| GET /state | tick、speed、agents、sites、storm、seed、saved、thinking、model、generation、cloud、progress、since |
| POST /command | 正常返回 HTTP 200 和 saved 布尔值。参数或来源检查失败为 400，未匹配路由为 404 |

saved 表示最近一次写盘结果。200 且 saved=false 时不要盲目重发 New 等操作，先检查当前世界和存档路径。Quit 仅在保存成功时启动退出。GET 的 model 表示本地模型是否启动，云端状态看 cloud.active、router 和 stats。thinking 是正在推理的旅人索引或 null。

### 当前命令

| action | 必填字段 | 校验和影响 |
|---|---|---|
| Speed | value | 整数 0、1、3、8。0 暂停世界 |
| Edit | index、persona | 从 0 起的有效索引。姓名、Soul、愿望均非空，角色修订递增并重新规划 |
| New | seed | u32。保留三人的设定，替换当前世界，重置观察进度和行动，既有调用计数继续 |
| Connect | key、limit | 密钥 12–512 个可见 ASCII 字节，limit 为 1–3000 且大于已用次数。已有连接或正在推理时拒绝。模型提供商首次请求后锁定 |
| Disconnect | 无 | 清除本次云端密钥，切换规划器，更新代次 |
| Quit | 无 | 保存，停止后续模拟与服务，正常退出时回收本地模型 |

```json
{"action":"Edit","index":1,"persona":{"name":"小满","soul":"仁慈的药师","prompt":"去松针湾采药送给村民"}}
```

现有命令没有通用幂等键。第 07 章的 ResolveEvent 仅为拟议接口。浏览器连接中断后先读取状态，必要时由玩家决定是否重新提交。

## 数据字典

| 实体 | 字段和约束 |
|---|---|
| Game | tick 为 u64，speed 为 u32，map 是完整地形与地点，agents 是旅人数组 |
| Map / Site | seed、tiles、sites。Site.pos 为线性索引，kind 是内部类型，name 是显示名，ready 是可用时刻，level 随类型表示赠药数或点灯次数 |
| Agent | persona、mind、pos、energy、hp、bag、dest、path、reason、log、visited、revision、decisions、next_thought、tired、history |
| Persona / Mind | name、soul、prompt。aim、nature、model 表示当前意图、主性格与模型参与标志 |
| Bag | gold、wood、ore、food、herb、relic、renown、hunts 均为非负 u32 |
| 路线与经历 | dest 是地点索引或 null，path 是倒序格索引，visited 是已访问地点索引，history 最多 90 个位置，log 最多 40 条含 tick、text 的记录 |
| 运行时字段 | priority、queued 跳过序列化。启动时重置 next_thought，模型意图可能被本地推断替换 |
| Cloud | active、router、limit、budget、exhausted、stats。密钥不得出现在响应、存档或日志中 |
| Progress | actions、last、max_gap、kinds、model_plans、chosen、arrivals、resolved、deferred。计算规则见 [监控](13-observation.md) |

## 文件与恢复

| 文件 | 用途和限制 |
|---|---|
| saves/world.json | 当前正式世界，明文含玩家设定。新世界会覆盖它 |
| saves/check.json | 测试世界，独立文件。重复启动会沿用之前的测试进度 |
| saves/world.trial.json | OpenRouter 试跑快照，含 tick、since、stats、progress。没有密钥，也不保存自定义上限 |
| saves/world.metrics.jsonl | 响应时追加的本地指标，每行一条累计快照。测试世界前缀为 check |
| saves/*.tmp | 临时写入，成功后重命名。世界与试跑文件分开写，不能保证两者同步成功 |

原型每 12 步及手动命令、部分模型事件触发保存。启动读档失败会退出，应保留原件并从可用备份恢复。恢复试跑仅核对 tick 与角色数，不能证明两个文件来自同一世界。保存与恢复步骤见 [开发手册](12-development.md)。

## 1.0 存档提案

```json
{
  "schema_version": 1,
  "content_version": "storm-demo-1",
  "save_id": "slot-a",
  "generation": 3,
  "world_seed": 741,
  "tick": 90,
  "event_instances": [
    {"id":"slot-a/season-1/E07","revision":5,"phase":"resolved","receipt_id":"decision-13"}
  ]
}
```

这是封装片段，完整数据还需世界、角色、稳定地点映射、账本、关系、未完成承诺、已应用命令、随机流位置和内容版本。运行凭据、HTTP 客户端、排队的网络任务和未脱敏调试文本不入档。交易与事件结果必须能同时恢复，不能只恢复一半。

迁移流程为识别版本、复制只读原件、逐版本转换、验证、试读、写入新槽、回读对比、更新活动指针。未知更高版本拒绝降级写入。旧站点位置与稳定 ID 的映射需检查唯一性，范围外地块、空人物、重复收据、缺失引用、负库存或不合理长度均应报错。三个独立槽，每槽至少保留两个已验证的历史版本。导入失败不得替换唯一可读副本。

## 信任边界

玩家输入和模型输出只作为数据。界面使用文本节点呈现，禁止执行响应中的代码、命令或 URL。发布构建只允许已批准的服务端点，云端关闭时验证没有模型网络请求。商业客户端不内置开发者密钥。个人密钥仅用于受控开发试跑。错误信息不包含请求头、完整请求体或提供商原始错误正文。发布前核对日志、崩溃包、构建产物、存档导出和提交历史。

