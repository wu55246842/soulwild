const pref = (key, def) => {
  try {
    return localStorage.getItem("sw." + key) ?? def;
  } catch {
    return def;
  }
};
function keep(key, val) {
  try {
    localStorage.setItem("sw." + key, val);
  } catch {}
}
let en = pref("lang", "zh") === "en",
  reduced = pref("motion", "on") === "off";
const L = (zh, english) => (en ? english : zh);
const glossary = {
  "开始短休，暂缓日常行程":"Taking a break before resuming the route",
  "短休结束，继续原行程":"Rest complete. Returning to the route",
  "压力过高，暂缓狩猎，先回村休整":"Too tense to hunt. Resting at a village first",
  "压力过高，暂缓探险，先回村休整":"Too tense to explore. Resting at a village first",
  传送密信: "Carrying sealed mail",
  密信转投: "Redirecting sealed mail",
  等待岸边信号: "Waiting for the shore signal",
  密信准时送达: "Letter delivered on time",
  密信错过潮窗: "Letter arrived after the tide",
  个人心愿: "Personal quest",
  随身装备: "Gear",
  支援港口: "Port relief",
  "监控日志写入失败，已暂停请求": "Activity log unavailable. Requests paused.",
  "监控存档失败，已暂停请求":
    "Monitoring checkpoint unavailable. Requests paused.",
  返回的决策无效: "Invalid decision",
  岛号无效: "Invalid island",
  网络错误或超时: "Network error or timeout",
  响应格式错误: "Invalid response format",
  "先完成当前行程，再前往": "Finish this journey first, then visit ",
  "航程计划 · 优先前往": "Sailing priority · ",
  休整: "Rest",
  前往险区: "Entering danger",
  携带救援物资: "Bringing rescue supplies",
  村民接应: "Village rescue",
  结伴撤离: "Escorting a traveler",
  "救援完成，已还人情": "Rescue complete, favor repaid",
  救援完成: "Rescue complete",
  发出求援信号: "Sent a distress signal",
  "已会合，等待救护决定": "Reunited, awaiting treatment",
  留院休养: "In recovery",
  诊所用药一株: "Clinic used one herb",
  留村休养: "Resting at the village",
  实地调查: "Field survey",
  调查完成: "Survey complete",
  及时抵达: "In time",
  错过潮窗: "Missed tide",
  等待现场决定: "Awaiting your decision",
  "捕到 3 条鱼，获得": "Caught 3 fish, earned",
  "货物未售出，等待港口补款":
    "Unsold cargo retained. Waiting for market funds.",
  撤回苇风镇疗伤: "Retreating to Reedwind",
  护送物资: "Carrying supplies",
  交付物资: "Delivered supplies",
  "资源尚未恢复，去村庄整备": "Resources depleted. Regroup in town.",
  灵野: "Soulwild",
  风栖群岛: "Windrest Isles",
  暂停: "Pause",
  新世界: "New sandbox",
  保存退出: "Save & exit",
  "◎ 跟随": "◎ Follow",
  旅人设定: "Traveler settings",
  旅人: "Travelers",
  "修改 Soul 与提示词": "Edit soul & wish",
  旅途手记: "Field notes",
  取消: "Cancel",
  姓名: "Name",
  性格与信念: "Character and beliefs",
  "提示词 · 你希望旅人做什么？": "Wish · What should your traveler do?",
  寻宝者: "Seeker",
  灯塔匠: "Builder",
  行商: "Trader",
  守林人: "Ranger",
  保存并重新规划: "Save and replan",
  "游玩监控与 API": "Activity & API",
  游玩监控: "Activity",
  返回: "Back",
  云端决策: "Cloud planning",
  "停用 API": "Disable API",
  "启用付费 API": "Enable paid API",
  或阿里云百炼北京区: "or DashScope Beijing",
  "本次运行最多请求次数（全体合计）": "Total request limit for this session",
  "旅人已安顿，进度已保存": "Travelers settled. Progress saved.",
  "可关闭此页。再次启动 Soulwild 后，刷新页面继续旅程。":
    "Close this page. Restart Soulwild and refresh to resume.",
  本机自动存档: "Autosaved",
  存档失败: "Save failed",
  阵雨: "Rain",
  晴朗: "Clear",
  正在思考: "Thinking",
  本地规划器: "Offline planner",
  规划器: "planner",
  云端: "Cloud",
  本地: "Local",
  前往: "Heading to ",
  航向: "Sailing to ",
  停留整备: "Preparing",
  已探索: "Visited",
  处: "sites",
  航灯: "Beacons",
  村庄获赠: "Herbs given",
  株药草: "herbs",
  体力: "Stamina",
  生命: "HP",
  金币: "Gold",
  木材: "Wood",
  铜矿: "Ore",
  食物: "Food",
  药草: "Herbs",
  遗物: "Relics",
  声望: "Renown",
  狩猎: "Hunt",
  谨慎: "Cautious",
  勇敢: "Brave",
  好奇: "Curious",
  仁慈: "Kind",
  精明: "Shrewd",
  探险: "Explore",
  赚钱: "Trade",
  修灯塔: "Build",
  钓鱼: "Fish",
  采药: "Herbs",
  伐木: "Logging",
  采矿: "Mining",
  助人: "Aid",
  采果: "Forage",
  遗迹: "Ruins",
  回村: "Village",
  捕鱼: "Fishing",
  修灯: "Beacon",
  苇风镇: "Reedwind",
  松针湾: "Pine Bay",
  云岬港: "Cloud Cape",
  橡木集: "Oakmarket",
  琥珀村: "Amber",
  归帆灯塔: "Homeward Light",
  雾杉灯塔: "Mistpine Light",
  极光灯塔: "Aurora Light",
  潮歌灯塔: "Tidesong Light",
  晨星灯塔: "Morningstar Light",
  石钟遗迹: "Stone Bell",
  失落花园: "Lost Garden",
  风蚀神殿: "Wind Temple",
  白骨拱门: "Bone Arch",
  琉璃祭坛: "Glass Altar",
  浆果丛: "Berries",
  杉林: "Firs",
  铜矿脉: "Copper",
  荒原狼: "Wolves",
  浅滩鱼群: "Shoal",
  月光草: "Moonwort",
  已点亮: "Lit",
  "需要 2 木材和 1 铜矿": "Needs 2 wood, 1 ore",
  恢复中: "Recovering",
  履行旧日邀约: "Returning to help a former neighbor",
  推进个人生计: "Working toward a personal goal",
  观察四周: "Surveying",
  重新规划: "Replanning",
  回村疗伤: "Returning to heal",
  返回村庄补给: "Restocking at a village",
  "补给不足，寻找食物": "Low supplies, seeking food",
  "背包已满，回村交易": "Bag full, returning to trade",
  按约返港交货: "Returning to the chosen port",
  带着物资返回村庄: "Bringing supplies home",
  修灯塔需要两份木材: "Need two wood for the beacon",
  采集灯芯需要的铜矿: "Mining copper for the wick",
  "材料齐了，去修复灯塔": "Supplies ready, repairing the beacon",
  领取猎狼赏金: "Taking a wolf bounty",
  在岸边捕鱼换钱: "Fishing from shore for gold",
  采药供应村庄: "Gathering herbs for villagers",
  铜矿在集市上很值钱: "Copper sells well",
  采集木材换钱: "Cutting timber for gold",
  捕鱼换钱: "Fishing for gold",
  为村民送药: "Delivering medicine",
  回访缺药村庄: "Returning with herbs for the village",
  按同伴药讯送药: "Bringing herbs on a companion’s tip",
  寻找村民需要的药草: "Finding herbs for the clinic",
  追踪荒原狼: "Tracking wolves",
  去浅滩垂钓: "Fishing the shallows",
  收集月光草: "Gathering moonwort",
  储备木材: "Stockpiling wood",
  寻找铜矿脉: "Prospecting",
  采集浆果: "Picking berries",
  把遗物带回村庄: "Bringing relics home",
  探查古代遗迹: "Exploring ruins",
  "等待新的机会，先去捕鱼": "Fishing until a job opens",
  回村等待新的机会: "Waiting in town",
  "收到了新的心愿，重新规划旅程。": "New wish received. Replanning.",
  "这里已被其他旅人采过，换个地方。": "Already harvested. Moving on.",
  "采到 4 份浆果": "Collected 4 berries",
  "采到 2 份浆果": "Collected 2 berries",
  "采到 3 份浆果": "Collected 3 berries",
  "采到 6 份浆果": "Collected 6 berries",
  "捕到 2 条鱼，获得": "Caught 2 fish, earned",
  "捕到 4 条鱼，获得": "Caught 4 fish, earned",
  "采到 1 株月光草": "Picked 1 moonwort",
  "采到 3 株月光草": "Picked 3 moonwort",
  "秋果丰收，采果换钱": "Selling berries from the autumn harvest",
  "冬季鱼少，改采铜矿": "Mining ore while winter fish are scarce",
  "夏季鱼群靠岸，捕鱼换钱": "Fishing the summer shoals for gold",
  "捕到 3 条鱼，获得 2 金": "Caught 3 fish and earned 2 gold",
  "收获 2 份木材": "Gained 2 wood",
  "采到 2 株月光草": "Picked 2 moonwort",
  "开采了 2 份铜矿": "Mined 2 ore",
  "赶走荒原狼，赏金": "Drove off wolves, bounty",
  "发现一件遗物，擦伤 -8": "Recovered a relic, −8 HP",
  "发现一件遗物，生命": "Recovered a relic, HP",
  "探灯寻宝 +6 金": "Lamp bonus +6 gold",
  材料不足: "Missing supplies",
  "吃掉一份干粮，体力 +52": "Ate a ration, +52 stamina",
  "就地扎营休息，恢复体力": "Camped to recover stamina",
  返回苇风镇装货: "Loading at Reedwind",
  护送药箱: "Delivering medicine",
  运送灯芯: "Carrying the wick",
  药箱送抵诊所: "Medicine delivered",
  灯芯送抵归帆灯塔: "Wick delivered",
  入袋: "Earned",
  实存: "Net to traveler",
  公仓实存: "Net to shared stock",
  港务: "Harbor services",
  入公账: "Shared",
  金: "gold",
  赠药: "Donated",
  株: "herbs",
  点亮第: "Lit beacon",
  盏航灯: "",
  "住宿休整，交易": "Rested and traded",
  新的打算: "New plan",
  优先: "Priority ",
  一带: " area",
  "API 未启用": "API off",
  预算已用尽: "Budget exhausted",
  次数已用尽: "Request cap reached",
  云端暂停: "API paused",
  云端已启用: "API enabled",
  本次观察: "Session",
  重启或新世界后重新统计: "resets on restart or world change",
  次互动: "actions",
  最近选岛: "Latest island",
  计划: "plans",
  顺延: "deferred",
  到达: "arrivals",
  检查路线: "Check route",
  距上次互动: "Last action",
  最长间隔: "Longest gap",
  步: "steps",
  百炼: "DashScope",
  "次　有效": "calls · valid",
  失败: "failed",
  输入: "input",
  输出: "output",
  已回报: "Reported",
  次费用未知: "unpriced",
  约: "est.",
  最近响应: "Latency",
  有: "has",
  次用量未知: "unknown usage",
  "请检查密钥、额度或网络": "Check key, balance and network",
  "请检查密钥格式。": "Check key format.",
  "启用失败，请检查密钥格式和次数上限。":
    "Connection failed. Check key format and cap.",
  "连接中断，请检查本地游戏服务": "Disconnected. Check the local game service.",
  "存档失败，游戏仍在运行": "Save failed. The game is still running.",
  "存档写入失败，请重试": "Save failed. Please retry.",
  "操作失败，请检查连接和输入内容":
    "Action rejected. Refresh and check the current requirements.",
  "保存世界，停止所有旅人和后续模型请求？":
    "Save the world and stop all travelers and future requests?",
  "保留三名旅人设定，重新生成群岛？现有进度将被覆盖。":
    "Rebuild the sandbox with these travelers? Current sandbox progress will be replaced.",
};
const terms = new RegExp(
  Object.keys(glossary)
    .sort((a, b) => b.length - a.length)
    .map((k) => k.replaceAll("+", "\\+").replaceAll("?", "\\?"))
    .join("|"),
  "g",
);
function tr(t) {
  if (!en || typeof t !== "string") return t;
  if (t.includes("可探索遗迹、赚钱"))
    return "Try explore, trade, build, hunt, fish, herb, wood, mine, help or berry. Try “help Pine Bay then explore the Lost Garden”. Goals switch every three actions. Cloud planning sends the character and recent activity to your provider.";
  if (t.includes("使用 DeepSeek V4 Flash"))
    return "OpenRouter keys use DeepSeek V4 Flash. Other keys use Qwen Flash. Cloud requests include the traveler's soul, wish, recent notes and status. OpenRouter also receives island conditions, memories and cooperation clues. About one call per traveler every five minutes. Editing can trigger an earlier call. Pause stops new requests. Close the game or disable API to stop requests.";
  if (t.includes("密钥不写入存档"))
    return "Keys stay out of saves. OpenRouter pauses on unknown cost or when reported fees plus a $0.002 reserve exceed $0.05. Normal restarts reset counters. DashScope prices are estimates. Restart to switch provider. Offline play continues after the cap.";
  return t.replace(terms, (k) => glossary[k]).replaceAll("，", ", ");
}
function localize() {
  if (!en || !document.createTreeWalker) return;
  const walker = document.createTreeWalker(document.body, 4);
  let n;
  while ((n = walker.nextNode())) {
    if (
      !/[\u4e00-\u9fff]/.test(n.nodeValue) ||
      n.parentElement.closest(
        "script,style,textarea,#profile,#party,#journal,#dock,#mission",
      )
    )
      continue;
    const t = tr(n.nodeValue);
    if (t !== n.nodeValue) n.nodeValue = t;
  }
}
if (en && document.documentElement) {
  document.documentElement.lang = "en";
  document.title = "Soulwild · Windrest Isles";
  $("apiKey").placeholder = "For this session only";
  $("mini").title = "Jump to location";
}
$("lang").textContent = L("EN", "中文");
$("lang").onclick = () => {
  keep("lang", en ? "zh" : "en");
  location.reload();
};
