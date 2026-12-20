//! Personal projects keep the original calling across edits. Evidence belongs to the traveler.
use crate::{
    sim::{Agent, Bag, Game},
    voyage::Voyage,
    world::Site,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const START: [u8; 3] = [2, 9, 17];
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Mark {
    pub site: u32,
    pub tick: u64,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Choice {
    pub tick: u64,
    pub event: u8,
    pub choice: u8,
    pub sponsor: bool,
    pub fee: u32,
    pub auto: bool,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Calling {
    pub role: usize,
    pub evidence: [Option<Mark>; 5],
    pub story: Vec<Choice>,
    pub heirloom: Option<u8>,
}
impl Calling {
    pub fn new(role: usize) -> Self {
        Self {
            role,
            evidence: Default::default(),
            story: vec![],
            heirloom: None,
        }
    }
    pub fn home(&self) -> usize {
        [4, 1, 3, 0, 2, 0][self.role]
    }
    fn accepts(&self, kind: &str) -> bool {
        match self.role {
            0 => kind == "ruin",
            1 | 3 => kind == "village",
            2 => kind == "tower",
            4 => matches!(kind, "wolf" | "village"),
            5 => kind == "fish",
            _ => false,
        }
    }
    pub fn record(&mut self, site: &Site, a: &Agent, before: &Bag, t: u64) {
        if !self.accepts(&site.kind) {
            return;
        }
        let success = match self.role {
            3 => a.bag.gold > before.gold,
            5 => a.bag.food > before.food,
            _ => a.bag.renown > before.renown,
        };
        let flag = &mut self.evidence[usize::from(site.island - 1)];
        if success && flag.is_none() {
            *flag = Some(Mark {
                site: site.id,
                tick: t,
            });
        }
    }
    pub fn final_choice(&self) -> Option<u8> {
        self.story.get(2).map(|d| d.choice)
    }
    fn count(&self) -> usize {
        self.evidence.iter().flatten().count()
    }
    pub fn valid(&self, v: &Voyage, g: &Game) -> bool {
        self.role < 6
            && self.story.len() <= 3
            && self.heirloom.map_or(true, |n| n < 2)
            && self.evidence.iter().enumerate().all(|(k, m)| {
                m.as_ref().map_or(true, |m| {
                    m.tick > 0
                        && m.tick <= g.tick
                        && g.map.sites.iter().any(|s| {
                            s.id == m.site
                                && self.accepts(&s.kind)
                                && usize::from(s.island) == k + 1
                        })
                })
            })
            && self.story.iter().enumerate().all(|(j, d)| {
                let marks = self
                    .evidence
                    .iter()
                    .flatten()
                    .filter(|m| m.tick <= d.tick)
                    .count();
                let at = v.history.get(usize::from(START[j]) - 2);
                d.event >= START[j]
                    && d.event <= v.event
                    && d.choice <= 1
                    && d.tick <= g.tick
                    && at.is_some_and(|r| r.tick <= d.tick)
                    && v.history
                        .get(d.event.saturating_sub(1) as usize)
                        .map_or(true, |r| d.tick <= r.tick)
                    && (j == 0 || self.story[j - 1].tick <= d.tick)
                    && if d.sponsor {
                        marks > 0 && marks < j + 1 && !d.auto && d.fee == 6 * (j + 1 - marks) as u32
                    } else {
                        marks > j && d.fee == 0
                    }
            })
    }
    pub fn recall(&self) -> String {
        format!(
            "个人志愿：{}。已在{}座岛亲自完成相关工作，已选路线 {:?}，上一季传承 {:?}。",
            [
                "绘海图",
                "建巡诊网",
                "修夜灯",
                "设互助仓",
                "护山道",
                "绘渔汛"
            ][self.role],
            self.count(),
            self.story.iter().map(|s| s.choice).collect::<Vec<_>>(),
            self.heirloom
        )
    }
    fn ready(&self, event: u8) -> bool {
        let j = self.story.len();
        j < 3 && event >= START[j] && self.count() > j
    }
    fn fee(&self) -> u32 {
        (self.story.len() + 1).saturating_sub(self.count()) as u32 * 6
    }
}
impl Voyage {
    pub fn milestones(&self) -> Option<Vec<Value>> {
        let list = self.callings.as_ref()?;
        Some(list.iter().enumerate().map(|(i,c)|{
            let j=c.story.len();
            let unlocked=j<3&&self.event>=START[j]&&!self.busy(i);
            let fee=c.fee();
            json!({"home":c.home(),"count":c.count(),"opens":START.get(j),"busy":self.busy(i),
                "ready":unlocked&&c.ready(self.event),"cost":fee,"sponsor":unlocked&&!self.auto&&c.count()>0&&fee>0&&self.ledger.gold>=fee})
        }).collect())
    }
    pub fn milestone(
        &mut self,
        g: &mut Game,
        i: usize,
        j: usize,
        choice: u8,
        sponsor: bool,
        quote: u32,
    ) -> bool {
        if i >= 3 || j >= 3 || choice > 1 || self.busy(i) || self.event < START[j] {
            return false;
        }
        let Some(list) = &mut self.callings else {
            return false;
        };
        let c = &mut list[i];
        if c.story.len() != j
            || c.count() == 0
            || sponsor == c.ready(self.event)
            || self.auto && sponsor
        {
            return false;
        }
        let fee = c.fee();
        if quote != fee || self.ledger.gold < fee {
            return false;
        }
        self.ledger.gold -= fee;
        let k = c.home();
        let p = &mut self.ports[k];
        p.cash += fee;
        c.story.push(Choice {
            event: self.event,
            tick: g.tick,
            choice,
            sponsor,
            fee,
            auto: self.auto,
        });
        let person = &mut self.people[i];
        person.xp = (person.xp + if sponsor { 1 } else { 2 }).min(59999);
        let n = j as u8 + 1;
        if choice == 0 {
            let item = match c.role {
                0 | 3 => &mut person.lamp,
                1 | 5 => &mut person.rope,
                _ => &mut person.armor,
            };
            *item = (*item).saturating_add(n).min(99);
        } else {
            p.goodwill(4 * i32::from(n));
            match c.role {
                0 => self.charts = self.charts.saturating_add(1),
                1 => {
                    p.treat(u32::from(n));
                    if j == 2 {
                        p.clinic = true;
                    }
                }
                2 => {
                    p.route = true;
                    if j == 2 {
                        self.dock = true;
                    }
                }
                3 => self.debt = self.debt.saturating_sub(2 * u32::from(n)),
                4 => {
                    p.treat(u32::from(n));
                    if j == 2 {
                        self.safe_woods = true;
                    }
                }
                _ => {
                    p.route = true;
                    if j == 2 {
                        self.warehouse = true;
                    }
                }
            }
        }
        let a = &mut g.agents[i];
        a.revision += 1;
        a.note(
            g.tick,
            format!(
                "个人心愿 · {} / 3 · {}",
                n,
                if choice == 0 {
                    "随身装备"
                } else {
                    "支援港口"
                }
            ),
        );
        true
    }
    pub fn pursue(&mut self, g: &mut Game) {
        for i in 0..3 {
            let c = &self.callings.as_ref().unwrap()[i];
            if !c.ready(self.event) || self.busy(i) {
                continue;
            }
            let a = &g.agents[i];
            let p = &self.ports[c.home()];
            let share = match a.mind.nature.as_str() {
                "仁慈" => true,
                "精明" => self.debt > 0,
                "谨慎" => a.hp >= 70 && !p.route,
                "勇敢" => p.patients >= 2,
                _ => !c.story.is_empty(),
            };
            self.milestone(g, i, c.story.len(), u8::from(share), false, 0);
        }
    }
}
