//! After the story, the same weather roll can hit port infrastructure.
//! The record follows the society calendar. Temporary flood closures never
//! reopen a route that was already closed by an unrelated event.
use super::*;

const LIMIT: usize = 16;
// Maximum stock draw, prosperity loss, new patients. Food never takes the last two meals.
const DAMAGE: [([u32; 4], i32, u32); 5] = [
    ([0, 5, 2, 0], 12, 2),
    ([0, 7, 3, 1], 14, 3),
    ([6, 0, 1, 0], 10, 3),
    ([4, 2, 3, 0], 13, 2),
    ([0, 1, 0, 3], 8, 1),
];
// Each relief item cancels a particular impact, or reduces its severity.
const RESPONSE: [&[usize]; 5] = [
    &[1, 2, 4, 8, 14, 16],
    &[1, 2, 3, 8, 9, 16],
    &[0, 2, 11, 16],
    &[0, 1, 2, 6, 8, 9, 16],
    &[1, 3, 15],
];
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Register {
    events: [u32; 5],
    protected: u32,
    deployments: u32,
    avoided: [u32; 4],
    reopen: [u32; 5],
    recent: Vec<Impact>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Impact {
    day: u32,
    k: usize,
    kind: usize,
    sheltered: bool,
    aid: u32,
    lost: [u32; 4],
    saved: [u32; 4],
    decline: i32,
    patients: u32,
    closed: bool,
}
impl Register {
    pub(super) fn empty(&self) -> bool {
        self.events == [0; 5]
    }
    pub(super) fn clear_routes(&mut self) {
        self.reopen = [0; 5]
    }
    pub(super) fn valid(&self, day: u32, schema: u32) -> bool {
        let total = self.events.iter().map(|&n| u64::from(n)).sum::<u64>();
        if day > 10_000_000
            || schema < 33 && !self.empty()
            || total > 4 * u64::from(day)
            || self.events[..4].iter().map(|&x| u64::from(x)).sum::<u64>() > u64::from(day)
            || u64::from(self.protected) > total - u64::from(self.events[4])
            || u64::from(self.deployments) > 7 * total
            || self.avoided.iter().any(|&x| u64::from(x) > 7 * total)
            || self.recent.len() != total.min(LIMIT as u64) as usize
        {
            return false;
        }
        let mut last = 0;
        let mut seen = [0u32; 5];
        let mut protected = 0;
        let mut counts = [0u32; 4];
        let mut deployments = 0;
        for (i, r) in self.recent.iter().enumerate() {
            if r.k >= 5
                || r.kind >= 5
                || r.day == 0
                || r.day < last
                || r.day > day
                || r.kind == 4 && r.sheltered
                || r.closed && (r.kind != 0 || r.sheltered || r.aid & (1 << 4) != 0)
                || self.recent[..i].iter().any(|v| {
                    v.day == r.day
                        && (v.kind < 4 && r.kind < 4 || v.kind == 4 && r.kind == 4 && v.k == r.k)
                })
            {
                return false;
            }
            let allowed = RESPONSE[r.kind].iter().fold(0u32, |m, n| m | (1 << n));
            let (stock, loss, patients) = DAMAGE[r.kind];
            if r.aid & !allowed != 0 || r.decline < 0 || r.decline > loss || r.patients > patients {
                return false;
            }
            for n in 0..4 {
                if r.lost[n] > stock[n] || r.saved[n] > stock[n] - r.lost[n] {
                    return false;
                }
                counts[n] += r.saved[n];
            }
            last = r.day;
            seen[r.kind] += 1;
            protected += u32::from(r.sheltered);
            deployments += r.aid.count_ones();
        }
        if seen.iter().zip(self.events).any(|(&a, b)| a > b)
            || protected > self.protected
            || deployments > self.deployments
            || counts.iter().zip(self.avoided).any(|(&a, b)| a > b)
        {
            return false;
        }
        if total <= LIMIT as u64
            && (protected != self.protected
                || deployments != self.deployments
                || counts != self.avoided)
        {
            return false;
        }
        self.reopen.iter().enumerate().all(|(k, &d)| {
            d == 0
                || d > day
                    && d <= day + 2
                    && self
                        .recent
                        .iter()
                        .any(|r| r.closed && r.k == k && r.day + 2 == d)
        })
    }
}
impl Society {
    pub(super) fn valid_deployments(&self) -> bool {
        let mut used = [[0; 32]; 5];
        for r in &self.incidents.recent {
            let mut mask = r.aid;
            while mask != 0 {
                let n = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                used[r.k][n] += 1;
                if !self
                    .stores
                    .iter()
                    .any(|b| b.matches_report(r.k, n, r.day, used[r.k][n]))
                {
                    return false;
                }
            }
        }
        true
    }
    pub(in crate::living::village) fn warnings(
        &self,
        g: &Game,
        event: u8,
    ) -> Option<Vec<(u32, usize, usize)>> {
        if event != 25 {
            return None;
        }
        Some(
            (1..=2)
                .filter_map(|i| {
                    let t = (g.tick / DAY + i) * DAY;
                    ecology::forecast(g.map.seed, t, crate::climate::storm(g.map.seed, t))
                        .map(|(k, n)| (self.era.day + i as u32, k, n))
                })
                .collect(),
        )
    }
    pub(super) fn restore_routes(&mut self, ports: &mut [Port; 5]) {
        for (k, until) in self.incidents.reopen.iter_mut().enumerate() {
            if *until == 0 {
                continue;
            }
            if ports[k].route {
                *until = 0;
            } else if *until <= self.era.day {
                ports[k].route = true;
                *until = 0;
            }
        }
    }
    pub(super) fn incident_dawn(
        &mut self,
        towns: &mut [Town; 5],
        ports: &mut [Port; 5],
        habitats: &mut [ecology::Habitat; 5],
        t: u64,
        at_war: [bool; 3],
    ) {
        for k in 0..5 {
            if let Some((kind, protected)) = habitats[k].today(t) {
                self.respond(
                    k,
                    kind,
                    protected,
                    &mut towns[k],
                    &mut ports[k],
                    &mut habitats[k],
                );
            }
            if self
                .era
                .relations
                .iter()
                .enumerate()
                .any(|(i, r)| !at_war[i] && r.zone == k && r.war == 4)
            {
                self.respond(k, 4, false, &mut towns[k], &mut ports[k], &mut habitats[k]);
            }
        }
    }
    fn respond(
        &mut self,
        k: usize,
        kind: usize,
        sheltered: bool,
        town: &mut Town,
        p: &mut Port,
        h: &mut ecology::Habitat,
    ) {
        let d = self.era.day;
        if self
            .incidents
            .recent
            .iter()
            .rev()
            .take_while(|r| r.day == d)
            .any(|r| r.k == k && r.kind == kind)
        {
            return;
        }
        let (stock, decline, patients) = DAMAGE[kind];
        let mut r = Impact {
            day: d,
            k,
            kind,
            sheltered,
            aid: 0,
            lost: [0; 4],
            saved: [0; 4],
            decline,
            patients,
            closed: kind == 0 && p.route,
        };
        let mut planned = stock;
        for n in 0..4 {
            let floor = if n == 0 {
                (2 * (1 + town.residents / 8)).max(12)
            } else {
                [0, 3, 4, 2][n]
            };
            planned[n] = planned[n].min(p.stock[n].saturating_sub(floor));
            r.lost[n] = planned[n];
        }
        if sheltered {
            for x in &mut r.lost {
                *x /= 3
            }
            r.decline /= 3;
            r.patients /= 3;
            r.closed = false;
        }
        for &site in RESPONSE[kind] {
            let Some(b) = self.stores.iter_mut().find(|b| b.available(k, site, d)) else {
                continue;
            };
            let benefit = match site {
                0..=3 => {
                    let a = r.lost[site].min(2);
                    r.lost[site] -= a;
                    a
                }
                4 => {
                    let a = u32::from(r.closed);
                    r.closed = false;
                    a
                }
                6 | 15 | 16 => {
                    let gain = r.decline.min(town.health).min(match site {
                        6 => 9,
                        15 => 6,
                        _ => 5,
                    });
                    r.decline -= gain;
                    gain as u32
                }
                8 | 9 | 11 => h.replant(if site == 11 { 3 } else { site - 8 }),
                14 => {
                    let a = r.lost[1].min(3);
                    r.lost[1] -= a;
                    a
                }
                _ => 0,
            };
            if benefit > 0 {
                b.deploy(d, benefit);
                r.aid |= 1 << site;
            }
        }
        r.decline = r.decline.min(town.health);
        r.patients = r.patients.min(20u32.saturating_sub(p.patients));
        town.health -= r.decline;
        p.patients += r.patients;
        let incidents = &mut self.incidents;
        for n in 0..4 {
            r.saved[n] = planned[n] - r.lost[n];
            p.stock[n] -= r.lost[n];
            p.spent[n] += u64::from(r.lost[n]);
            incidents.avoided[n] += r.saved[n];
        }
        if r.closed {
            p.route = false;
            incidents.reopen[k] = d + 2;
        }
        incidents.events[kind] += 1;
        incidents.protected += u32::from(sheltered);
        incidents.deployments += r.aid.count_ones();
        if incidents.recent.len() == LIMIT {
            incidents.recent.remove(0);
        }
        incidents.recent.push(r);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::world;
    use super::*;

    #[test]
    fn hazards_use_real_stock_only_once_per_dawn() {
        for (kind, sites) in RESPONSE.into_iter().enumerate() {
            let mut g = world(19);
            let v = g.voyage.as_mut().unwrap();
            let l = v.living.as_mut().unwrap();
            let c = l.villages.as_mut().unwrap();
            let mut s = c.society.take().unwrap();
            for &n in sites {
                v.ports[0].stock = [75; 5];
                assert!(s.reserve_order(0, n, 0, 0, &mut v.ports[0]));
                for _ in 0..4 {
                    s.era.day += 1;
                    l.towns[0].health = 100;
                    s.reserves(
                        c,
                        &mut l.towns,
                        &mut v.ports,
                        &mut l.habitats,
                        u64::from(s.era.day) * DAY,
                    );
                }
            }
            let p = &mut v.ports[0];
            p.stock = [55; 5];
            p.route = true;
            p.patients = 0;
            let before = p.spent;
            s.era.day += 1;
            let d = s.era.day;
            s.respond(0, kind, false, &mut l.towns[0], p, &mut l.habitats[0]);
            let r = s.incidents.recent.last().unwrap().clone();
            assert_eq!(r.aid.count_ones() as usize, sites.len(), "{kind} {r:?}");
            for i in 0..4 {
                assert_eq!(r.saved[i] + r.lost[i], DAMAGE[kind].0[i]);
                assert_eq!(p.spent[i] - before[i], u64::from(r.lost[i]));
                assert_eq!(p.stock[i], 55 - r.lost[i]);
            }
            assert!(p.route);
            s.respond(0, kind, false, &mut l.towns[0], p, &mut l.habitats[0]);
            let stores = json!(s.stores);
            s.reserves(
                c,
                &mut l.towns,
                &mut v.ports,
                &mut l.habitats,
                u64::from(d) * DAY,
            );
            assert_eq!(stores, json!(s.stores));
            assert_eq!(s.incidents.recent.len(), 1);
            assert!(s.incidents.valid(d, 33) && s.valid_deployments() && s.valid_reserves(33));
            assert!(!s.incidents.valid(d, 32));
            s.incidents.recent[0].aid |= 1 << 30;
            assert!(!s.incidents.valid(d, 33));
            s.incidents.recent[0].aid = r.aid;
            s.stores.clear();
            assert!(!s.valid_deployments());
        }
    }

    #[test]
    fn hazards_dont_lift_unrelated_closures() {
        let mut g = world(741);
        let v = g.voyage.as_mut().unwrap();
        let l = v.living.as_mut().unwrap();
        let mut s = l.villages.as_mut().unwrap().society.take().unwrap();
        s.era.day = 12;
        for (k, open, protected) in [(0, true, false), (1, false, false), (2, true, true)] {
            v.ports[k].route = open;
            v.ports[k].stock = [20; 5];
            let mut trial = s.clone();
            trial.respond(
                k,
                0,
                protected,
                &mut l.towns[k],
                &mut v.ports[k],
                &mut l.habitats[k],
            );
            assert_eq!(v.ports[k].route, protected);
            assert_eq!(trial.incidents.reopen[k], if k == 0 { 14 } else { 0 });
            if protected {
                assert_eq!(trial.incidents.avoided, [0, 4, 2, 0]);
            }
            assert!(trial.incidents.valid(12, 33));
            trial.era.day = 13;
            trial.restore_routes(&mut v.ports);
            assert_eq!(v.ports[k].route, protected);
            trial.era.day = 14;
            trial.restore_routes(&mut v.ports);
            assert_eq!(v.ports[k].route, open);
            assert!(trial.incidents.valid(14, 33));
        }
        let before = [9, 1, 3, 1, 2];
        v.ports[3].stock = before;
        s.respond(
            3,
            3,
            false,
            &mut l.towns[3],
            &mut v.ports[3],
            &mut l.habitats[3],
        );
        assert_eq!(v.ports[3].stock, before);
    }

    #[test]
    fn hazards_forecast_replay_and_protection() {
        let mut g = world(741);
        let mut hits = 0;
        let mut counts = [0; 4];
        let mut protected = 0;
        for d in 0..120 {
            let v = g.voyage.as_ref().unwrap();
            let c = v.living.as_ref().unwrap().villages.as_ref().unwrap();
            let s = c.society.as_ref().unwrap();
            let warnings = s.warnings(&g, v.event);
            assert_eq!(warnings.is_some(), v.event == 25);
            let tomorrow = warnings
                .unwrap_or_default()
                .into_iter()
                .find(|w| w.0 == d + 1);
            if let Some((_, k, kind)) = tomorrow {
                hits += 1;
                counts[kind] += 1;
                let mut copy = g.clone();
                let mut voyage = copy.voyage.take().unwrap();
                if voyage.enterprise(
                    &mut copy,
                    Order::Protect {
                        tick: g.tick,
                        port: k,
                    },
                ) {
                    protected += 1;
                    copy.voyage = Some(voyage);
                    for _ in 0..DAY {
                        copy.step();
                    }
                    let s = copy
                        .voyage
                        .as_ref()
                        .unwrap()
                        .living
                        .as_ref()
                        .unwrap()
                        .villages
                        .as_ref()
                        .unwrap()
                        .society
                        .as_ref()
                        .unwrap();
                    let r = s
                        .incidents
                        .recent
                        .iter()
                        .find(|r| r.day == d + 1 && r.kind == kind)
                        .unwrap();
                    assert!(r.sheltered && !r.closed);
                }
            }
            for _ in 0..DAY {
                g.step();
            }
            let v = g.voyage.as_ref().unwrap();
            let s = v
                .living
                .as_ref()
                .unwrap()
                .villages
                .as_ref()
                .unwrap()
                .society
                .as_ref()
                .unwrap();
            if let Some((_, k, kind)) = tomorrow {
                assert!(s
                    .incidents
                    .recent
                    .iter()
                    .any(|r| r.day == d + 1 && r.kind == kind && r.k == k));
            }
            if d % 11 == 0 {
                let mut copy = crate::storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
                let mut reference = g.clone();
                for _ in 0..DAY {
                    copy.step();
                    reference.step();
                }
                assert_eq!(json!(copy.voyage), json!(reference.voyage));
            }
        }
        println!("forecast hits {hits} kinds {counts:?} protected {protected}");
        assert!(hits > 15 && protected > 0 && counts.iter().all(|&n| n > 0));
    }
}
