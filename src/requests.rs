//! Time limited public work orders. Ring-fence eight gold at posting. Return any balance to the port.
use super::*;
const NEED: [(usize, u32); 12] = [
    (0, 4),
    (1, 3),
    (2, 2),
    (3, 2),
    (0, 5),
    (1, 2),
    (2, 3),
    (3, 1),
    (0, 3),
    (1, 4),
    (2, 1),
    (3, 3),
];
const TARGET: [u32; 12] = [3, 2, 1, 1, 2, 3, 1, 1, 1, 1, 2, 1];

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Call {
    serial: u32,
    kind: usize,
    port: usize,
    posted: u32,
    baseline: u32,
    accepted: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Requests {
    serial: u32,
    open: Option<Call>,
    expired: u32,
    deliveries: [u32; 12],
    projects: [u32; 12],
    recent: Vec<(u32, usize, usize, bool, u32)>,
    progress: u32,
}
impl Requests {
    pub(super) fn valid(&self, day: u32) -> bool {
        let done = self
            .deliveries
            .iter()
            .chain(&self.projects)
            .map(|&v| u64::from(v))
            .sum::<u64>();
        self.serial <= day
            && done + u64::from(self.expired) + u64::from(self.open.is_some())
                == u64::from(self.serial)
            && self.recent.len() as u64 == done.min(16)
            && self.recent.windows(2).all(|w| w[0].0 < w[1].0)
            && self.recent.iter().all(|&(s, n, k, work, d)| {
                s > 0
                    && s <= self.serial
                    && k < 5
                    && n < 12
                    && d <= day
                    && (if work {
                        self.projects[n]
                    } else {
                        self.deliveries[n]
                    }) > 0
            })
            && self.open.as_ref().map_or(self.progress == 0, |c| {
                c.kind < 12
                    && c.port < 5
                    && c.posted > 0
                    && c.posted <= day
                    && day - c.posted < 6
                    && c.serial == self.serial
                    && self.progress <= TARGET[c.kind]
                    && (c.accepted || (self.progress == 0 && c.baseline == 0))
                    && c.baseline <= 500_000_000
                    && self.recent.last().map_or(true, |x| x.0 < c.serial)
            })
    }
    pub(super) fn awards(&self) -> [bool; 4] {
        [
            self.deliveries.iter().any(|&v| v > 0),
            self.projects.iter().any(|&v| v > 0),
            self.deliveries
                .iter()
                .zip(self.projects)
                .all(|(&x, y)| x + y > 0),
            self.deliveries
                .iter()
                .zip(self.projects)
                .any(|(&x, y)| x > 0 && y > 0),
        ]
    }
}
impl Society {
    pub(super) fn valid_requests(&self) -> bool {
        self.requests.valid(self.era.day)
            && self.requests.open.as_ref().map_or(true, |c| {
                !c.accepted
                    || c.baseline.saturating_add(self.requests.progress)
                        <= self.count_work(c.kind, c.port)
            })
    }
    fn count_work(&self, n: usize, k: usize) -> u32 {
        let o = &self.offices[k];
        match n {
            0 => self.delivered,
            1 => o.made,
            2 => o.processed,
            3 => self
                .era
                .quest
                .cleared
                .iter()
                .copied()
                .fold(0, u32::saturating_add),
            4 => self
                .heroes
                .iter()
                .map(|h| h.service[k])
                .fold(0, u32::saturating_add),
            5 => self
                .companies
                .iter()
                .map(|b| b.taxes)
                .fold(0, u32::saturating_add),
            6 => {
                self.citizens
                    .iter()
                    .map(|a| a.care)
                    .fold(0, u32::saturating_add)
                    / 2
            }
            7 => self
                .era
                .quest
                .bosses
                .iter()
                .copied()
                .fold(0, u32::saturating_add),
            8 => self.births,
            9 => self.mediations,
            10 => self
                .heroes
                .iter()
                .map(|h| h.brain.xp)
                .fold(0, u32::saturating_add),
            _ => self.offices.iter().map(|o| o.received).min().unwrap_or(0),
        }
    }
    pub(super) fn post_work(&mut self, seed: u32, ports: &mut [Port; 5]) {
        let d = self.era.day;
        if let Some(c) = &self.requests.open {
            if c.posted + 6 > d {
                if c.accepted {
                    self.requests.progress = self
                        .count_work(c.kind, c.port)
                        .saturating_sub(c.baseline)
                        .min(TARGET[c.kind]);
                }
                return;
            }
            ports[c.port].cash += 8;
            self.requests.expired += 1;
            self.requests.open = None;
            self.requests.progress = 0;
        }
        if d % 3 != 1 {
            return;
        }
        let salt = hash(seed ^ d.wrapping_mul(1877));
        // Rotate through all 12 themes before repeating. Seed shuffles each cycle.
        let phase = self.requests.serial % 12;
        let cycle = hash(seed ^ (self.requests.serial / 12));
        let n = ((phase * [1, 5, 7, 11][(cycle % 4) as usize] + cycle % 12) % 12) as usize;
        let good = NEED[n].0;
        let Some(k) = (0..5)
            .filter(|&k| ports[k].route && ports[k].cash >= 18)
            .min_by_key(|&k| (ports[k].stock[good], (k + salt as usize) % 5))
        else {
            return;
        };
        ports[k].cash -= 8;
        self.requests.serial += 1;
        self.requests.open = Some(Call {
            serial: self.requests.serial,
            kind: n,
            port: k,
            posted: d,
            baseline: 0,
            accepted: false,
        });
    }
    pub(super) fn resolve_work(
        &mut self,
        serial: u32,
        route: u8,
        ports: &mut [Port; 5],
        cash: &mut crate::voyage::Cargo,
    ) -> bool {
        let Some(c) = &self.requests.open else {
            return false;
        };
        if serial != c.serial || route > 2 {
            return false;
        }
        let (n, k) = (c.kind, c.port);
        if route == 1 {
            if c.accepted {
                return false;
            }
            let baseline = self.count_work(n, k);
            let c = self.requests.open.as_mut().unwrap();
            c.accepted = true;
            c.baseline = baseline;
            return true;
        }
        let work = route == 2;
        if work && (!c.accepted || self.requests.progress < TARGET[n]) {
            return false;
        }
        let reward = if work { 8 } else { 5 };
        let p = &mut ports[k];
        if !p.route || cash.gold >= 99_999_990 {
            return false;
        }
        if !work {
            let (good, qty) = NEED[n];
            let input = match good {
                0 => &mut cash.food,
                1 => &mut cash.wood,
                2 => &mut cash.herb,
                _ => &mut cash.ore,
            };
            if p.stock[good] >= 1_000_000 - qty || *input < qty {
                return false;
            }
            *input -= qty;
            p.stock[good] += qty;
            p.reprice();
            self.requests.deliveries[n] += 1;
        } else {
            self.requests.projects[n] += 1;
        }
        p.cash += 8 - reward;
        cash.gold += reward;
        p.goodwill(if work { 2 } else { 1 });
        self.requests.open = None;
        self.requests.progress = 0;
        if self.requests.recent.len() == 16 {
            self.requests.recent.remove(0);
        }
        self.requests
            .recent
            .push((serial, n, k, work, self.era.day));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reserve_and_refund() {
        let mut g = super::super::tests::world(741);
        let v = g.voyage.as_mut().unwrap();
        let s = v
            .living
            .as_mut()
            .unwrap()
            .villages
            .as_mut()
            .unwrap()
            .society
            .as_mut()
            .unwrap();
        for p in &mut v.ports {
            p.cash = 17;
        }
        s.era.day = 1;
        s.post_work(741, &mut v.ports);
        assert!(s.requests.open.is_none());
        v.ports[1].cash = 18;
        s.post_work(741, &mut v.ports);
        assert_eq!(v.ports[1].cash, 10);
        v.ports[1].route = false;
        s.era.day = 7;
        s.post_work(741, &mut v.ports);
        assert_eq!(v.ports[1].cash, 18);
        assert!(s.requests.open.is_none());
        assert_eq!(s.requests.expired, 1);
    }
}
