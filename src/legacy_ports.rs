//! Five public works, one per port. The ending sponsors one design. Each
//! site operates on local stores. Only a proven site can be handed down.
use super::*;
use crate::climate::DAY;
// Local wood, ore, shared gold, working dawns. Extra cost for a different design.
const PLANS: [[u32; 4]; 3] = [[4, 2, 2, 2], [3, 1, 3, 3], [2, 3, 2, 3]];
const EXTRA: u32 = 2;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Station {
    kind: usize,
    started: u64,
    inherited: bool,
    work: u32,
    opened: Option<u64>,
    paid: [u32; 3],
    uses: u64,
    last: Option<u64>,
    amount: u64,
    health: u64,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub(super) struct Network {
    sites: [Option<Station>; 5],
    revision: u32,
    heir: Option<usize>,
}

impl Station {
    fn price(kind: usize, ending: u8) -> [u32; 3] {
        let [wood, ore, gold, _] = PLANS[kind];
        [
            wood,
            ore,
            gold + if kind == ending as usize { 0 } else { EXTRA },
        ]
    }
    fn ready(&self, kind: usize) -> bool {
        self.kind == kind && self.opened.is_some()
    }
    fn use_once(&mut self, t: u64, n: u32) {
        self.last = Some(t);
        self.uses += 1;
        self.amount += u64::from(n)
    }
    fn valid(&self, v: &Voyage, g: &Game) -> bool {
        if self.kind >= 3 || self.started > g.tick {
            return false;
        }
        let cap = PLANS[self.kind][3];
        if self.inherited {
            if v.legacy.is_none()
                || self.paid != [0; 3]
                || self.started != 0
                || self.opened != Some(0)
                || self.work != cap
            {
                return false;
            }
        } else {
            let Some(e) = v.ending else { return false };
            if self.paid != Self::price(self.kind, e)
                || !v.history.last().is_some_and(|x| x.tick <= self.started)
                || self.work > cap
                || (self.opened.is_some() != (self.work == cap))
                || self.opened.is_some_and(|t| t % DAY != 0 || t > g.tick)
                || (self.opened.unwrap_or(g.tick) / DAY).saturating_sub(self.started / DAY)
                    < u64::from(self.work)
            {
                return false;
            }
        }
        if let Some(t) = self.last {
            let Some(open) = self.opened else {
                return false;
            };
            if t <= open || t > g.tick || self.uses == 0 {
                return false;
            }
            let max = if self.kind == 0 {
                3u64.saturating_mul(t - open)
            } else {
                if t % DAY != 0 {
                    return false;
                }
                (t - open) / DAY
            };
            self.uses <= max
                && if self.kind == 1 {
                    self.health <= self.uses.saturating_mul(4)
                        && self.amount <= self.uses.saturating_mul(2)
                        && self.health.saturating_add(self.amount) >= self.uses
                } else {
                    self.health == 0 && self.amount == self.uses
                }
        } else {
            self.uses == 0 && self.amount == 0 && self.health == 0
        }
    }
}
impl Network {
    pub(super) fn empty(&self) -> bool {
        self.sites.iter().all(Option::is_none) && self.heir.is_none() && self.revision == 0
    }
    pub(super) fn valid(&self, v: &Voyage, g: &Game) -> bool {
        if self.empty() {
            return true;
        }
        let sites = self.sites.iter().flatten();
        let built = sites.clone().filter(|s| !s.inherited).count() as u32;
        let carried = sites.clone().filter(|s| s.inherited).count();
        g.schema >= 47
            && v.has_island_council()
            && carried <= 1
            && built + carried as u32 > 0
            && sites.clone().all(|x| x.valid(v, g))
            && sites.clone().filter(|x| !x.inherited).all(|x| {
                sites
                    .clone()
                    .filter(|y| !y.inherited && !std::ptr::eq(x, *y))
                    .all(|y| {
                        y.opened.is_some_and(|t| t <= x.started)
                            || x.opened.is_some_and(|t| t <= y.started)
                    })
            })
            && sites.clone().filter(|x| x.opened.is_none()).count() <= 1
            && self.revision >= built
            && self.revision <= 1_000_000
            && if let Some(i) = self.heir {
                v.ending.is_some() && self.revision > built && self.qualifies(i)
            } else {
                self.revision == built
            }
    }
    fn qualifies(&self, k: usize) -> bool {
        self.sites
            .iter()
            .flatten()
            .filter(|x| x.opened.is_some())
            .count()
            >= 3
            && self
                .sites
                .get(k)
                .and_then(Option::as_ref)
                .is_some_and(|x| x.uses > 0)
    }
    pub(super) fn inherit(&mut self, old: &Self) {
        if let Some(k) = old.heir {
            let kind = old.sites[k].as_ref().unwrap().kind;
            self.sites[k] = Some(Station {
                kind,
                started: 0,
                inherited: true,
                work: PLANS[kind][3],
                opened: Some(0),
                paid: [0; 3],
                uses: 0,
                last: None,
                amount: 0,
                health: 0,
            });
        }
    }
    pub(super) fn plans() -> serde_json::Value {
        serde_json::json!({"costs":PLANS,"extra":EXTRA})
    }
    // A convoy heading for a lit port avoids one wait step per sea tile.
    pub(super) fn light(&mut self, k: usize, t: u64) -> bool {
        let Some(site) = self.sites[k].as_mut().filter(|x| x.ready(0)) else {
            return false;
        };
        site.use_once(t, 1);
        true
    }
}
impl Living {
    pub(super) fn station_dawn(&mut self, v: &mut Voyage, t: u64) {
        for (k, site) in self.network.sites.iter_mut().enumerate() {
            let Some(x) = site else { continue };
            let p = &mut v.ports[k];
            if !p.route {
                continue;
            }
            if x.opened.is_none() {
                x.work += 1;
                if x.work == PLANS[x.kind][3] {
                    x.opened = Some(t);
                    p.goodwill(3)
                }
                continue;
            }
            if x.kind == 1 && p.stock[2] > 6 {
                // Help the most distressed reachable town. No medicine is spent when idle.
                let candidate = (0..5)
                    .filter(|&j| {
                        v.ports[j].route && (v.ports[j].patients > 0 || self.towns[j].health < 100)
                    })
                    .max_by_key(|&j| (v.ports[j].patients, 100 - self.towns[j].health, j == k));
                if let Some(j) = candidate {
                    v.ports[k].spent[2] += 1;
                    v.ports[k].stock[2] -= 1;
                    let town = &mut self.towns[j];
                    let gain = (100 - town.health).min(4);
                    town.health += gain;
                    let served = v.ports[j].treat(2);
                    x.use_once(t, served);
                    x.health += gain as u64;
                }
            } else if x.kind == 2
                && p.stock[0] > 18
                && self.villages.as_mut().is_some_and(|c| c.pack_scout(k))
            {
                p.stock[0] -= 1;
                p.spent[0] += 1;
                x.use_once(t, 1);
            }
        }
    }
}
impl Voyage {
    pub(super) fn station_order(&mut self, t: u64, k: usize, kind: usize, revision: u32) -> bool {
        let Some(ending) = self.ending else {
            return false;
        };
        if k >= 5 || kind > 3 || !self.may_settle() {
            return false;
        }
        let l = self.living.as_mut().unwrap();
        let b = &mut l.network;
        if revision != b.revision || revision >= 1_000_000 {
            return false;
        }
        if kind == 3 {
            if !b.qualifies(k) || b.heir == Some(k) {
                return false;
            }
            b.heir = Some(k)
        } else {
            if b.sites[k].is_some() || b.sites.iter().flatten().any(|x| x.opened.is_none()) {
                return false;
            }
            let [wood, ore, gold] = Station::price(kind, ending);
            let p = &mut self.ports[k];
            if !p.route || p.stock[1] < wood + 5 || p.stock[3] < ore + 4 || self.ledger.gold < gold
            {
                return false;
            }
            p.stock[1] -= wood;
            p.spent[1] += u64::from(wood);
            p.stock[3] -= ore;
            p.spent[3] += u64::from(ore);
            self.ledger.gold -= gold;
            l.towns[k].quote(p);
            b.sites[k] = Some(Station {
                kind,
                started: t,
                work: 0,
                inherited: false,
                opened: None,
                paid: [wood, ore, gold],
                uses: 0,
                last: None,
                amount: 0,
                health: 0,
            });
        }
        b.revision += 1;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::super::echoes::tests::story;
    use super::*;
    use crate::storage;
    fn reload(g: &Game) -> Game {
        storage::decode(&serde_json::to_vec(g).unwrap()).unwrap()
    }
    fn network(g: &Game) -> &Network {
        &g.voyage.as_ref().unwrap().living.as_ref().unwrap().network
    }
    fn station(g: &mut Game, port: usize, kind_id: usize, revision: u32) -> bool {
        let tick = g.tick;
        g.speed = 0;
        let mut v = g.voyage.take().unwrap();
        let ok = v.enterprise(
            g,
            Order::Station {
                tick,
                port,
                kind_id,
                revision,
            },
        );
        g.voyage = Some(v);
        ok
    }
    #[test]
    fn network_reserves_and_closures() {
        let mut g = story(0, 741);
        let mut v = g.voyage.take().unwrap();
        v.ledger.gold = 20;
        v.ports[0].stock[1] = 20;
        v.ports[0].stock[3] = 20;
        v.ports[0].route = false;
        assert!(!v.station_order(g.tick, 0, 1, 0));
        v.ports[0].route = true;
        v.ports[0].stock[1] = 7;
        assert!(!v.station_order(g.tick, 0, 1, 0));
        v.ports[0].stock[1] = 8;
        assert!(v.station_order(g.tick, 0, 1, 0));
        assert!(!v.station_order(g.tick, 1, 0, 1));
        let mut l = v.living.take().unwrap();
        let t = g.tick;
        v.ports[0].route = false;
        l.station_dawn(&mut v, t + DAY);
        assert_eq!(l.network.sites[0].as_ref().unwrap().work, 0);
        for n in 0..5 {
            v.ports[n].route = true;
            v.ports[n].patients = 0;
            l.towns[n].health = 100
        }
        v.ports[0].stock[2] = 7;
        for n in 2..=5 {
            l.station_dawn(&mut v, t + n * DAY)
        }
        assert_eq!(v.ports[0].stock[2], 7);
        v.ports[1].patients = 4;
        v.ports[2].patients = 8;
        v.ports[2].route = false;
        l.towns[1].health = 90;
        let before = v.ports[0].spent[2];
        for n in 6..=7 {
            l.station_dawn(&mut v, t + n * DAY)
        }
        assert_eq!(v.ports[0].stock[2], 6);
        assert_eq!(v.ports[0].spent[2], before + 1);
        assert_eq!(v.ports[1].patients, 2);
        assert_eq!(l.towns[1].health, 94);
        assert_eq!(v.ports[2].patients, 8);
        let x = l.network.sites[0].as_ref().unwrap();
        assert_eq!((x.uses, x.health, x.amount), (1, 4, 2));
    }
    #[test]
    fn network_actual_builds() {
        let long = std::env::var("SW_MATRIX").as_deref() == Ok("long");
        for (route, seed) in [(0, 741), (1, 19), (2, 49283)] {
            if !long && route != 0 {
                break;
            }
            let mut g = story(route, seed);
            let ending = g.voyage.as_ref().unwrap().ending.unwrap();
            let mut revision = 0;
            let mut days = 0;
            let mut rows = vec![];
            for step in 0..5 {
                let kind = (ending as usize + step) % 3;
                let built = loop {
                    let mut result = None;
                    for k in 0..5 {
                        let v = g.voyage.as_ref().unwrap();
                        let p = &v.ports[k];
                        let before = [p.stock[1], p.stock[3], v.ledger.gold];
                        if !station(&mut g, k, kind, revision) {
                            continue;
                        }
                        assert!(!station(&mut g, k, 3, revision + 1));
                        assert!(!station(&mut g, k, kind, revision));
                        let [w, o, gold] = Station::price(kind, ending);
                        let v = g.voyage.as_ref().unwrap();
                        let p = &v.ports[k];
                        assert_eq!(
                            [p.stock[1] + w, p.stock[3] + o, v.ledger.gold + gold],
                            before
                        );
                        result = Some(k);
                        rows.push(json!([k, kind, g.tick, before]));
                        revision += 1;
                        break;
                    }
                    if let Some(k) = result {
                        break k;
                    }
                    for _ in 0..DAY {
                        g.step()
                    }
                    days += 1;
                    assert!(
                        days <= 180,
                        "{seed} {step} {:?} gold {}",
                        rows,
                        g.voyage.as_ref().unwrap().ledger.gold
                    )
                };
                g = reload(&g);
                while network(&g).sites[built].as_ref().unwrap().opened.is_none() {
                    for _ in 0..DAY {
                        g.step()
                    }
                    days += 1;
                    assert!(days < 180);
                    g = reload(&g);
                }
            }
            for _ in 0..if long { 45 * DAY } else { 12 * DAY } {
                g.step()
            }
            g = reload(&g);
            let b = network(&g);
            let mut uses = [0; 3];
            for x in b.sites.iter().flatten() {
                uses[x.kind] += x.uses
            }
            println!(
                "NETWORK {}",
                json!({"seed":seed,"ending":ending,"orders":rows,"book":b,"uses":uses,"tick":g.tick})
            );
            let k = b
                .sites
                .iter()
                .position(|s| s.as_ref().is_some_and(|x| x.uses > 0))
                .unwrap();
            if long {
                assert!(uses.iter().all(|&n| n > 0), "{uses:?}")
            }
            assert!(station(&mut g, k, 3, revision));
            assert!(!station(&mut g, k, 3, revision));
            assert!(!station(&mut g, k, 3, revision + 1));
            let g = reload(&g);
            let mut bad = json!(g);
            bad["voyage"]["living"]["network"]["sites"][k]["paid"][1] = json!(99);
            assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
            let mut next = Game::new(743);
            next.schema = storage::LATEST;
            let v = g.voyage.as_ref().unwrap();
            let mut fresh = v.carry_over("next".into()).unwrap();
            fresh.living_legacy(v, &next);
            next.voyage = Some(fresh);
            let mut next = reload(&next);
            assert_eq!(network(&next).sites.iter().flatten().count(), 1);
            let h = network(&next).sites[k].as_ref().unwrap();
            assert!(h.inherited && h.paid == [0; 3] && h.uses == 0 && h.opened == Some(0));
            assert!(!station(&mut next, k, 3, 0));
            for _ in 0..3 * DAY {
                next.step()
            }
            reload(&next);
        }
    }
}
