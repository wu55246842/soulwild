// Each row is one authored scene with its own decision labels and immediate consequences.
const stories = [
  [
    "初到苇风镇|桐伯把缆绳往岸上一抛。「码头缺三双手。你们想先吃饭，还是先挣今晚的床钱？」|借四份口粮 · 欠 6 金|帮忙卸货 · 得 5 金，镇民信任 +4",
    "Landfall at Reedwind|Uncle Tong tosses a rope ashore. “I need three pairs of hands. Supper first, or work for your beds?”|Borrow four rations · owe 6 gold|Unload freight · earn 5 gold and 4 trust",
  ],
  [
    "林医师来信|药箱上贴着一张小画，孩子把太阳画成了绿色。林医师问谁能亲手把药送到松针湾。|让药师许下承诺 · 协商时药箱 +3|请领队找帮手 · 增进与药师的信任",
    "A letter from Dr Lin|A child has drawn a green sun on the medicine chest. Dr Lin needs a promise that someone will carry it to Pine Bay.|Promise a personal delivery · medicine bid +3|Ask the guide to find help · build trust",
  ],
  [
    "船坞的旧船|阿汐从废船里舀出最后一桶水。木头只够修一处。备用渔船能在风暴里多跑一趟。|补船板 · 60 步后可用一次|建中转仓 · 每天公粮 +2",
    "The old skiff|Axi bails out the last bucket. There is timber for just one project. A spare boat could make one crossing in a storm.|Patch the hull · one use after 60 steps|Build a depot · two daily rations",
  ],
  [
    "石钟响了两次|测绘师澄听见潮水撞响钟腹。低潮只剩几分钟，交货的渡船也快开了。|拓印海图 · 潮汐线索 +1|赶回交货 · 得 6 金，码头信任 +8",
    "Two bells|Cheng hears water strike the hollow bell. Low tide lasts minutes. The freight ferry is about to leave.|Copy the chart · one tide clue|Catch the ferry · 6 gold and 8 trust",
  ],
  [
    "狼群逼近林场|护林人发现一串小脚印。狼群在寻找幼崽，沿途放粮能把它们引离木棚。|沿途放粮 · 留出安全山道|雇护卫 · 记账 5 金",
    "Pawprints by the mill|The ranger spots a cub’s tracks. Its pack is searching near the sheds. A trail of food might draw them away.|Lay a food trail · safe woodland pass|Call the watch · owe 5 gold",
  ],
  [
    "码头配给|桐伯摆出账本。灯塔缺铜，医师在等药。两位旅人将在苇风镇集合，风暴前只剩一艘快船。|还清账目 · 信任 +8|担保借铜 · 得 2 铜，欠 6 金，航灯竞价 +3",
    "The dock ledger|Tong opens his ledger. The beacon needs copper. The doctor needs herbs. Both couriers will meet at Reedwind for one fast boat.|Clear the ledger · trust +8|Guarantee copper · gain 2 ore, owe 6 gold, beacon bid +3",
  ],
  [
    "风暴前的最后一艘船|「药迟了，病人得等一夜。灯迟了，商船得绕过整片礁石。」风暴在第 90 步抵达。快船需 40 步，慢船需 115 步，修好的渔船需 65 步。|药箱先行 · 商队将绕航|灯芯先行 · 诊所将排队|让旅人协商 · 比较承诺与人情|双船分运 · 用尽备用船耐久",
    "The last boat before the storm|“If the medicine is late, patients wait all night. If the wick is late, ships must circle the reef.” The storm hits at step 90. Fast boat 40, slow boat 115, repaired skiff 65.|Medicine first · convoy detours|Beacon first · patients must wait|Let them negotiate · promises and favors|Send both · consume the spare skiff",
  ],
  [
    "风眼来信|漂瓶里夹着半张船员名单。避难所的门也被吹掉了。今晚只能派出一支队伍。|搜寻失散船员 · 橡木集信任 +6|留守避难所 · 苇风镇开设诊所",
    "A bottle in the eye|Half a crew manifest washes up. The shelter has lost its door. Only one team can leave tonight.|Search for sailors · Oakmarket trust +6|Staff the shelter · open Reedwind clinic",
  ],
  [
    "商队到港|桐伯指着码头的货单。「你们要先拿材料，还是留在这儿接下一班船？」|领取木材 4 和铜 2 · 延误则赊 8 金|接驳商船 · 恢复航线，领运费",
    "Convoy at the pier|Tong taps the bill of lading. “Take the supplies now or stay and guide the next ship?”|Take 4 wood and 2 ore · owe 8 if delayed|Guide ships · restore route and collect freight",
  ],
  [
    "诊所排队|林医师给你看那张绿色太阳。画画的孩子已经能下床了，明天谁来替她换药？|培训护理员 · 清空队列，诊所常开|扩大药圃 · 每日收药",
    "The waiting room|Dr Lin shows you the green sun. The child can walk again. Who will change her dressing tomorrow?|Train nurses · clear queue, open clinic|Expand herb beds · harvest daily",
  ],
  [
    "破损的甲板|阿汐递来一块浮木。修好的甲板能多载一队人，拆下的船板可以垫起粮仓。|重建小船 · 恢复船位|拆船补仓 · 木材 +4",
    "A broken deck|Axi hands you a plank. A repaired deck can carry one more crew. Salvage would keep the grain dry.|Rebuild · restore a boat|Salvage · depot and 4 wood",
  ],
  [
    "归还的人情|码头边的两人都记得那个风雨夜。今天有人捎来一份护送差事。|一起护送 · 有人情则还清并获铜 2|另签商单 · 得 8 金，双方信任 -2",
    "A favor returned|The couriers remember that night. A new escort contract has reached the pier.|Escort together · settle a favor for 2 ore if owed|Take separate work · 8 gold, mutual trust −2",
  ],
  [
    "山道足迹|伐木队停在山口。护林人摊开一张图，红色的圈标着幼狼过冬的洞穴。|护送伐木队 · 采木 5 至 8|保留栖息地 · 安全山道，信任 +8",
    "A den on the pass|Loggers wait at the pass. The ranger has circled the den where the cubs spend winter.|Escort the loggers · gain 5–8 wood|Protect the den · safe passage and 8 trust",
  ],
  [
    "两张海图|澄把两张海图对着灯重叠。暗礁恰好落在一条繁忙的航路上。|公布暗礁 · 线索 +2，琥珀村信任 +8|亲自探测 · 线索 +1，探灯 +2",
    "Two charts|Cheng holds two charts to the light. A reef lies in the middle of a busy shipping lane.|Publish the reef · 2 clues and 8 trust|Survey alone · 1 clue and 2 lamp uses",
  ],
  [
    "矿井封锁|矿道里只剩积水反射的灯光。桐伯愿意赎出一批铜，条件是先结清账目。|清账换铜 · 铜 +6，矿港信任 +8|回收废件 · 铜 +3，护甲磨损一次",
    "The flooded mine|Lamplight dances on the floodwater. Tong can release a shipment if you settle your debts.|Clear debts · 6 ore and 8 trust|Salvage scrap · 3 ore, lose one armor use",
  ],
  [
    "失散者名单|名单背面写着一句话。「如果回不了家，就把看星星的办法教给下一个人。」|安排返乡 · 家属互助|开设航海课 · 获得导师",
    "Names on the manifest|On the back someone wrote, “If I can’t go home, teach the next sailor to read the stars.”|Arrange passage home · family aid|Start navigation classes · recruit a mentor",
  ],
  [
    "林场最后一夜|狼首领在木墙外绕行。护林人听见远处有小狼应声。留出一条路，或守住这道门。|引离狼群 · 禁猎可用，获得援助|守住大门 · 收 18 金，领队可能受伤",
    "The last night at the mill|The pack leader circles the palisade. A cub answers from the ridge. Leave an escape path or stand your ground.|Lead the pack away · peaceful, gain aid|Hold the gate · 18 gold, guide risks injury",
  ],
  [
    "五岛联修|阿汐把锤子留在长桌中央。岛民投票平分，最后一票归你。|扩建船坞 · 增加救援船|修五座航灯 · 恢复全部航线",
    "Five islands, one workshop|Axi lays a hammer on the table. The island vote is split. Yours will decide the work.|Extend the dock · rescue boat|Refit five lights · reopen all lanes",
  ],
  [
    "诊所的名单|林医师的排班表挤满了名字，背面还有一份重伤者名单。|轮班巡诊 · 五岛信任 +5|集中救治 · 最长队列清零，药 +2",
    "The triage list|Dr Lin’s rota is full. On the other side of the page is a list of critical patients.|Rotate healers · all ports gain 5 trust|Focus on urgent care · clear longest queue, 2 herbs",
  ],
  [
    "祭坛潮位|澄在祭坛刻下第三条水线。守卫的脚步和退潮之间只有片刻空隙。|复测水位 · 线索 +2|出售现有航图 · 每条线索换 4 金",
    "The tide marks|Cheng cuts a third mark into the altar. There is a narrow gap between the guardian’s steps and the ebb.|Measure again · 2 clues|License charts · 4 gold per clue",
  ],
  [
    "岛民议会|桐伯读完最后一笔旧账。邻岛愿意共担救援，也有人主张把钱都投进远洋船队。|清账签订互助条约 · 开放盟约港方向|争取船队 · 船位 +1，金币 +12",
    "The island council|Tong reads the last entry. Neighbors offer mutual aid. Others want a fleet that can cross the open ocean.|Settle debts and sign the pact · enable Haven|Fund the fleet · 1 boat and 12 gold",
  ],
  [
    "师徒出发|一枚旧罗盘和一本笔记放在桌上。下一代会从谁的故事开始？|传给领队 · 导师可加速学习|交给工匠 · 留下一条救援索",
    "Master and pupil|An old compass and a notebook lie side by side. Whose story will the next generation follow?|Teach the guide · mentor boosts learning|Entrust the builder · a rescue rope",
  ],
  [
    "潮汐守卫|石像抬起手臂，海水从闸缝喷涌。三条线索或已扩建的船坞可以掩护工匠。|护送关闸 · 保住遗迹，准备不足将欠 5 金|拆闸救人 · 得木 3，东南航线关闭",
    "The tide guardian|The statue raises an arm. Water jets through the gate. Three clues or an expanded dock can cover your engineers.|Seal the gate · preserve ruins, owe 5 if unprepared|Break the gate · rescue crew, 3 wood, lose southeast lane",
  ],
  [
    "灯火清点|孩子又画了一轮太阳。这次，五座岛屿各有一道光。合上航海日志前，请写下留给下一季的事物。|守灯人 · 三条安全航线和一座诊所|盟约港 · 条约和三处跨岛援助|再出发 · 带着一段回忆继续",
    "Counting the lights|The child draws another sun. This time one ray reaches each island. What will you leave for the next season?|Keepers · three safe routes and one clinic|Haven · pact and aid to three ports|New horizons · take a memory forward",
  ],
];
const chapters = [
  ["雾里的约定", "Promises in the Mist"],
  ["有人记得", "Someone Remembers"],
  ["潮水退去以后", "After the Ebb"],
];
const endings = [
  ["守灯人", "Keepers of the Light"],
  ["盟约港", "Haven of the Pact"],
  ["再出发", "New Horizons"],
];
// Briefing, optional lead, on-site dilemma and the two possible responses.
const fieldStories = [
  [
    "绿太阳的药方|林医师认不出药包上一行褪色的字。请去松针湾核对处方。|找回药圃的种子，公仓药草 +2|诊所只剩两双干净手套。护士问，先把排队的病人看完，还是留下人手配药？|留下值班 · 清空候诊，调查员救援索 +1|帮忙配药 · 公仓药草 +2",
    "A prescription in green|Dr Lin cannot read a faded label. Check the prescription at Pine Bay.|Recover seeds for 2 extra herbs|There are two clean pairs of gloves left. Clear the waiting room or help prepare tomorrow’s medicine?|Take a shift · clear the queue and earn a rescue rope|Mix medicine · store 2 herbs",
  ],
  [
    "两盏灯的暗号|归帆灯塔闪出三长一短。守塔人想知道对岸是否也看见了。|找回坏灯芯，铜 +1|搁浅的木筏上刻着一串方位。留下它作浮标，还是拖回船坞？|锚定木筏 · 线索 +1，调查员探灯 +1|拆筏修船 · 公仓木材 +3",
    "Three long, one short|The keeper at Homeward Light needs a witness to an unusual flash pattern.|Recover the old wick for 1 ore|A stranded raft bears a line of bearings. Keep it as a marker or tow it to the wharf?|Anchor the raft · 1 clue and a lamp charge|Salvage the raft · store 3 timber",
  ],
  [
    "生锈的货印|云岬港从海底捞起一批铜锭。两家船行都认领了它们。|调出旧底单，额外减债最多 4 金|桐伯认出了货印。他愿意用这批货抵债，矿工却急需加固井口。|交给桐伯 · 减债最多 6 金|留给矿工 · 公仓铜 +2，恢复矿港航线",
    "The rusted seal|Two shippers claim a load of copper recovered at Cloud Cape.|Find the original bill to cancel up to 4 more debt|Tong recognizes the seal. He offers credit, but the miners need to shore up the pit.|Settle with Tong · cancel up to 6 debt|Supply the mine · store 2 ore and reopen the lane",
  ],
  [
    "幼狼的脚印|拱门附近出现了新脚印。护林人需要有人标记幼狼的去向。|借到攀岩绳，领队救援索 +1|旧围栏把狼窝和水源隔开了。加固营地，还是拆开围栏让它们过河？|加固营地 · 领队护甲 +2，口粮 +2|开放渡口 · 山道安全，橡木集信任 +7",
    "The cub’s tracks|Fresh tracks circle the arch. Trace them for the ranger.|Borrow a climbing rope for the guide|An old fence cuts the den off from water. Fortify camp or open a way to the river?|Fortify · 2 guide armor charges and 2 food|Open a ford · safe pass, Oakmarket trust +7",
  ],
  [
    "雾中担架|雾杉灯塔的信号断了。塔顶的急救队一直没回港。|校准接力灯，恢复橡木集航线|队员都平安，雾却还没散。把救生艇留下，还是把塔楼改为常驻救护站？|支援船队 · 备用船 +1，护灯人救援索 +1|设救护站 · 松针湾开诊，药圃每日补给",
    "Stretcher in the fog|Mistpine has gone dark. The first responders have yet to return.|Align the relay and reopen the Oakmarket lane|The team is safe, but fog lingers. Leave a lifeboat or turn the tower into an aid post?|Support the fleet · 1 skiff and a rope for the keeper|Open a post · Pine Bay clinic and daily herb harvests",
  ],
  [
    "潮水写的信|祭坛的水线下露出第二座闸门。澄希望再做一次勘查。|带回潮汐记录，线索 +1|闸门的背面刻着古老的避难路线。派人抄下闸门结构，还是马上疏散村民？|记录闸门 · 线索 +2，护灯人护甲 +2|引导疏散 · 琥珀村开诊并清空候诊，获得 6 金",
    "A letter from the tide|A second sluice emerges under the altar. Cheng requests one last survey.|Retrieve the tide log for 1 extra clue|An escape route is etched into the back of the gate. Copy the mechanism or lead the village to safety?|Copy the mechanism · 2 clues, 2 keeper armor charges|Evacuate · open Amber clinic, clear queue and collect 6 gold",
  ],
];
const surveyText = (m) => fieldStories[m.id][+en].split("|");
const surveyName = (m) => "S0" + (m.id + 1) + " · " + surveyText(m)[0];
