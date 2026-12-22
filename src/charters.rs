//! Territory is sovereign control. A local election can change the council
//! without changing the border. The oldest surviving seat stays the capital.
use super::*;
pub(super) const PAIRS: [(usize, usize); 3] = [(0, 1), (1, 2), (2, 0)];
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Realm {
    seat: Option<usize>,
    founded: Option<u32>,
    peak: u8,
    moves: u32,
    victories: u32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Pact {
    until: u32,
    signed: u32,
    shared: [u32; 4],
    mobilized: Option<usize>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Report {
    day: u32,
    pair: usize,
    zone: usize,
    kind: u8,
    source: Option<usize>,
    party: Option<usize>,
    good: Option<usize>,
    strength: Option<[u32; 2]>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Charters {
    realms: [Realm; 3],
    pacts: [Pact; 3],
    reports: Vec<Report>,
}
impl Charters {
    pub(super) fn shared_goods(&self)->bool{self.pacts.iter().any(|p|p.shared.iter().any(|&n|n>0))}
    pub(super) fn founded_all(&self)->bool{self.realms.iter().all(|p|p.founded.is_some())}
    pub(super) fn valid(&self, e: &Era) -> bool {
        self.realms.iter().enumerate().all(|(i, r)| {
            let count = e.control.iter().filter(|&&p| p == Some(i)).count();
            r.peak <= 5
                && r.moves <= e.day * 2
                && r.victories <= e.day * 2
                && r.founded
                    .map_or(r.peak == 0 && r.moves == 0 && r.seat.is_none(), |d| {
                        d <= e.day
                            && r.peak > 0
                            && usize::from(r.peak) >= count
                            && (count > 0) == r.seat.is_some()
                    })
                && r.seat.map_or(true, |k| k < 5 && e.control[k] == Some(i))
        }) && self.pacts.iter().enumerate().all(|(j, p)| {
            let (a, b) = PAIRS[j];
            p.until <= e.day + 12
                && p.signed <= e.day + 1
                && (p.signed == 0) == (p.until == 0)
                && (p.until <= e.day || (e.relations[j].war == 0 && e.relations[j].truce == 0))
                && p.shared.iter().all(|&n| n <= e.day * 2)
                && p.mobilized
                    .map_or(true, |i| (i == a || i == b) && e.relations[j].war > 0)
        }) && self.reports.len() <= 40
            && self.reports.windows(2).all(|w| w[0].day <= w[1].day)
            && self.reports.iter().all(|x| {
                x.pair < 3
                    && x.zone < 5
                    && x.kind <= 8
                    && x.day <= e.day
                    && x.source.map_or(true, |k| k < 5)
                    && x.party.map_or(true, |i| i < 3)
                    && x.good.map_or(true, |n| n < 4)
                    && (x.kind == 4) == x.strength.is_some()
                    && x.strength.map_or(true, |s| s.iter().all(|&v| v <= 500))
            })
    }
    pub(super) fn borders(&mut self, control: [Option<usize>; 5], day: u32) {
        for (i, r) in self.realms.iter_mut().enumerate() {
            let count = control.iter().filter(|&&p| p == Some(i)).count() as u8;
            if count > 0 {
                r.founded.get_or_insert(day);
            }
            r.peak = r.peak.max(count);
            if r.seat.is_none() || control[r.seat.unwrap()] != Some(i) {
                let seat = control.iter().position(|&p| p == Some(i));
                if r.seat.is_some() && seat.is_some() {
                    r.moves += 1
                }
                r.seat = seat;
            }
        }
    }
    pub(super) fn report(
        &mut self,
        day: u32,
        pair: usize,
        zone: usize,
        kind: u8,
        source: Option<usize>,
        party: Option<usize>,
        good: Option<usize>,
        strength: Option<[u32; 2]>,
    ) {
        if self.reports.len() == 40 {
            self.reports.remove(0);
        }
        self.reports.push(Report {
            day,
            pair,
            zone,
            kind,
            source,
            party,
            good,
            strength,
        });
    }
    pub(super) fn pact(&self, j: usize, d: u32) -> bool {
        self.pacts[j].until > d
    }
    pub(super) fn convoy(&mut self, j: usize, d: u32, ports: &mut [Port; 5]) -> u32 {
        let (a, b) = PAIRS[j];
        let (Some(x), Some(y)) = (self.realms[a].seat, self.realms[b].seat) else {
            return 0;
        };
        if !ports[x].route || !ports[y].route {
            return 0;
        }
        let Some(n) = (0..4)
            .filter(|&n| {
                let (u, v) = (ports[x].stock[n], ports[y].stock[n]);
                u.abs_diff(v) >= 4 && u.max(v) > [18, 11, 10, 9][n] + 1
            })
            .max_by_key(|&n| ports[x].stock[n].abs_diff(ports[y].stock[n]))
        else {
            return 0;
        };
        let (src, dst) = if ports[x].stock[n] > ports[y].stock[n] {
            (x, y)
        } else {
            (y, x)
        };
        ports[src].stock[n] -= 2;
        ports[dst].stock[n] += 2;
        ports[src].reprice();
        ports[dst].reprice();
        self.pacts[j].shared[n] += 2;
        self.report(d, j, dst, 6, Some(src), None, Some(n), None);
        2
    }
    pub(super) fn strength(&self, j: usize, p: usize) -> u32 {
        u32::from(self.pacts[j].mobilized == Some(p)) * 12
    }
    pub(super) fn conclude(
        &mut self,
        day: u32,
        j: usize,
        k: usize,
        winner: Option<usize>,
        power: Option<[u32; 2]>,
    ) {
        self.pacts[j].mobilized = None;
        if let Some(i) = winner {
            self.realms[i].victories += 1;
        }
        self.report(
            day,
            j,
            k,
            if winner.is_some() { 4 } else { 5 },
            None,
            winner,
            None,
            power,
        );
    }
    pub(super) fn sign(
        &mut self,
        day: u32,
        j: usize,
        ports: &mut [Port; 5],
        cash: &mut crate::voyage::Cargo,
    ) -> bool {
        let (a, b) = PAIRS[j];
        let (Some(x), Some(y)) = (self.realms[a].seat, self.realms[b].seat) else {
            return false;
        };
        if self.pact(j, day) || cash.gold < 6 || !ports[x].route || !ports[y].route {
            return false;
        }
        cash.gold -= 6;
        ports[x].cash += 3;
        ports[y].cash += 3;
        self.pacts[j].signed += 1;
        self.pacts[j].until = day + 12;
        self.report(day, j, y, 7, Some(x), None, None, None);
        true
    }
    pub(super) fn muster(
        &mut self,
        day: u32,
        j: usize,
        i: usize,
        k: usize,
        cash: &mut crate::voyage::Cargo,
    ) -> bool {
        let (a, b) = PAIRS[j];
        if (i != a && i != b) || self.pacts[j].mobilized.is_some() || cash.food < 3 || cash.ore < 1
        {
            return false;
        }
        cash.food -= 3;
        cash.ore -= 1;
        self.pacts[j].mobilized = Some(i);
        self.report(day, j, k, 8, None, Some(i), None, None);
        true
    }
}
