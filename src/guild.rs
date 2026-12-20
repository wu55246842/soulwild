//! Post-season guild. Voluntary daily subscriptions pay for work, never mint money.
use crate::{sim::Game, voyage::Voyage};
use serde::{Deserialize, Serialize};

pub const RESERVE: [u32; 6] = [90, 24, 12, 48, 48, 48];
const PROJECT: u64 = 240;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Dues {
    pub tick: u64,
    pub port: usize,
    pub amount: [u32; 6],
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Guild {
    pub focus: Option<usize>,
    pub revision: u32,
    pub days: u64,
    pub total: [u64; 6],
    pub funding: [u64; 5],
    pub recent: Vec<Dues>,
    pub first: Option<usize>,
}
impl Guild {
    pub fn valid(&self, v: &Voyage, t: u64) -> bool {
        if v.alerts.is_none() || self.revision > 10_000_000 || self.focus.is_some_and(|i| i >= 5) {
            return false;
        }
        if v.event != 25 {
            return self == &Self::default();
        }
        let Some(last) = v.history.last() else {
            return false;
        };
        if self.days > (t / 360).saturating_sub(last.tick / 360)
            || self.recent.len() != self.days.min(7) as usize
            || self
                .total
                .iter()
                .chain(&self.funding)
                .any(|&n| n > 1_000_000_000_000)
            || (self.revision == 0 && self != &Self::default())
            || (self.days == 0 && (self.total != [0; 6] || self.funding != [0; 5]))
            || self.first.is_some() != self.funding.iter().any(|n| *n >= PROJECT)
            || self
                .first
                .is_some_and(|k| k >= 5 || self.funding[k] < PROJECT)
            || self.funding.iter().sum::<u64>()
                != self.total[0] + self.total[3..].iter().sum::<u64>()
        {
            return false;
        }
        let mut total = [0u64; 6];
        let mut funding = [0u64; 5];
        let mut time = last.tick;
        let mut first = None;
        for r in &self.recent {
            if r.port >= 5 || r.tick <= time || r.tick > t || r.tick % 360 != 0 {
                return false;
            }
            time = r.tick;
            for (i, n) in r.amount.iter().enumerate() {
                total[i] += u64::from(*n);
                if i == 0 || i >= 3 {
                    funding[r.port] += u64::from(*n);
                }
            }
            if funding[r.port] >= PROJECT && first.is_none() {
                first = Some(r.port);
            }
        }
        if self.days <= 7 {
            return total == self.total && funding == self.funding && first == self.first;
        }
        total.iter().zip(self.total).all(|(a, b)| *a <= b)
            && funding.iter().zip(self.funding).all(|(a, b)| *a <= b)
    }
}
impl Voyage {
    pub fn subscribe(&mut self, tick: u64, day: u64, revision: u32, choice: usize) -> bool {
        let Some(h) = self.guild.as_mut() else {
            return false;
        };
        if self.event != 25
            || day != tick / 360
            || choice > 5
            || h.revision != revision
            || revision >= 10_000_000
        {
            return false;
        }
        let focus = (choice < 5).then_some(choice);
        if focus == h.focus {
            return false;
        }
        h.focus = focus;
        h.revision += 1;
        true
    }
    fn contributions(&self, g: &Game) -> [u32; 6] {
        let b = &self.ledger;
        let raw = [
            b.gold,
            b.food,
            b.herb,
            g.agents[0].bag.gold,
            g.agents[1].bag.gold,
            g.agents[2].bag.gold,
        ];
        std::array::from_fn(|i| {
            raw[i]
                .saturating_sub(RESERVE[i])
                .div_ceil(if i == 1 || i == 2 { 3 } else { 4 })
        })
    }
    pub fn guild_info(&self, g: &Game) -> Option<serde_json::Value> {
        self.guild.as_ref()?;
        self.ending?;
        Some(serde_json::json!({"reserve":RESERVE,"preview":self.contributions(g),"cost":PROJECT}))
    }
    pub fn settle_guild(&mut self, g: &mut Game) {
        let Some(port) = self.guild.as_ref().and_then(|h| h.focus) else {
            return;
        };
        if self.event != 25
            || g.tick % 360 != 0
            || self.history.last().map_or(true, |r| r.tick >= g.tick)
        {
            return;
        }
        let amount = self.contributions(g);
        let h = self.guild.as_mut().unwrap();
        if h.recent.last().is_some_and(|r| r.tick >= g.tick) {
            return;
        }
        self.ledger.gold -= amount[0];
        self.ledger.food -= amount[1];
        self.ledger.herb -= amount[2];
        for (a, n) in g.agents.iter_mut().zip(&amount[3..]) {
            a.bag.gold -= *n;
        }
        let prior = h.funding[port] / PROJECT;
        for (i, n) in amount.iter().enumerate() {
            h.total[i] += u64::from(*n);
            if i == 0 || i >= 3 {
                h.funding[port] += u64::from(*n);
            }
        }
        h.days += 1;
        if h.recent.len() == 7 {
            h.recent.remove(0);
        }
        h.recent.push(Dues {
            tick: g.tick,
            port,
            amount,
        });
        let p = &mut self.ports[port];
        // Field kitchen and dispensary consume their donations on the day.
        if amount[1] > 0 {
            p.goodwill(1);
        }
        if amount[2] > 0 {
            p.treat(amount[2]);
        }
        let rounds = h.funding[port] / PROJECT - prior;
        if rounds > 0 {
            h.first.get_or_insert(port);
            let bonus = rounds.min(100) as i32;
            p.goodwill(3 * bonus);
            match port {
                0 => {
                    p.route = true;
                    let tower = g
                        .map
                        .sites
                        .iter_mut()
                        .find(|s| s.island == 1 && s.kind == "tower")
                        .unwrap();
                    tower.ready = tower.ready.max(g.tick) + 360 * rounds;
                }
                1 => {
                    p.clinic = true;
                    p.treat(2 * bonus as u32);
                }
                2 => {
                    for a in &mut g.agents {
                        a.energy = (a.energy + 12 * bonus).min(100);
                    }
                }
                3 => {
                    for a in &mut g.agents {
                        a.hp = (a.hp + 8 * bonus).min(100);
                    }
                }
                _ => {
                    for p in &mut self.ports {
                        p.route = true;
                    }
                }
            }
        }
    }
}
