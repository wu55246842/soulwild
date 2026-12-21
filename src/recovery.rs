//! A single voluntary shore project after the first storm. Local effects are
//! recorded at completion and on each of the following three shifts.
use crate::{
    pharmacy::Inbound,
    sim::{Game, Mind},
    voyage::{Cargo, Voyage},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Work {
    Pier,
    Rounds,
}
impl Work {
    fn cost(self) -> Cargo {
        match self {
            Self::Pier => Cargo {
                wood: 2,
                ore: 1,
                ..Default::default()
            },
            Self::Rounds => Cargo {
                food: 1,
                herb: 1,
                ..Default::default()
            },
        }
    }
    fn duration(self) -> u64 {
        match self {
            Self::Pier => 120,
            Self::Rounds => 30,
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Pier => "修复商埠",
            Self::Rounds => "流动巡诊",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Plan {
    pub event: u8,
    pub tick: u64,
    pub work: Work,
    pub cost: Cargo,
    pub ready: u64,
    pub route: bool,
    pub waiting: u32,
    pub stock: u32,
    pub clinic: bool,
    pub votes: [Option<Work>; 3],
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Opening {
    pub route: bool,
    pub queue: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Day {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charter: Option<Charter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ferry: Option<Inbound>,
    pub tick: u64,
    pub cash: u32,
    pub queue: u32,
    pub stock: u32,
    pub target_stock: u32,
    pub amount: u32,
    pub from: usize,
    pub to: usize,
    pub eta: u64,
    pub arrival: Option<u32>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Charter {
    pub start: u64,
    pub port: usize,
    pub tick: u64,
    pub fee: u32,
    pub original: u64,
    pub eta: u64,
}
impl Day {
    fn quote(&self, g: &Game, t: u64) -> Option<Charter> {
        if self.amount == 0 || self.from == self.to || t < self.tick || t >= self.eta {
            return None;
        }
        let mut at = self.tick;
        let mut saved = 0;
        for cost in stages(g, self.from, self.to) {
            // A sea crossing already started cannot be shortened retroactively.
            if at >= t && cost == 2 {
                saved += 1;
            }
            at += cost;
        }
        (saved > 0).then(|| Charter {
            start: self.tick,
            port: self.to,
            tick: t,
            fee: ((saved + 3) / 4).min(6) as u32,
            original: at,
            eta: at - saved,
        })
    }
    fn valid_eta(&self, g: &Game) -> bool {
        if let Some(c) = &self.charter {
            c.tick <= g.tick && self.eta == c.eta && self.quote(g, c.tick).as_ref() == Some(c)
        } else {
            self.eta == self.tick + travel(g, self.from, self.to)
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub plan: Plan,
    pub opening: Option<Opening>,
    pub days: Vec<Day>,
}
impl Project {
    fn first(&self) -> u64 {
        let offset = if self.plan.work == Work::Rounds {
            180
        } else {
            0
        };
        let candidate = self.plan.ready / 360 * 360 + offset;
        candidate + if candidate <= self.plan.ready { 360 } else { 0 }
    }
    fn benefit(work: Work, cash: u32, queue: u32, stock: u32, target_stock: u32) -> u32 {
        match work {
            Work::Pier => 6.min(360u32.saturating_sub(cash)),
            Work::Rounds => 2
                .min(if queue > 0 {
                    queue
                } else {
                    6u32.saturating_sub(target_stock)
                })
                .min(stock.saturating_sub(8)),
        }
    }
    pub fn valid(&self, v: &Voyage, g: &Game) -> bool {
        let p = &self.plan;
        if !matches!(p.event, 9 | 10)
            || p.event > v.event
            || p.tick > g.tick
            || g.schema < 16
            || !v
                .storm_log
                .as_ref()
                .is_some_and(|s| s.result.is_some() && s.deadline <= p.tick)
            || !v
                .history
                .get(p.event as usize - 2)
                .is_some_and(|r| r.tick <= p.tick)
            || (if p.event == v.event {
                !v.waiting || p.tick < v.opened
            } else {
                !v.history
                    .get(p.event as usize - 1)
                    .is_some_and(|r| r.tick >= p.tick)
            })
            || p.ready != p.tick + p.work.duration()
            || p.cost != p.work.cost()
            || p.waiting >= 1000
            || p.stock >= 1_000_000
            || self.opening.is_some() != (g.tick >= p.ready)
            || self.opening.as_ref().is_some_and(|s| s.queue >= 1000)
            || self.days.len() > 3
        {
            return false;
        }
        let first = self.first();
        let count = if g.tick < first {
            0
        } else {
            ((g.tick - first) / 360 + 1).min(3) as usize
        };
        self.days.len() == count
            && self.days.iter().enumerate().all(|(i, d)| {
                d.tick == first + i as u64 * 360
                    && d.cash < 1_000_000
                    && d.stock < 1_000_000
                    && d.target_stock < 1_000_000
                    && (d.to != 1 || d.target_stock == d.stock)
                    && d.queue < 1000
                    && d.ferry.map_or(true, |f| {
                        p.work == Work::Rounds
                            && f.start < d.tick
                            && (1..=6).contains(&f.qty)
                            && matches!(f.capacity, 1 | 3)
                    })
                    && {
                        let (s, q) = d.ferry.map_or((d.target_stock, d.queue), |f| {
                            f.forecast(d.target_stock, d.queue)
                        });
                        d.amount == Self::benefit(p.work, d.cash, q, d.stock, s)
                    }
                    && d.from == 1
                    && d.to < 5
                    && (if p.work == Work::Pier {
                        d.to == 1 && d.eta == d.tick && d.arrival.is_none() && d.charter.is_none()
                    } else {
                        (d.amount > 0 || d.to == 1)
                            && d.valid_eta(g)
                            && d.eta < d.tick + 360
                            && d.arrival.is_some() == (d.eta <= g.tick)
                            && d.arrival.map_or(true, |n| n < 1000)
                    })
            })
    }
}
impl Voyage {
    pub fn charter_offer(&self, g: &Game) -> Option<Charter> {
        let job = self.recovery.as_ref()?;
        let d = job.days.last()?;
        if g.speed != 0
            || job.plan.work != Work::Rounds
            || d.charter.is_some()
            || d.arrival.is_some()
        {
            return None;
        }
        d.quote(g, g.tick)
    }
    pub fn hire_launch(&mut self, g: &Game, offer: Charter) -> bool {
        if self.charter_offer(g).as_ref() != Some(&offer) || self.ledger.gold < offer.fee {
            return false;
        }
        let d = self.recovery.as_mut().unwrap().days.last_mut().unwrap();
        self.ledger.gold -= offer.fee;
        d.eta = offer.eta;
        d.charter = Some(offer);
        true
    }
    pub fn rounds_inbound(&self, k: usize) -> Option<Inbound> {
        let job = self.recovery.as_ref()?;
        let d = job.days.last()?;
        (job.plan.work == Work::Rounds && d.to == k && d.arrival.is_none() && d.amount > 0)
            .then_some(Inbound {
                qty: d.amount,
                capacity: 2,
                start: d.tick,
            })
    }
    fn plan_project(&self, g: &Game, work: Work) -> Option<Plan> {
        if !matches!(self.event, 9 | 10)
            || !self.waiting
            || self.auto
            || g.speed != 0
            || self.recovery.is_some()
            || self.storm_log.as_ref()?.result.is_none()
            || self.mail_run().is_some()
            || self.distress().is_some()
            || self.field().is_some()
            || self.watch().is_some()
        {
            return None;
        }
        let route = self.ports[0].route;
        let p = &self.ports[1];
        let votes = std::array::from_fn(|i| {
            let a = &g.agents[i];
            if !Mind::allowed_goals(&a.persona).contains(&"助人") {
                return None;
            }
            let urgent = p.patients >= 2 || !p.clinic && p.patients > 0;
            let favor_care = match i {
                0 => urgent && (route || a.mind.nature == "仁慈" || self.people[0].trust[1] >= 6),
                1 => urgent || !p.clinic || a.mind.nature == "仁慈",
                _ => route && urgent && (self.people[2].trust[1] >= 6 || a.mind.nature == "仁慈"),
            };
            Some(if favor_care { Work::Rounds } else { Work::Pier })
        });
        Some(Plan {
            event: self.event,
            tick: g.tick,
            work,
            cost: work.cost(),
            ready: g.tick + work.duration(),
            route,
            waiting: p.patients,
            stock: p.stock[2],
            clinic: p.clinic,
            votes,
        })
    }
    pub fn recovery_offers(&self, g: &Game) -> Option<Value> {
        let plans = [
            self.plan_project(g, Work::Pier)?,
            self.plan_project(g, Work::Rounds)?,
        ];
        Some(json!(plans.map(
            |p| json!({"enabled":self.ledger.enough(&p.cost),"plan":p})
        )))
    }
    pub fn start_recovery(&mut self, g: &Game, plan: Plan) -> bool {
        if self.plan_project(g, plan.work).as_ref() != Some(&plan)
            || !self.ledger.enough(&plan.cost)
        {
            return false;
        }
        self.ledger.pay(&plan.cost);
        self.recovery = Some(Project {
            plan,
            opening: None,
            days: Vec::new(),
        });
        true
    }
    pub fn open_recovery(&mut self, t: u64) {
        let Some(job) = &mut self.recovery else {
            return;
        };
        if job.opening.is_none() && t >= job.plan.ready {
            job.opening = Some(Opening {
                route: self.ports[0].route,
                queue: self.ports[1].patients,
            });
            match job.plan.work {
                Work::Pier => self.ports[0].route = true,
                Work::Rounds => {
                    let p = &mut self.ports[1];
                    if p.treat(1) > 0 {
                        p.spent[2] += 1
                    } else {
                        p.stock[2] += 1
                    }
                }
            }
        }
        if job.plan.work == Work::Rounds {
            if let Some(d) = job
                .days
                .last_mut()
                .filter(|d| d.arrival.is_none() && d.eta == t)
            {
                settle(&mut self.ports[d.to], d);
            }
        }
    }
    pub fn recovery_shift(&mut self, g: &Game) {
        let t = g.tick;
        let Some(job) = &self.recovery else {
            return;
        };
        if job.opening.is_none()
            || job.days.len() >= 3
            || t != job.first() + 360 * job.days.len() as u64
        {
            return;
        }
        let cash = self.ports[0].cash;
        let stock = self.ports[1].stock[2];
        // The mobile team runs after the daily clinics. If queues are empty
        // they may leave a small reserve at a port below six herbs.
        let from = 1;
        let mut to = 1;
        let forecast = |k: usize| {
            let p = &self.ports[k];
            self.ferry_inbound(k).map_or((p.stock[2], p.patients), |f| {
                f.forecast(p.stock[2], p.patients)
            })
        };
        if job.plan.work == Work::Rounds && stock > 8 && forecast(1).1 == 0 {
            to = (0..5)
                .filter(|&k| {
                    let (s, q) = forecast(k);
                    q > 0 || s < 6
                })
                .max_by_key(|&k| {
                    let (s, q) = forecast(k);
                    (q, std::cmp::Reverse(s), std::cmp::Reverse(k))
                })
                .unwrap_or(1);
        }
        let queue = self.ports[to].patients;
        let target_stock = self.ports[to].stock[2];
        let ferry = if job.plan.work == Work::Rounds {
            self.ferry_inbound(to)
        } else {
            None
        };
        let (s, q) = ferry.map_or((target_stock, queue), |f| f.forecast(target_stock, queue));
        let amount = Project::benefit(job.plan.work, cash, q, stock, s);
        let job = self.recovery.as_mut().unwrap();
        let mut d = Day {
            charter: None,
            ferry,
            tick: t,
            cash,
            queue,
            stock,
            target_stock,
            amount,
            from,
            to,
            eta: t + travel(g, from, to),
            arrival: None,
        };
        match job.plan.work {
            Work::Pier => self.ports[0].cash += amount,
            Work::Rounds => {
                self.ports[1].stock[2] -= amount;
                if d.eta == t {
                    settle(&mut self.ports[to], &mut d)
                }
            }
        }
        job.days.push(d);
    }
    pub fn recovery_stamp(&self) -> Option<(u64, bool, usize)> {
        self.recovery.as_ref().map(|r| {
            (
                r.plan.tick,
                r.opening.is_some(),
                r.days.len() * 4
                    + usize::from(r.days.last().is_some_and(|d| d.arrival.is_some()))
                    + 2 * usize::from(r.days.last().is_some_and(|d| d.charter.is_some())),
            )
        })
    }
    pub fn recovery_memory(&self, i: usize) -> String {
        let Some(r) = &self.recovery else {
            return String::new();
        };
        let own = r.plan.votes[i].map_or("未表态", Work::title);
        let mut text = format!("灾后我的建议：{own}。队伍选择{}。", r.plan.work.title());
        if r.opening.is_some() {
            let sum: u32 = r
                .days
                .iter()
                .map(|d| {
                    if r.plan.work == Work::Pier {
                        d.amount
                    } else {
                        d.arrival.unwrap_or(0).min(d.amount)
                    }
                })
                .sum();
            let result = if r.plan.work == Work::Pier {
                format!("商埠补款{sum}金")
            } else {
                let stored: u32 = r
                    .days
                    .iter()
                    .filter_map(|d| d.arrival.map(|n| d.amount.saturating_sub(n)))
                    .sum();
                let fees: u32 = r
                    .days
                    .iter()
                    .filter_map(|d| d.charter.as_ref().map(|c| c.fee))
                    .sum();
                let mut note = format!("巡诊额外救治{sum}人，入库{stored}株");
                if fees > 0 {
                    note.push_str(&format!("，快艇共花费{fees}金"));
                }
                note
            };
            text.push_str(&format!("已完工，{result}。"));
        }
        text
    }
}

fn travel(g: &Game, from: usize, to: usize) -> u64 {
    if from == to {
        return 0;
    }
    stages(g, from, to).sum()
}
fn stages(g: &Game, from: usize, to: usize) -> impl Iterator<Item = u64> + '_ {
    let village = |k: usize| g.map.landmark(k as u8 + 1, "village").pos;
    g.map
        .path(village(from), village(to))
        .into_iter()
        .rev()
        .map(|p| if g.map.tiles[p] < 2 { 2 } else { 1 })
}
fn settle(port: &mut crate::voyage::Port, d: &mut Day) {
    d.arrival = Some(port.patients);
    let used = port.treat(d.amount);
    port.spent[2] += u64::from(used);
    port.stock[2] += d.amount - used;
}

#[cfg(test)]
#[path = "../tests/internal/recovery.rs"]
mod tests;
