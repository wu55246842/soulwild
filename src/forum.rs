//! Players can fund one of two competing proposals after landfall.
//! Settlement reads the live port every dawn. No queue, no implicit payment.
use super::*;
use crate::voyage::Cargo;
const COUNT: usize = 24;
const HISTORY: usize = 16;
const SPAN: u32 = 3;
// Budget, opening shift, following two shifts. Effects refer to LIMIT below.
const PLANS: [[[u32; 3]; 2]; COUNT] = [
    [[4, 12, 1], [3, 6, 5]],   // flood
    [[5, 13, 1], [4, 2, 6]],   // wildfire
    [[4, 14, 0], [3, 6, 0]],   // red tide
    [[6, 0, 5], [3, 8, 2]],    // frost
    [[6, 10, 6], [4, 3, 5]],   // blockade
    [[3, 15, 1], [5, 0, 2]],   // low food
    [[4, 1, 13], [3, 16, 3]],  // timber
    [[4, 2, 17], [6, 6, 8]],   // herbs
    [[3, 3, 1], [6, 7, 3]],    // ore
    [[4, 6, 2], [5, 5, 6]],    // clinic
    [[3, 5, 0], [4, 18, 5]],   // prosperity
    [[5, 16, 1], [4, 19, 0]],  // merchants
    [[3, 11, 16], [6, 3, 11]], // apprentices
    [[5, 8, 9], [3, 7, 8]],    // wounded
    [[4, 9, 0], [5, 20, 9]],   // rest
    [[4, 7, 9], [5, 1, 7]],    // expedition
    [[3, 10, 18], [5, 4, 10]], // dispute
    [[6, 18, 10], [4, 19, 4]], // peace
    [[3, 17, 11], [5, 0, 17]], // school
    [[4, 20, 11], [3, 18, 2]], // feud
    [[4, 19, 16], [5, 13, 3]], // clogged shipping
    [[5, 14, 15], [3, 0, 19]], // fishing
    [[6, 15, 17], [3, 11, 5]], // population
    [[4, 4, 20], [6, 16, 10]], // festival
];
// Port stock, trust, prosperity, treatments, scouting, hp, energy,
// standing, skill, route, trees, fish, fruit, intermediates, herbs,
// mediation, navigation time, crew bonds.
const LIMIT: [u32; 21] = [
    5, 4, 3, 2, 3, 5, 3, 1, 15, 18, 1, 2, 1, 18, 10, 12, 1, 20, 2, 30, 2,
];
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Motion {
    id: u32,
    n: usize,
    k: usize,
    day: u32,
    vote: Option<(usize, u32)>,
    gains: Vec<u32>,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub(super) struct Forum {
    serial: u32,
    offered: [u32; COUNT],
    funded: [u32; 2],
    spent: u32,
    open: Option<Motion>,
    log: Vec<Motion>,
}
impl Motion {
    fn end(&self) -> u32 {
        self.vote.map_or(self.day, |x| x.1) + SPAN
    }
    fn valid(&self, d: u32, active: bool) -> bool {
        if self.k >= 5
            || self.n >= COUNT
            || self.day == 0
            || self.day > d
            || self.id == 0
            || self
                .vote
                .is_some_and(|(a, t)| a >= 2 || t < self.day || t >= self.day + SPAN || t > d)
        {
            return false;
        }
        if active != (self.end() > d) {
            return false;
        }
        let Some((a, t)) = self.vote else {
            return self.gains.is_empty();
        };
        let plan = PLANS[self.n][a];
        self.gains.len() == (d - t).min(SPAN) as usize
            && self
                .gains
                .iter()
                .enumerate()
                .all(|(i, &gain)| gain <= LIMIT[plan[1 + usize::from(i > 0)] as usize])
    }
}
impl Forum {
    pub(super) fn empty(&self) -> bool {
        self.serial == 0
    }
    fn finish(&mut self) {
        if self.log.len() == HISTORY {
            self.log.remove(0);
        }
        self.log.push(self.open.take().unwrap());
    }
    pub(super) fn valid(&self, d: u32, schema: u32) -> bool {
        if d > 10_000_000
            || (schema < 34 && !self.empty())
            || self.serial > (d + SPAN) / (SPAN + 1)
            || self.offered.iter().map(|&x| u64::from(x)).sum::<u64>() != u64::from(self.serial)
            || self.serial < u32::from(self.open.is_some())
            || self.log.len()
                != (self.serial as usize - usize::from(self.open.is_some())).min(HISTORY)
        {
            return false;
        }
        let paid = self.funded.iter().map(|&x| u64::from(x)).sum::<u64>();
        if paid > u64::from(self.serial) || !(paid * 3..=paid * 6).contains(&u64::from(self.spent))
        {
            return false;
        }
        let mut last = 0;
        let mut counts = self.offered;
        let mut routes = self.funded;
        let mut balance = self.spent;
        let unseen = self.serial - self.log.len() as u32 - u32::from(self.open.is_some());
        for (i, m) in self.log.iter().chain(&self.open).enumerate() {
            if !m.valid(d, i == self.log.len())
                || m.id != unseen + i as u32 + 1
                || m.day <= last
                || counts[m.n] == 0
            {
                return false;
            }
            counts[m.n] -= 1;
            last = m.end();
            if let Some((a, _)) = m.vote {
                let cost = PLANS[m.n][a][0];
                if routes[a] == 0 || balance < cost {
                    return false;
                }
                routes[a] -= 1;
                balance -= cost;
            }
        }
        let old = routes[0] + routes[1];
        old <= unseen && (3 * old..=6 * old).contains(&balance)
    }
    pub(super) fn vote(
        &mut self,
        d: u32,
        id: u32,
        choice: usize,
        ports: &mut [Port; 5],
        cash: &mut Cargo,
    ) -> bool {
        let Some(m) = self.open.as_mut() else {
            return false;
        };
        if m.id != id || choice >= 2 || m.vote.is_some() || d < m.day || d >= m.day + SPAN {
            return false;
        }
        let price = PLANS[m.n][choice][0];
        if cash.gold < price || ports[m.k].cash >= 1_000_000 - price {
            return false;
        }
        cash.gold -= price;
        ports[m.k].cash += price;
        self.spent += price;
        self.funded[choice] += 1;
        m.vote = Some((choice, d));
        true
    }
}
impl Society {
    pub(in crate::living::village) fn proposal(&self) -> Option<serde_json::Value> {
        if self.forum.empty() {
            return None;
        }
        Some(serde_json::json!({"plans":PLANS,"limit":LIMIT}))
    }
    fn forum_topic(
        &self,
        n: usize,
        k: usize,
        c: &Villages,
        t: &Town,
        p: &Port,
        time: u64,
        h: &ecology::Habitat,
    ) -> bool {
        let local = |a: &Tie| c.residents[a.a].home == k || c.residents[a.b].home == k;
        match n {
            0..=3 => h.today(time).is_some_and(|x| x.0 == n) && (n != 0 || !p.route),
            4 => self.era.blockaded(k),
            5 => p.stock[0] <= (2 * (1 + t.residents / 8)).max(18),
            6 => p.stock[1] < 10,
            // A week of daily doses for the local population, two
            // per patient and the emergency stock kept by the dispensary.
            7 => {
                p.stock[2]
                    < 12 + 7 * (u32::from(t.residents >= 12) + t.residents / 36)
                        + p.patients.min(10) * 2
            }
            8 => p.stock[3] < 7,
            9 => p.patients >= 2,
            10 => t.health < 88,
            11 => p.cash < 23 && p.route,
            12 => c.residents.iter().any(|r| {
                r.home == k && !r.dead && r.age < 30 && r.child.is_none() && r.experience < 10
            }),
            13 => self.heroes.iter().any(|a| a.home == k && a.agent.hp < 80),
            14 => self
                .heroes
                .iter()
                .any(|a| a.home == k && a.agent.energy < 60),
            15 => self.era.quest.cleared[k] > 0 && self.era.quest.scouting[k] < 2,
            16 => self
                .era
                .relations
                .iter()
                .any(|r| r.zone == k && r.standing < 0 && r.war == 0),
            17 => self
                .era
                .relations
                .iter()
                .any(|r| r.zone == k && r.truce > 0),
            18 => c
                .residents
                .iter()
                .any(|r| r.home == k && r.child.is_some() && !r.dead),
            19 => self
                .ties
                .iter()
                .any(|a| local(a) && a.trust.iter().any(|&v| v < 0)),
            20 => self.fleet.iter().any(|f| f.from == k && f.eta > time + 30),
            21 => crate::climate::at(time).index == 1 && p.route,
            22 => t.residents >= 60,
            _ => self.offices[k].town && p.stock[0] >= 18,
        }
    }
    fn enact(
        &mut self,
        e: usize,
        k: usize,
        c: &mut Villages,
        t: &mut Town,
        p: &mut Port,
        h: &mut ecology::Habitat,
        time: u64,
    ) -> u32 {
        let cap = LIMIT[e];
        match e {
            0..=3 => {
                let gain = cap.min(999999u32.saturating_sub(p.stock[e]));
                p.stock[e] += gain;
                gain
            }
            4 => {
                let before = p.trust;
                p.goodwill(cap as i32);
                p.trust.abs_diff(before)
            }
            5 => {
                let gain = (cap as i32).min(100 - t.health);
                t.health += gain;
                gain as u32
            }
            6 => p.treat(cap),
            7 => {
                let s = &mut self.era.quest.scouting[k];
                let gain = cap.min(3u32.saturating_sub(*s));
                *s += gain;
                gain
            }
            8 | 9 => {
                let q = &self.era.quest;
                let Some(x) = self
                    .heroes
                    .iter_mut()
                    .enumerate()
                    .filter(|(i, a)| a.home == k && !q.on_team(*i))
                    .map(|(_, a)| {
                        if e == 8 {
                            &mut a.agent.hp
                        } else {
                            &mut a.agent.energy
                        }
                    })
                    .min_by_key(|x| **x)
                else {
                    return 0;
                };
                let gain = (cap as i32).min(100 - *x);
                *x += gain;
                gain as u32
            }
            10 => {
                let Some(r) = self
                    .era
                    .relations
                    .iter_mut()
                    .filter(|r| r.zone == k)
                    .min_by_key(|r| r.standing)
                else {
                    return 0;
                };
                let gain = (8 - r.standing).min(cap as i32);
                r.standing += gain;
                r.allied = r.standing >= 4;
                gain as u32
            }
            11 => {
                let Some(r) = c
                    .residents
                    .iter_mut()
                    .filter(|r| {
                        r.home == k
                            && !r.dead
                            && r.age < 64
                            && r.child.is_none()
                            && r.experience < 10
                    })
                    .min_by_key(|r| r.experience)
                else {
                    return 0;
                };
                let gain = cap.min(10 - r.experience);
                r.experience += gain;
                gain
            }
            12 => {
                let gain = u32::from(!p.route && !self.era.blockaded(k));
                if gain > 0 {
                    p.route = true;
                    self.offices[k].closed_days = 0;
                }
                gain
            }
            13 | 14 | 15 | 17 => h.replant(match e {
                13 => 1,
                14 => 3,
                15 => 0,
                _ => 2,
            }),
            16 => {
                let o = &mut self.offices[k];
                if o.intermediate >= 8 {
                    return 0;
                }
                o.made += 1;
                o.intermediate += 1;
                1
            }
            18 => {
                let Some(a) = self
                    .ties
                    .iter_mut()
                    .filter(|a| c.residents[a.a].home == k || c.residents[a.b].home == k)
                    .min_by_key(|a| a.trust[0].min(a.trust[1]))
                else {
                    return 0;
                };
                let v = a.trust.iter_mut().min().unwrap();
                if *v >= 0 {
                    return 0;
                }
                let gain = cap.min(v.unsigned_abs() as u32);
                *v += gain as i16;
                gain
            }
            19 => {
                if !p.route || self.era.blockaded(k) {
                    return 0;
                }
                let Some(f) = self
                    .fleet
                    .iter_mut()
                    .filter(|f| f.from == k && f.eta > time + u64::from(cap))
                    .max_by_key(|f| f.eta)
                else {
                    return 0;
                };
                f.eta -= u64::from(cap);
                cap
            }
            _ => {
                let q = &self.era.quest;
                let Some((i, j)) = (0..self.heroes.len())
                    .flat_map(|i| (0..self.heroes.len()).map(move |j| (i, j)))
                    .filter(|&(i, j)| {
                        i != j && self.heroes[i].home == k && !q.on_team(i) && !q.on_team(j)
                    })
                    .min_by_key(|&(i, j)| self.heroes[i].bonds[j + 3])
                else {
                    return 0;
                };
                let v = &mut self.heroes[i].bonds[j + 3];
                let gain = (12 - *v).clamp(0, cap as i16);
                *v += gain;
                gain as u32
            }
        }
    }
    pub(super) fn forum_dawn(
        &mut self,
        seed: u32,
        time: u64,
        epilogue: bool,
        c: &mut Villages,
        towns: &mut [Town; 5],
        ports: &mut [Port; 5],
        habitats: &mut [ecology::Habitat; 5],
    ) {
        let d = self.era.day;
        if let Some(m) = &self.forum.open {
            let finish = d == m.end();
            if let Some((a, start)) = m.vote {
                if d > start && d <= m.end() && m.gains.len() as u32 == d - start - 1 {
                    let k = m.k;
                    let e = PLANS[m.n][a][1 + usize::from(d > start + 1)] as usize;
                    let gain = self.enact(
                        e,
                        k,
                        c,
                        &mut towns[k],
                        &mut ports[k],
                        &mut habitats[k],
                        time,
                    );
                    towns[k].quote(&mut ports[k]);
                    self.forum.open.as_mut().unwrap().gains.push(gain);
                }
            }
            if finish {
                self.forum.finish()
            }
            return;
        }
        // Vary the recess so an unanswered vote cannot lock the agenda to two seasons.
        if !epilogue
            || d == 0
            || self
                .forum
                .log
                .last()
                .is_some_and(|m| d <= m.end() + hash(seed ^ m.id.wrapping_mul(71)) % 3)
        {
            return;
        }
        let salt = hash(seed ^ d.wrapping_mul(919));
        let Some((n, k)) = (0..COUNT)
            .flat_map(|n| (0..5).map(move |k| (n, k)))
            .filter(|&(n, k)| self.forum_topic(n, k, c, &towns[k], &ports[k], time, &habitats[k]))
            .min_by_key(|&(n, k)| {
                (
                    self.forum.log.iter().rev().take(4).any(|m| m.n == n),
                    self.forum.offered[n],
                    n > 4,
                    hash(salt ^ n as u32),
                    hash(salt.rotate_left(9) ^ k as u32),
                )
            })
        else {
            return;
        };
        self.forum.offered[n] += 1;
        self.forum.serial += 1;
        self.forum.open = Some(Motion {
            id: self.forum.serial,
            n,
            k,
            day: d,
            vote: None,
            gains: vec![],
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::world;
    use super::*;
    #[test]
    fn public_hearing_costs_and_delivery() {
        let mut paths = std::collections::BTreeSet::new();
        for n in 0..COUNT {
            for a in 0..2 {
                let mut g = world(741);
                let v = g.voyage.as_mut().unwrap();
                let l = v.living.as_mut().unwrap();
                let c = l.villages.as_mut().unwrap();
                let mut s = c.society.take().unwrap();
                let p = &mut v.ports[0];
                p.patients = 8;
                p.route = false;
                l.towns[0].health = 45;
                let cash = p.cash;
                let [price, e, f] = PLANS[n][a];
                assert!(paths.insert((e, f)), "duplicate {n} {a}");
                let b = &mut s.forum;
                b.serial = 1;
                b.offered[n] = 1;
                b.open = Some(Motion {
                    id: 1,
                    n,
                    k: 0,
                    day: 14,
                    vote: None,
                    gains: vec![],
                });
                v.ledger.gold = price - 1;
                assert!(!b.vote(14, 1, a, &mut v.ports, &mut v.ledger));
                v.ledger.gold = price + 12;
                assert!(!b.vote(14, 2, a, &mut v.ports, &mut v.ledger));
                assert!(!b.vote(14, 1, 2, &mut v.ports, &mut v.ledger));
                assert!(!b.vote(17, 1, a, &mut v.ports, &mut v.ledger));
                assert!(b.vote(16, 1, a, &mut v.ports, &mut v.ledger));
                assert!(!b.vote(16, 1, a, &mut v.ports, &mut v.ledger));
                assert_eq!((v.ledger.gold, v.ports[0].cash), (12, cash + price));
                for d in 17..=19 {
                    s.era.day = d;
                    s.forum_dawn(
                        741,
                        u64::from(d) * DAY,
                        false,
                        c,
                        &mut l.towns,
                        &mut v.ports,
                        &mut l.habitats,
                    );
                    assert!(s.forum.valid(d, 34));
                    assert!(!s.forum.valid(d, 33));
                    s.forum = serde_json::from_value(json!(s.forum)).unwrap();
                }
                assert!(s.forum.open.is_none());
                assert_eq!(s.forum.log[0].gains.len(), 3);
                if n == 0 && a == 0 {
                    assert_eq!(s.forum.log[0].gains, [1, 4, 4]);
                    assert!(v.ports[0].route);
                }
                if n == 0 && a == 1 {
                    assert_eq!(s.forum.log[0].gains, [3, 5, 5]);
                    assert_eq!((v.ports[0].patients, l.towns[0].health), (5, 55));
                }
                s.forum.log[0].gains[1] = LIMIT[f as usize] + 1;
                assert!(!s.forum.valid(19, 34));
            }
        }
    }
}
