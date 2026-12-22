use crate::world::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Persona {
    pub name: String,
    pub soul: String,
    pub prompt: String,
}
impl Persona {
    pub fn valid(&self) -> bool {
        [(&self.name, 12), (&self.soul, 300), (&self.prompt, 300)]
            .iter()
            .all(|(s, n)| !s.trim().is_empty() && s.chars().count() <= *n)
    }
}
pub const AIMS: [&str; 10] = [
    "探险",
    "赚钱",
    "修灯塔",
    "狩猎",
    "钓鱼",
    "采药",
    "伐木",
    "采矿",
    "助人",
    "采果",
];
pub const TRAITS: [&str; 5] = ["谨慎", "勇敢", "好奇", "仁慈", "精明"];
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Mind {
    pub aim: String,
    pub nature: String,
    pub model: bool,
}
impl Mind {
    pub fn allowed_goals(p: &Persona) -> Vec<&'static str> {
        let ban = Self::restrictions(p);
        AIMS.iter()
            .enumerate()
            .filter(|(i, _)| !ban[*i])
            .map(|(_, v)| *v)
            .collect()
    }
    pub(crate) fn stated_aim(&self,p:&Persona,actions:u64)->bool{
        let denied=Self::restrictions(p);
        Self::stage(p,actions,&denied).0.or_else(||Self::instructions(&p.soul).0)
            .is_some_and(|k|!denied[k] && AIMS[k]==self.aim)
    }
    fn instructions(text: &str) -> (Option<usize>, [bool; 10]) {
        let words = [
            "探险|探索|遗迹|旅行|神殿|祭坛|失落花园|白骨拱门|explore",
            "赚钱|挣钱|经商|贸易|金币|发财|致富|trade",
            "灯塔|建造|build",
            "狩猎|打猎|猎狼|杀狼|禁猎|伤害动物|hunt|harm animals",
            "钓|鱼|fish",
            "采药|草药|herb",
            "伐木|砍树|木材|wood|logging",
            "采矿|挖矿|铜矿|mine|mining",
            "助人|救|帮助|送药|送给|帮忙|赠药|help",
            "果|berry|berries",
        ];
        let mut choice = None;
        let mut denied = [false; 10];
        for part in text
            .to_lowercase()
            .replace("改去", "，")
            .replace("改为", "，")
            .replace("然后", "，")
            .split(['，', '。', ',', '!', '！', '、', '；', ';', '\n'])
        {
            let negative = [
                "别",
                "不要",
                "禁止",
                "不再",
                "不钓",
                "不伐木",
                "不采矿",
                "不想",
                "避免",
                "不去",
                "不许",
                "绝不",
                "不打猎",
                "不狩猎",
                "禁猎",
                "不伤害",
                "no hunting",
                "no fishing",
                "no berries",
                "no picking berries",
                "no herbs",
                "no gathering herbs",
                "no logging",
                "no mining",
                "never",
                "don't",
                "avoid",
                "do not",
            ]
            .iter()
            .any(|k| part.contains(k));
            let matches = |i: usize| words[i].split('|').any(|k| part.contains(k));
            if negative {
                for (i, ban) in denied.iter_mut().enumerate() {
                    *ban |= matches(i);
                }
            } else if let Some(i) = [8, 2, 0, 1, 3, 4, 5, 6, 7, 9]
                .into_iter()
                .find(|&i| matches(i))
            {
                choice = Some(i);
            }
        }
        (choice, denied)
    }
    fn restrictions(p: &Persona) -> [bool; 10] {
        let mut denied = Self::instructions(&format!(
            "{}，{}",
            p.soul,
            Self::sequence(p).replace('再', "，")
        ))
        .1;
        denied[2] |= denied[6] || denied[7];
        denied[8] |= denied[5];
        denied
    }
    fn sequence(p: &Persona) -> String {
        p.prompt
            .to_ascii_lowercase()
            .replace("不再", "不要")
            .replace(" then ", "再")
    }
    fn stage(p: &Persona, actions: u64, denied: &[bool; 10]) -> (Option<usize>, String) {
        let normalized = Self::sequence(p);
        let parts: Vec<_> = normalized
            .split('再')
            .filter_map(|part| {
                Self::instructions(part)
                    .0
                    .filter(|&i| !denied[i])
                    .map(|i| (i, part))
            })
            .collect();
        if parts.is_empty() {
            return (None, normalized);
        }
        let (i, part) = parts[actions as usize / 3 % parts.len()];
        (Some(i), part.to_owned())
    }
    pub fn align(&mut self, p: &Persona, actions: u64) {
        let denied = Self::restrictions(p);
        if let (Some(i), _) = Self::stage(p, actions, &denied) {
            self.aim = AIMS[i].into();
        } else if AIMS
            .iter()
            .enumerate()
            .any(|(i, v)| denied[i] && self.aim == *v)
        {
            self.aim = AIMS
                .iter()
                .enumerate()
                .find(|(i, _)| !denied[*i])
                .map_or("休整", |(_, v)| *v)
                .into();
        }
        if let Some(t) = TRAITS.iter().find(|t| p.soul.contains(**t)) {
            self.nature = t.to_string()
        }
    }
    pub fn fallback(p: &Persona) -> Self {
        let pick = |text: &str, words: &[&str]| {
            words
                .iter()
                .position(|s| s.split('|').any(|k| text.to_lowercase().contains(k)))
        };
        let goals = [
            "探险|探索|遗迹|旅行|explore",
            "赚钱|贸易|金币|商人|富|trade",
            "灯塔|建造|build",
            "狩猎|打猎|猎人|hunt",
            "钓|鱼|fish",
            "药|herb",
            "木|wood",
            "矿|mine",
            "助人|救|帮助|help",
            "果|berry",
        ];
        let nature = pick(
            &p.soul,
            &[
                "谨慎|怕|安全|cautious",
                "勇|冒险|brave",
                "好奇|探索|curious",
                "善|仁|温柔|kind",
                "钱|聪明|精明|商|smart",
            ],
        )
        .unwrap_or(2);
        let aim = pick(&p.prompt, &goals)
            .or_else(|| pick(&p.soul, &goals))
            .unwrap_or([4, 3, 0, 8, 1][nature]);
        let mut m = Self {
            aim: AIMS[aim].into(),
            nature: TRAITS[nature].into(),
            model: false,
        };
        m.align(p, 0);
        m
    }
}
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub struct Bag {
    pub gold: u32,
    pub wood: u32,
    pub ore: u32,
    pub food: u32,
    pub herb: u32,
    pub relic: u32,
    pub renown: u32,
    pub hunts: u32,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entry {
    pub tick: u64,
    pub text: String,
}
// A presentation receipt never enters the save, the planner, or a model prompt.
#[derive(Serialize, Clone, Debug)]
pub struct Activity {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<crate::voyage::Settlement>,
    #[serde(skip)]
    pub routed: bool,
    #[serde(skip)]
    pub revision: u64,
    pub tick: u64,
    pub pos: usize,
    pub kind: String,
    pub site: Option<usize>,
    pub change: [i64; 9],
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Agent {
    #[serde(default)]
    pub feelings: crate::feelings::Feelings,
    #[serde(default)]
    pub id: u32,
    pub persona: Persona,
    pub mind: Mind,
    pub pos: usize,
    pub energy: i32,
    pub hp: i32,
    pub bag: Bag,
    pub dest: Option<usize>,
    pub path: Vec<usize>,
    pub reason: String,
    pub log: Vec<Entry>,
    pub visited: Vec<usize>,
    pub revision: u64,
    pub decisions: u64,
    pub next_thought: u64,
    pub tired: u32,
    pub history: Vec<usize>,
    #[serde(skip)]
    pub priority: Option<usize>,
    #[serde(skip)]
    pub queued: Option<usize>,
    #[serde(skip)]
    pub last_action: Option<usize>,
    #[serde(skip)]
    pub activities: std::collections::VecDeque<Activity>,
}
impl Agent {
    fn balances(&self) -> [i64; 9] {
        let b = &self.bag;
        [
            b.gold.into(),
            b.food.into(),
            b.wood.into(),
            b.ore.into(),
            b.herb.into(),
            b.relic.into(),
            b.renown.into(),
            self.hp.into(),
            self.energy.into(),
        ]
    }
    fn record_activity(&mut self, tick: u64, kind: &str, site: Option<usize>, before: [i64; 9]) {
        let after = self.balances();
        self.activities.truncate(4);
        self.activities.push_front(Activity {
            market: None,
            routed: false,
            revision: self.revision,
            tick,
            pos: self.pos,
            kind: kind.into(),
            site,
            change: std::array::from_fn(|i| after[i] - before[i]),
        });
    }
    // Project the next plan on a copy. No model request or simulation advance.
    pub fn wish_preview(&self, p: Persona, game: &Game) -> serde_json::Value {
        use serde_json::json;
        let denied = Mind::restrictions(&p);
        let mut segments = vec![];
        for part in Mind::sequence(&p).split('再') {
            let (aim, negative) = Mind::instructions(part);
            let state = match aim {
                Some(i) if denied[i] => "blocked",
                Some(_) => "active",
                None if negative.contains(&true) => "rule",
                None => "unknown",
            };
            segments.push(json!({"aim":aim.map(|i|AIMS[i]),"state":state,
                "focus":game.map.named_goal(part).map(|s|s.name.as_str())}));
        }
        let mut candidate = self.clone();
        candidate.change(p, game.tick);
        let rest = candidate.feelings.remaining;
        for elapsed in 1..=u64::from(rest) {
            candidate.progress_break(game.tick + elapsed);
            candidate.feelings.settle(game.tick + elapsed);
        }
        let delay = candidate.tired;
        candidate.tired = 0;
        let mut departure = game.tick + 1 + u64::from(delay) + u64::from(rest);
        if !candidate.prepare(departure) {
            for t in departure..=departure + u64::from(candidate.tired) {
                candidate.feelings.settle(t);
            }
            departure += 1 + u64::from(candidate.tired);
        }
        candidate.plan(&game.map, departure, game.voyage.as_ref());
        let next = &game.map.sites[candidate.dest.unwrap()];
        let blocked: Vec<_> = AIMS
            .iter()
            .enumerate()
            .filter_map(|(i, key)| denied[i].then_some(*key))
            .collect();
        json!({"mind":candidate.mind,"stages":segments,"blocked":blocked,"reason":candidate.reason,
            "first":{"site":next.id,"name":next.name,"kind":next.kind,"island":next.island,
                "start":self.pos,"path":candidate.path.iter().rev().collect::<Vec<_>>(),
                "distance":candidate.path.len(),"sea":candidate.path.iter().filter(|&&i|game.map.tiles[i]<2).count()},
            "tick":game.tick,"departure":departure})
    }
    pub fn set_ban(&mut self, kind: usize, enabled: bool, tick: u64) -> bool {
        let Some(tag) = ["绝不狩猎", "绝不伐木", "绝不采矿", "绝不钓鱼"].get(kind)
        else {
            return false;
        };
        let suffix = format!("，{tag}");
        let mut persona = self.persona.clone();
        persona.soul = persona.soul.replace(&suffix, "");
        if enabled {
            persona.soul.push_str(&suffix);
        }
        if !persona.valid() {
            return false;
        }
        if self.persona.soul == persona.soul {
            return true;
        }
        self.change(persona, tick);
        true
    }
    pub fn bans(&self) -> [bool; 4] {
        let rules = Mind::restrictions(&self.persona);
        [3, 6, 7, 4].map(|i| rules[i])
    }
    pub fn bans_hunting(&self) -> bool {
        Mind::restrictions(&self.persona)[3]
    }
    pub fn new(p: Persona, pos: usize) -> Self {
        Self {
            feelings: Default::default(),
            id: 0,
            mind: Mind::fallback(&p),
            persona: p,
            pos,
            energy: 93,
            hp: 100,
            bag: Bag {
                food: 2,
                ..Default::default()
            },
            dest: None,
            path: vec![],
            reason: "观察四周".into(),
            log: vec![],
            visited: vec![],
            revision: 0,
            decisions: 0,
            next_thought: 0,
            tired: 0,
            history: vec![pos],
            priority: None,
            queued: None,
            last_action: None,
            activities: Default::default(),
        }
    }
    pub fn note(&mut self, tick: u64, text: impl Into<String>) {
        self.log.insert(
            0,
            Entry {
                tick,
                text: text.into(),
            },
        );
        self.log.truncate(40)
    }
    pub fn change(&mut self, p: Persona, tick: u64) {
        self.revision += 1;
        self.priority = None;
        self.queued = None;
        self.decisions = 0;
        self.next_thought = 0;
        self.mind = Mind::fallback(&p);
        self.persona = p;
        self.cancel();
        self.note(tick, "收到了新的心愿，重新规划旅程。");
    }
    pub fn suggest(&mut self, map: &Map, n: usize, tick: u64) -> bool {
        let center = map.landmark(n as u8 + 1, "village");
        let change = self.dest.is_some_and(|id| {
            let site = &map.sites[id];
            matches!(site.kind.as_str(), "tower" | "ruin" | "village")
                && site.island != center.island
        });
        let defer = change
            && (self.path.len() <= 12 || self.hp < 70 || (self.energy < 19 && self.bag.food == 0));
        if defer {
            self.queued = Some(n);
            self.note(tick, format!("先完成当前行程，再前往{}一带", center.name));
        } else {
            if change {
                self.cancel();
            }
            self.queued = None;
            self.priority = Some(n);
            self.note(tick, format!("航程计划 · 优先前往{}一带", center.name));
        }
        defer
    }
    pub fn planned_site(
        &self,
        map: &Map,
        tick: u64,
        voyage: Option<&crate::voyage::Voyage>,
    ) -> Option<u32> {
        if let Some(id) = self.dest.filter(|&id| map.sites[id].ready <= tick) {
            return Some(map.sites[id].id);
        }
        let mut candidate = self.clone();
        if candidate.dest.is_some() {
            candidate.cancel();
        }
        candidate.plan(map, tick, voyage);
        candidate.dest.map(|id| map.sites[id].id)
    }
    pub fn cancel(&mut self) {
        if let Some(n) = self.queued.take() {
            self.priority = Some(n);
        }
        self.path.clear();
        self.dest = None;
        self.reason = "重新规划".into();
        self.tired = 0;
    }
    fn wants(&self, map: &Map, tick: u64) -> (&'static str, &'static str) {
        let b = &self.bag;
        let safe = self.mind.nature == "谨慎";
        let denied = Mind::restrictions(&self.persona);
        if self.hp < if safe { 70 } else { 43 } {
            return ("village", "回村疗伤");
        }
        if self.energy < if safe { 38 } else { 19 } && b.food == 0 {
            if denied[9] {
                return ("village", "返回村庄补给");
            }
            return ("food", "补给不足，寻找食物");
        }
        if b.ore + b.wood + b.herb + b.food + b.relic >= 19 {
            return ("village", "背包已满，回村交易");
        }
        let free = |kind: &str| map.sites.iter().any(|s| s.kind == kind && s.ready <= tick);
        let aim = self.mind.aim.as_str();
        let season = crate::climate::at(tick);
        let village = || ("village", "带着物资返回村庄");
        match aim {
            "修灯塔" if free("tower") || b.wood < 2 || b.ore < 1 => {
                if b.wood < 2 {
                    ("wood", "修灯塔需要两份木材")
                } else if b.ore < 1 {
                    ("ore", "采集灯芯需要的铜矿")
                } else {
                    ("tower", "材料齐了，去修复灯塔")
                }
            }
            "赚钱" if b.ore + b.wood + b.herb + b.relic >= 3 || b.food > 5 => village(),
            "赚钱" => match self.mind.nature.as_str() {
                "谨慎" if season.berries >= 6 && !denied[9] && free("food") => {
                    ("food", "秋果丰收，采果换钱")
                }
                "谨慎" if season.fish < 3 && !denied[7] && free("ore") => {
                    ("ore", "冬季鱼少，改采铜矿")
                }
                "精明" if season.fish >= 4 && !denied[4] && free("fish") => {
                    ("fish", "夏季鱼群靠岸，捕鱼换钱")
                }
                "勇敢" if !denied[3] && free("wolf") => ("wolf", "领取猎狼赏金"),
                "谨慎" if !denied[4] => ("fish", "在岸边捕鱼换钱"),
                "仁慈" if !denied[5] && !denied[8] => ("herb", "采药供应村庄"),
                _ if !denied[7] => ("ore", "铜矿在集市上很值钱"),
                _ if !denied[6] => ("wood", "采集木材换钱"),
                _ if !denied[4] => ("fish", "捕鱼换钱"),
                _ => village(),
            },
            "助人" if b.herb > 0 => ("village", "为村民送药"),
            "助人" => ("herb", "寻找村民需要的药草"),
            "狩猎" if free("wolf") => ("wolf", "追踪荒原狼"),
            "钓鱼" => ("fish", "去浅滩垂钓"),
            "采药" => ("herb", "收集月光草"),
            "伐木" => ("wood", "储备木材"),
            "采矿" => ("ore", "寻找铜矿脉"),
            "采果" => ("food", "采集浆果"),
            "探险" if b.relic >= 3 => ("village", "把遗物带回村庄"),
            _ if !denied[0] && free("ruin") => ("ruin", "探查古代遗迹"),
            _ if b.relic > 0 => village(),
            _ if !denied[4] => ("fish", "等待新的机会，先去捕鱼"),
            _ => ("village", "回村等待新的机会"),
        }
    }
    fn plan(&mut self, map: &Map, tick: u64, voyage: Option<&crate::voyage::Voyage>) {
        self.mind.align(&self.persona, self.decisions);
        let (mut kind, mut why) = self.wants(map, tick);
        let shelter = self.wary()
            && matches!(kind, "wolf" | "ruin")
            && (self.hp < 95 || self.energy < 65 || self.feelings.pressure >= 60);
        if shelter {
            why = if kind == "wolf" {
                "压力过高，暂缓狩猎，先回村休整"
            } else {
                "压力过高，暂缓探险，先回村休整"
            };
            kind = "village";
            self.feelings.detour = Some(tick);
        }
        let curious = self.mind.nature == "好奇";
        let focus = self.focus(map);
        let local = shelter || self.hp < 43 || (self.energy < 19 && self.bag.food == 0);
        let preferred = self.priority.filter(|_| {
            !local
                && focus.is_none()
                && match self.mind.aim.as_str() {
                    "助人" => kind == "village" && self.bag.herb > 0,
                    "修灯塔" => kind == "tower",
                    "探险" => kind == "ruin",
                    _ => !matches!(kind, "village" | "food"),
                }
        });
        if !local && focus.is_none() && preferred.is_none() && self.priority.is_none()
            && !matches!(kind,"village"|"tower") && !self.persona.prompt.contains('再')
            && !self.persona.prompt.to_lowercase().contains("then")
        {
            if let Some(work)=voyage.and_then(|v|v.vocation(self,tick)){
                if map.sites.iter().any(|s|s.kind==work && s.ready<=tick){
                    kind=work;
                    why="推进个人生计";
                }
            }
        }
        let b=&self.bag;
        let rested=self.energy>=if self.mind.nature=="谨慎"{38}else{25}||b.food>0;
        let revisit=if !local && rested && b.ore+b.wood+b.herb+b.food+b.relic<19{
            voyage.and_then(|v|v.echo_target(self,map,tick))
        }else{None};
        let find = |k: &str| {
            map.sites
                .iter()
                .enumerate()
                .filter(|(_, s)| s.kind == k && s.ready <= tick)
                .min_by_key(|(i, s)| {
                    let preference = match focus {
                        Some(place) if !local => distance(place.pos, s.pos) * 5,
                        _ if preferred.is_some() => {
                            distance(
                                map.landmark(preferred.unwrap() as u8 + 1, "village").pos,
                                s.pos,
                            ) * 5
                        }
                        _ => 0,
                    };
                    let market = if k == "village" && !local && self.hp >= 70 {
                        voyage.map_or(0, |v| v.market_penalty(self, s.island))
                    } else {
                        0
                    };
                    preference
                        + market
                        + voyage.map_or(0, |v| {
                            let island = usize::from(s.island - 1);
                            if !local
                                && ((matches!((island, k), (1, "herb") | (2, "ore") | (3, "wood"))
                                    && v.risk(island, tick))
                                    || (island == 4 && v.risk(4, tick)))
                            {
                                if self.mind.nature == "谨慎" {
                                    60
                                } else {
                                    20
                                }
                            } else {
                                0
                            }
                        })
                        + if k == "village"
                            && self.mind.aim == "助人"
                            && self.bag.herb > 0
                            && !local
                            && focus.is_none()
                        {
                            s.level as usize * 3
                        } else {
                            0
                        }
                        + distance(self.pos, s.pos)
                        + if !shelter && self.visited.contains(i) {
                            if curious {
                                60
                            } else {
                                9
                            }
                        } else {
                            0
                        }
                })
        };
        let mut from_note = false;
        let follow_up = if kind == "village"
            && !local
            && self.hp >= 70
            && !self.wary()
            && self.mind.aim == "助人"
            && self.bag.herb > 0
            && focus.is_none()
            && preferred.is_none()
            && !Mind::restrictions(&self.persona)[8]
        {
            voyage
                .and_then(|v| {
                    let i = self.id.checked_sub(1)? as usize;
                    v.relief_target(i, tick).or_else(|| {
                        from_note = true;
                        v.message_target(i, tick)
                    })
                })
                .and_then(|k| {
                    map.sites.iter().enumerate().find(|(_, s)| {
                        s.kind == "village" && s.island as usize == k + 1 && s.ready <= tick
                    })
                })
        } else {
            None
        };
        if follow_up.is_some() {
            why = if from_note {
                "按同伴药讯送药"
            } else {
                "回访缺药村庄"
            };
        }
        if let Some(id)=revisit.filter(|_|follow_up.is_none()){
            self.reason="履行旧日邀约".into();
            self.path=map.path(self.pos,map.sites[id].pos);
            self.dest=Some(id);
            return;
        }
        let (id, s) = follow_up
            .or_else(|| find(kind))
            .unwrap_or_else(|| find("village").unwrap());
        self.reason = if s.kind == kind {
            why
        } else {
            "资源尚未恢复，去村庄整备"
        }
        .into();
        if let Some(place) = focus.filter(|_| !local) {
            self.reason.push_str(&format!(" · {}一带", place.name));
        }
        if let Some(n) = preferred {
            self.reason.push_str(&format!(
                " · 优先{}一带",
                map.landmark(n as u8 + 1, "village").name
            ));
        }
        self.path = map.path(self.pos, s.pos);
        self.dest = Some(id);
    }
    pub fn focus<'a>(&self, map: &'a Map) -> Option<&'a Site> {
        let prompt = &self.persona.prompt;
        if prompt.contains('再') || prompt.to_ascii_lowercase().contains(" then ") {
            map.named_goal(
                &Mind::stage(
                    &self.persona,
                    self.decisions,
                    &Mind::restrictions(&self.persona),
                )
                .1,
            )
        } else {
            map.named_goal(prompt)
        }
    }
    fn act(&mut self, map: &mut Map, tick: u64) {
        let id = self.dest.take().unwrap();
        let s = &mut map.sites[id];
        if s.ready > tick {
            self.note(tick, "这里已被其他旅人采过，换个地方。");
            return;
        }
        if !self.visited.contains(&id) {
            self.visited.push(id)
        }
        if self.priority.is_some()
            && match self.mind.aim.as_str() {
                "助人" => s.kind == "village" && self.bag.herb > 0,
                "修灯塔" => s.kind == "tower",
                "探险" => s.kind == "ruin",
                _ => s.kind != "village",
            }
        {
            self.priority = None;
        }
        self.energy = (self.energy - 4).max(0);
        let b = &mut self.bag;
        let bonus = if self.mind.nature == "精明" { 2 } else { 0 };
        let mut cooldown = 100;
        let season = crate::climate::at(tick);
        let result = match s.kind.as_str() {
            "food" => {
                b.food += season.berries;
                format!("采到 {} 份浆果", season.berries)
            }
            "fish" => {
                b.food += season.fish;
                b.gold += 2;
                format!("捕到 {} 条鱼，获得 2 金", season.fish)
            }
            "wood" => {
                b.wood += 2;
                "收获 2 份木材".into()
            }
            "herb" => {
                b.herb += season.herbs;
                format!("采到 {} 株月光草", season.herbs)
            }
            "ore" => {
                b.ore += 2;
                "开采了 2 份铜矿".into()
            }
            "wolf" => {
                cooldown = 230;
                b.hunts += 1;
                b.gold += 14;
                b.renown += 2;
                let dmg = if self.mind.nature == "勇敢" { 13 } else { 24 };
                self.hp -= dmg;
                format!("赶走荒原狼，赏金 +14，生命 -{dmg}")
            }
            "ruin" => {
                // Five sites should support a full circuit without prolonged waits.
                cooldown = 190;
                b.relic += 1;
                b.renown += 2;
                self.hp -= 8;
                "发现一件遗物，擦伤 -8".into()
            }
            "tower" if b.wood >= 2 && b.ore >= 1 => {
                cooldown = 620;
                s.level += 1;
                b.wood -= 2;
                b.ore -= 1;
                b.renown += 8;
                b.gold += 20;
                format!("点亮第 {} 盏航灯，声望 +8，金币 +20", s.level)
            }
            "village" => {
                cooldown = 0;
                let gifts = if self.mind.aim == "助人"
                    || (self.mind.nature == "仁慈"
                        && self.mind.aim != "赚钱"
                        && !Mind::restrictions(&self.persona)[8])
                {
                    b.herb
                } else {
                    0
                };
                s.level += gifts;
                b.renown += gifts * 3;
                let value = (b.herb - gifts) * 4
                    + b.ore * 6
                    + b.wood * 3
                    + b.relic * 20
                    + b.food.saturating_sub(2) * 2;
                let earned = if value > 0 { value + bonus } else { 0 };
                b.gold += earned;
                b.ore = 0;
                b.wood = 0;
                b.herb = 0;
                b.relic = 0;
                b.food = 2;
                self.hp = 100;
                self.energy = 100;
                format!("住宿休整，交易 +{earned} 金，赠药 {gifts} 株")
            }
            _ => "材料不足".into(),
        };
        s.ready = tick + cooldown;
        self.last_action = Some(id);
        self.decisions += 1;
        if let Some(n) = self.queued.take() {
            self.priority = Some(n);
        }
        self.tired = 4;
        self.reason = result.clone();
        self.note(tick, format!("{} · {result}", s.name));
    }
    pub(crate) fn prepare(&mut self, tick: u64) -> bool {
        if self.tired > 0 {
            self.tired -= 1;
            return false;
        }
        if self.energy < if self.mind.nature == "谨慎" { 38 } else { 25 } && self.bag.food > 0 {
            let before = self.balances();
            self.bag.food -= 1;
            self.energy += 52;
            self.feelings.update(crate::feelings::Cause::Meal, tick);
            self.record_activity(tick, "meal", None, before);
            self.note(tick, "吃掉一份干粮，体力 +52");
        } else if self.energy <= 0 {
            let before = self.balances();
            self.energy = 57;
            self.feelings.update(crate::feelings::Cause::Camp, tick);
            self.tired = 10;
            self.record_activity(tick, "camp", None, before);
            self.note(tick, "就地扎营休息，恢复体力");
            return false;
        }
        true
    }
    pub(crate) fn step(
        &mut self,
        map: &mut Map,
        tick: u64,
        storm: bool,
        voyage: Option<&crate::voyage::Voyage>,
    ) -> Option<(Bag, [i64; 9])> {
        if !self.prepare(tick) {
            return None;
        }
        if self.dest.is_some_and(|id| map.sites[id].ready > tick) {
            self.cancel()
        }
        if self.dest.is_none() {
            self.plan(map, tick, voyage)
        }
        if let Some(pos) = self.path.pop() {
            self.pos = pos;
            self.history.push(pos);
            if self.history.len() > 90 {
                self.history.remove(0);
            }
            self.energy -= 1;
            if map.tiles[pos] < 2 {
                self.tired = if storm { 2 } else { 1 }
            }
            None
        } else {
            // Market settlement needs the inventory after the travel meal,
            // immediately before the village consumes or sells any goods.
            let arriving = (self.bag.clone(), self.balances());
            self.act(map, tick);
            Some(arriving)
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Game {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub voyage: Option<crate::voyage::Voyage>,
    pub tick: u64,
    pub speed: u32,
    pub map: Map,
    pub agents: Vec<Agent>,
}
impl Game {
    // A suggestion replaces only the current route. No teleport, payment or
    // bypassing cooldowns. A later assignment or a new wish may redirect it.
    pub(crate) fn return_to_port(&mut self, index: usize, port: usize, tick: u64, good: usize) -> bool {
        let Some(a) = self.agents.get_mut(index) else { return false };
        let available = match good {
            0 => a.bag.food.saturating_sub(2),
            2 => a.bag.herb,
            _ => return false,
        };
        if port >= 5 || available == 0 || tick > self.tick || a.hp < 43 || a.feelings.remaining > 0 {
            return false;
        }
        let Some(item) = a.activities.iter().find(|r| r.site.is_some()) else { return false };
        if item.tick != tick || item.revision != a.revision || item.routed || !matches!((good,item.kind.as_str()),(0,"food"|"fish") | (2,"herb"))
            || item.change[if good == 0 { 1 } else { 4 }] <= 0 {
            return false;
        }
        let Some((site, stop)) = self.map.sites.iter().enumerate().find(|(_,s)|
            s.island as usize == port+1 && s.kind == "village" && s.ready <= self.tick)
            else { return false };
        let path = self.map.path(a.pos, stop.pos);
        if path.first().copied().unwrap_or(a.pos) != stop.pos { return false; }
        a.activities.iter_mut().find(|r| r.site.is_some()).unwrap().routed = true;
        a.dest = Some(site);
        a.path = path;
        a.reason = "按约返港交货".into();
        a.note(self.tick, "按约返港交货");
        true
    }
    pub fn new(seed: u32) -> Self {
        let map = Map::generate(seed);
        let agents = [
            (
                "阿岚",
                "好奇的远行者，愿意渡海寻找旧文明的线索。",
                "探索各岛的遗迹，带回古老的宝物。",
            ),
            (
                "小满",
                "仁慈的草药师，把村民的健康放在第一位。",
                "采药送给村里需要帮助的人。",
            ),
            (
                "岩舟",
                "谨慎的工匠，喜欢亲手修复旧建筑。",
                "收集材料，点亮群岛的灯塔。",
            ),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (n, s, p))| {
            let mut a = Agent::new(
                Persona {
                    name: n.into(),
                    soul: s.into(),
                    prompt: p.into(),
                },
                map.sites[0].pos + [0, 4, W * 3][i],
            );
            a.id = i as u32 + 1;
            a
        })
        .collect();
        Self {
            schema: 1,
            voyage: None,
            tick: 0,
            map,
            speed: 1,
            agents,
        }
    }
    pub fn storm(&self) -> bool {
        if let Some(active) = self.voyage.as_ref().and_then(|v| v.weather()) {
            return active;
        }
        crate::climate::storm(self.map.seed, self.tick)
    }
    pub fn step(&mut self) {
        if self.voyage.as_ref().is_some_and(|v| v.blocked()) {
            return;
        }
        self.tick += 1;
        let storm = self.storm();
        let mut voyage = self.voyage.take();
        for a in &mut self.agents {
            a.last_action = None;
        }
        let count = self.agents.len();
        for offset in 0..count {
            let i = if voyage.is_some() {
                (offset + self.tick as usize) % count
            } else {
                offset
            };
            if voyage.as_ref().is_some_and(|v| v.busy(i)) {
                continue;
            }
            let a = &mut self.agents[i];
            if self.map.tiles[a.pos] >= 2 && a.progress_break(self.tick) {
                continue;
            }
            let (count, hp) = (a.decisions, a.hp);
            let energy = a.energy;
            let from = a.pos;
            let arrival = a.step(&mut self.map, self.tick, storm, voyage.as_ref());
            if let Some(v) = &mut voyage {
                if let Some(d) = a
                    .dest
                    .filter(|_| self.map.tiles[a.pos] < 2 && a.pos != from)
                {
                    let k = (self.map.sites[d].island - 1) as usize;
                    if a.tired == 1 + u32::from(storm) {
                        a.tired = crate::voyage::Voyage::sea_delay(
                            &self.map,
                            k,
                            self.tick,
                            storm && !v.pilot(k, self.tick),
                            v.passage(k, self.tick),
                        );
                    }
                }
            }
            if a.pos != from && self.map.tiles[a.pos] < 2 && storm {
                a.feelings.update(crate::feelings::Cause::Storm, self.tick);
            }
            if let Some((bag, before)) = arrival {
                let mut market = None;
                if let Some(v) = &mut voyage {
                    market = v.after_action(i, a, &self.map, self.tick, (count, bag, hp));
                    if let Some(id) = a.last_action {
                        v.wild_harvest(&mut self.map.sites[id], self.tick);
                    }
                }
                if let Some(id) = a.last_action {
                    let site = &self.map.sites[id];
                    let kind = if site.kind == "tower" && (before[2] < 2 || before[3] < 1) {
                        "shortage"
                    } else {
                        &site.kind
                    };
                    a.record_activity(self.tick, kind, Some(id), before);
                    a.activities.front_mut().unwrap().market = market;
                    if kind == "village" {
                        a.feelings.update(crate::feelings::Cause::Port, self.tick);
                    }
                }
            }
            if hp > a.hp {
                a.feelings.update(crate::feelings::Cause::Injury, self.tick);
            }
            if energy > 0 && a.energy == 0 {
                a.feelings
                    .update(crate::feelings::Cause::Exhaustion, self.tick);
            }
        }
        if let Some(mut v) = voyage {
            v.courier(self, storm);
            v.advance(self);
            v.society_step(self,storm);
            v.frontier.step(self.tick,storm,&mut v.ports);
            v.outpost_dawn(self.tick,storm);
            v.exchange_notes(self);
            self.voyage = Some(v);
        }
        for a in &mut self.agents {
            a.feelings.settle(self.tick);
        }
    }
}
