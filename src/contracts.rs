//! Optional harbor work. An order owns its cargo until delivery or return.
use crate::{sim::Game, voyage::Voyage, world::Map};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Delivery {
    #[serde(default)]
    pub deposit: u32,
    pub serial: u32,
    pub island: usize,
    pub agent: usize,
    pub origin: u64,
    pub due: u64,
    pub reward: u32,
    pub delivered: Option<u64>,
    pub canceled: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Contracts {
    pub serial: u32,
    pub current: Option<Delivery>,
    pub next: [u64; 5],
    pub past: Vec<Delivery>,
    pub completed: [u32; 5],
}
impl Contracts {
    pub fn valid(&self, t: u64) -> bool {
        self.serial < 1_000_000
            && self.past.len() <= 16
            && self.current.iter().chain(&self.past).all(|d| {
                d.island < 5
                    && d.agent < 3
                    && d.origin <= t
                    && d.due > d.origin
                    && d.reward < 100
                    && matches!(d.deposit, 0 | 4)
            })
    }
    fn remember(&mut self, d: Delivery) {
        self.past.insert(0, d);
        self.past.truncate(16);
    }
    pub fn locked(&self, i: usize) -> bool {
        self.current.as_ref().is_some_and(|d| d.agent == i)
    }
}
impl Voyage {
    pub fn busy(&self, i: usize) -> bool {
        self.mail_run().is_some_and(|m| m.agent == i)
            || self.at_sea(i)
            || self.distress().is_some_and(|r| r.involved(i))
            || self.contracts.locked(i)
            || self.field().is_some_and(|m| m.agent == Some(i))
    }
    pub fn offers(&self, g: &Game) -> Vec<serde_json::Value> {
        let hour = (g.tick / 15 + 7) % 24;
        (0..5).map(|k|{
            let emergency=k==1&&self.ports[k].patients>=3;
            let open=emergency||match k{0=>(5..20).contains(&hour),1=>(6..18).contains(&hour),2=>(7..17).contains(&hour),
                3=>(6..19).contains(&hour)&&!g.storm(),_=>!(6..17).contains(&hour)};
            let shelter=self.harbors.is_some()&&k==3&&g.storm();
            let open=open&&!shelter;
            let available=open&&self.contracts.next[k]<=g.tick&&self.contracts.current.is_none()&&!matches!(self.event,6..=8|17|23);
            serde_json::json!({"open":open,"available":available,"next":self.contracts.next[k],
                "deposit":(0..3).map(|i|self.collateral(k,i)).collect::<Vec<_>>(),"reward":self.reward(k),"emergency":emergency,"position":g.map.landmark(k as u8+1,"village").pos})
        }).collect()
    }
    fn reward(&self, k: usize) -> u32 {
        [6, 12, 8, 14, 16][k]
            + u32::from(!self.ports[k].route) * 3
            + u32::from(self.legacy.as_ref().is_some_and(|l| l.ending == 1)) * 3
    }
    fn cargo_qty(&mut self, k: usize) -> (&mut u32, u32) {
        match k {
            0 => (&mut self.ledger.food, 2),
            1 => (&mut self.ledger.herb, 2),
            2 => (&mut self.ledger.wood, 1),
            3 => (&mut self.ledger.ore, 1),
            _ => (&mut self.ledger.herb, 1),
        }
    }
    pub fn dispatch(&mut self, g: &mut Game, serial: u32, k: usize, i: usize) -> bool {
        if i >= 3
            || k >= 5
            || self.contracts.serial != serial
            || self.busy(i)
            || !self.offers(g)[k]["available"].as_bool().unwrap_or(false)
        {
            return false;
        }
        let a = &mut g.agents[i];
        if a.hp < 30 {
            return false;
        }
        let deposit = self.collateral(k, i);
        if self.ledger.gold < deposit {
            return false;
        }
        let (qty, cost) = self.cargo_qty(k);
        if *qty < cost {
            return false;
        }
        *qty -= cost;
        self.ledger.gold -= deposit;
        a.cancel();
        let site = g.map.landmark(k as u8 + 1, "village");
        a.dest = g.map.sites.iter().position(|s| s.id == site.id);
        a.path = g.map.path(a.pos, site.pos);
        a.reason = format!("护送物资 · {}", site.name);
        a.revision += 1;
        let time = 35 + (a.path.len() as u64) * (3 - u64::from(self.difficulty == 2));
        self.contracts.serial += 1;
        self.contracts.current = Some(Delivery {
            deposit,
            serial: self.contracts.serial,
            island: k,
            agent: i,
            origin: g.tick,
            due: g.tick + time,
            reward: self.reward(k),
            delivered: None,
            canceled: false,
        });
        true
    }
    pub fn recall_delivery(&mut self, g: &mut Game, serial: u32) -> bool {
        if self.contracts.serial != serial {
            return false;
        }
        let Some(mut delivery) = self.contracts.current.take() else {
            return false;
        };
        let (stock, cost) = self.cargo_qty(delivery.island);
        *stock += cost;
        self.ledger.gold += delivery.deposit;
        let a = &mut g.agents[delivery.agent];
        a.cancel();
        a.revision += 1;
        delivery.canceled = true;
        self.contracts.remember(delivery);
        true
    }
    pub fn courier(&mut self, g: &mut Game, storm: bool) {
        let Some(d) = self.contracts.current.as_ref() else {
            return;
        };
        let a = &mut g.agents[d.agent];
        if a.tired > 0 {
            a.tired -= 1;
            return;
        }
        if let Some(p) = a.path.pop() {
            a.pos = p;
            a.energy = (a.energy - 1).max(0);
            if g.map.tiles[p] < 2 {
                a.tired = Self::sea_delay(
                    &g.map,
                    d.island,
                    g.tick,
                    storm && !self.pilot(d.island, g.tick),
                    self.passage(d.island, g.tick),
                );
                if self.people[d.agent].xp >= 9 {
                    a.tired = a.tired.saturating_sub(1);
                }
            }
            if a.energy == 0 {
                a.energy = 45;
                a.tired += 10;
            }
            return;
        }
        let mut d = self.contracts.current.take().unwrap();
        let k = d.island;
        d.delivered = Some(g.tick);
        self.check_message(d.agent,k,g.tick);
        d.reward = if g.tick > d.due {
            d.reward / 2
        } else {
            d.reward
        };
        let p = &mut self.ports[k];
        p.goodwill(5);
        match k {
            0 => {
                p.stock[0] += 2;
                p.route = true;
            }
            1 => {
                p.treat(2);
                p.spent[2] += 2;
            }
            2 => {
                p.stock[3] += 2;
                p.spent[1] += 1;
            }
            3 => {
                self.people[d.agent].armor = (self.people[d.agent].armor + 1).min(12);
                p.spent[3] += 1;
            }
            _ => {
                self.people[d.agent].lamp = (self.people[d.agent].lamp + 1).min(12);
                p.spent[2] += 1;
            }
        }
        self.ledger.gold += d.reward + d.deposit;
        self.people[d.agent].xp = self.people[d.agent].xp.saturating_add(1).min(50000);
        a.bag.renown += 3;
        a.reason = format!("交付物资 · {} 金", d.reward);
        a.note(g.tick, a.reason.clone());
        a.decisions += 1;
        a.revision += 1;
        a.dest = None;
        self.contracts.next[k] = g.tick + 360;
        self.contracts.completed[k] += 1;
        if let Some(h) = &mut self.harbors {
            h.introduce(k, d.agent, g.tick);
        }
        self.observe_herbs(d.agent, a, k, g.tick, 0);
        self.record_arrival(&d);
        self.contracts.remember(d);
    }
    pub fn sea_delay(map: &Map, k: usize, t: u64, storm: bool, detour: bool) -> u32 {
        u32::from(storm)
            + u32::from(detour)
            + u32::from(map.landmark(k as u8 + 1, "tower").ready <= t)
    }
}
