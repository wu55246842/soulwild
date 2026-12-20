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
    fn instructions(text: &str) -> (Option<usize>, [bool; 10]) {
        let words = [
            "探险|探索|遗迹|旅行|神殿|祭坛|失落花园|白骨拱门|explore",
            "赚钱|挣钱|经商|贸易|金币|发财|致富|trade",
            "灯塔|建造|build",
            "狩猎|打猎|猎狼|杀狼|hunt",
            "钓|鱼|fish",
            "采药|草药|herb",
            "伐木|砍树|木材|wood",
            "采矿|挖矿|铜矿|mine",
            "助人|救|帮助|送药|送给|帮忙|赠药|help",
            "果|berry",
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
                "不想",
                "避免",
                "不去",
                "不许",
                "绝不",
                "不打猎",
                "不狩猎",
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
        let mut denied = Self::instructions(&format!("{}，{}", p.soul, p.prompt)).1;
        denied[2] |= denied[6] || denied[7];
        denied[8] |= denied[5];
        denied
    }
    pub fn align(&mut self, p: &Persona, actions: u64) {
        let denied = Self::restrictions(p);
        let sequence: Vec<_> = p
            .prompt
            .split('再')
            .filter_map(|part| Self::instructions(part).0)
            .filter(|i| !denied[*i])
            .collect();
        if let Some(i) = sequence.get((actions as usize / 3) % sequence.len().max(1)) {
            self.aim = AIMS[*i].into();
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
#[derive(Serialize, Deserialize, Default, Clone)]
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
#[derive(Serialize, Deserialize, Clone)]
pub struct Entry {
    pub tick: u64,
    pub text: String,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Agent {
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
}
impl Agent {
    pub fn new(p: Persona, pos: usize) -> Self {
        Self {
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
        self.decisions = 0;
        self.next_thought = 0;
        self.mind = Mind::fallback(&p);
        self.persona = p;
        self.cancel();
        self.note(tick, "收到了新的心愿，重新规划旅程。");
    }
    pub fn cancel(&mut self) {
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
    fn plan(&mut self, map: &Map, tick: u64) {
        self.mind.align(&self.persona, self.decisions);
        let (kind, why) = self.wants(map, tick);
        let curious = self.mind.nature == "好奇";
        let focus = map.sites.iter().find(|s| {
            matches!(s.kind.as_str(), "village" | "tower" | "ruin")
                && self
                    .persona
                    .prompt
                    .split(['，', '。', ',', '；'])
                    .any(|part| {
                        part.contains(&s.name)
                            && !["不要", "别去", "避开", "远离"]
                                .iter()
                                .any(|k| part.contains(k))
                    })
        });
        let local = self.hp < 43 || (self.energy < 19 && self.bag.food == 0);
        let find = |k: &str| {
            map.sites
                .iter()
                .enumerate()
                .filter(|(_, s)| s.kind == k && s.ready <= tick)
                .min_by_key(|(i, s)| {
                    let preference = match focus {
                        Some(place) if !local => distance(place.pos, s.pos) * 5,
                        _ => 0,
                    };
                    preference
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
                        + if self.visited.contains(i) {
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
        let (id, s) = find(kind).unwrap_or_else(|| find("village").unwrap());
        self.reason = if s.kind == kind {
            why
        } else {
            "资源尚未恢复，去村庄整备"
        }
        .into();
        if let Some(place) = focus.filter(|_| !local) {
            self.reason.push_str(&format!(" · {}一带", place.name));
        }
        self.path = map.path(self.pos, s.pos);
        self.dest = Some(id);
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
        self.energy = (self.energy - 4).max(0);
        let b = &mut self.bag;
        let bonus = if self.mind.nature == "精明" { 2 } else { 0 };
        let mut cooldown = 100;
        let result = match s.kind.as_str() {
            "food" => {
                b.food += 4;
                "采到 4 份浆果".into()
            }
            "fish" => {
                b.food += 3;
                b.gold += 2;
                "捕到 3 条鱼，获得 2 金".into()
            }
            "wood" => {
                b.wood += 2;
                "收获 2 份木材".into()
            }
            "herb" => {
                b.herb += 2;
                "采到 2 株月光草".into()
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
        self.decisions += 1;
        self.tired = 4;
        self.reason = result.clone();
        self.note(tick, format!("{} · {result}", s.name));
    }
    fn step(&mut self, map: &mut Map, tick: u64, storm: bool) {
        if self.tired > 0 {
            self.tired -= 1;
            return;
        }
        if self.energy < if self.mind.nature == "谨慎" { 38 } else { 25 } && self.bag.food > 0 {
            self.bag.food -= 1;
            self.energy += 52;
            self.note(tick, "吃掉一份干粮，体力 +52");
        } else if self.energy <= 0 {
            self.energy = 57;
            self.tired = 10;
            self.note(tick, "就地扎营休息，恢复体力");
            return;
        }
        if self.dest.is_some_and(|id| map.sites[id].ready > tick) {
            self.cancel()
        }
        if self.dest.is_none() {
            self.plan(map, tick)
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
        } else {
            self.act(map, tick)
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Game {
    pub tick: u64,
    pub speed: u32,
    pub map: Map,
    pub agents: Vec<Agent>,
}
impl Game {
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
            Agent::new(
                Persona {
                    name: n.into(),
                    soul: s.into(),
                    prompt: p.into(),
                },
                map.sites[0].pos + [0, 4, W * 3][i],
            )
        })
        .collect();
        Self {
            tick: 0,
            map,
            speed: 1,
            agents,
        }
    }
    pub fn storm(&self) -> bool {
        hash(self.map.seed ^ (self.tick / 90) as u32) % 5 == 0
    }
    pub fn step(&mut self) {
        self.tick += 1;
        let storm = self.storm();
        for a in &mut self.agents {
            a.step(&mut self.map, self.tick, storm)
        }
    }
}
