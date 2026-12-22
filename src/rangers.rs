//! Field reports use the real local season and actual animal counts.
//! An intervention either uses harbor stock now or pays for a timed measure.
use super::*;
use crate::climate::{at, DAY};
const N: usize = 24;
const KEEP: usize = 12;
// season, wildlife/stock index, bound, raw good, quantity, restoration or relocation,
// gold, resource under care, dawns, measure (growth, harvest, storm, grazing).
const SITES: [[u32; 10]; N] = [
    [0, 1, 99, 0, 2, 13, 3, 1, 2, 0],
    [0, 2, 84, 1, 1, 20, 2, 2, 3, 1],
    [0, 3, 99, 1, 2, 16, 2, 3, 3, 3],
    [0, 4, 89, 2, 1, 9, 3, 4, 3, 0],
    [0, 5, 10, 1, 1, 1, 2, 0, 3, 3],
    [0, 6, 9, 3, 1, 1, 3, 3, 2, 0],
    [1, 1, 99, 3, 1, 18, 2, 1, 4, 2],
    [1, 2, 75, 0, 2, 24, 3, 2, 3, 0],
    [1, 3, 99, 2, 1, 12, 3, 3, 4, 1],
    [1, 4, 79, 0, 2, 14, 3, 4, 3, 1],
    [1, 5, 11, 0, 1, 2, 3, 0, 4, 2],
    [1, 6, 10, 1, 2, 1, 2, 3, 4, 3],
    [2, 1, 96, 0, 1, 10, 3, 1, 4, 1],
    [2, 2, 80, 3, 1, 18, 2, 2, 4, 2],
    [2, 3, 89, 1, 1, 20, 2, 3, 4, 2],
    [2, 4, 85, 2, 2, 18, 2, 4, 3, 1],
    [2, 5, 10, 1, 2, 2, 3, 0, 2, 0],
    [2, 6, 9, 0, 2, 1, 2, 3, 2, 1],
    [3, 1, 95, 2, 1, 15, 2, 1, 3, 0],
    [3, 2, 69, 1, 2, 22, 3, 2, 4, 1],
    [3, 3, 95, 3, 1, 15, 3, 3, 4, 0],
    [3, 4, 89, 0, 3, 16, 2, 4, 2, 0],
    [3, 5, 10, 2, 1, 1, 2, 0, 4, 1],
    [3, 6, 9, 1, 1, 1, 3, 3, 4, 2],
];
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Rangers {
    serial: u32,
    last: u32,
    offered: [u32; N],
    settled: [[u32; 2]; N],
    open: Option<Report>,
    recent: Vec<Receipt>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Report {
    id: u32,
    topic: usize,
    home: usize,
    day: u32,
    calendar: u64,
    reading: u8,
    dest: Option<usize>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Receipt {
    report: Report,
    choice: usize,
    before: u8,
    after: u8,
    target: u8,
}
impl Report {
    fn valid(&self, b: &Rangers, day: u32) -> bool {
        if self.id == 0
            || self.id > b.serial
            || self.topic >= N
            || self.home >= 5
            || self.day == 0
            || self.day > day
            || self.day > b.last
            || self.calendar == 0
            || self.calendar > u64::MAX / DAY - 4
        {
            return false;
        }
        let [season, kind, limit, _, _, gain, ..] = SITES[self.topic];
        self.calendar % 8 / 2 == u64::from(season)
            && if kind < 5 {
                self.dest.is_none() && u32::from(self.reading) <= limit
            } else {
                self.dest.is_some_and(|k| k < 5 && k != self.home)
                    && u32::from(self.reading) >= limit
                    && u32::from(self.reading) <= if kind == 5 { 16 } else { 12 }
                    && u32::from(self.reading) >= gain
            }
    }
}
impl Rangers {
    pub(super) fn end_season(&mut self) {
        self.open = None
    }
    pub(super) fn empty(&self) -> bool {
        self.serial == 0
    }
    pub(super) fn valid(&self, day: u32, t: u64, schema: u32) -> bool {
        if day > 10_000_000
            || schema < 44 && !self.empty()
            || self.last > day
            || (self.last == 0) != self.empty()
            || self.serial > day / 3
            || self.recent.len() > KEEP
            || self.offered.iter().map(|&n| u64::from(n)).sum::<u64>() != u64::from(self.serial)
        {
            return false;
        }
        let mut used = self.settled;
        let mut id = 0;
        let mut prev = 0;
        for x in &self.recent {
            let o = x.report;
            if !o.valid(self, day)
                || o.id <= id
                || o.day < prev + 3
                || x.choice > 1
                || used[o.topic][x.choice] == 0
            {
                return false;
            }
            id = o.id;
            prev = o.day;
            let [_, kind, _, _, _, gain, _, _, _, _] = SITES[o.topic];
            if x.choice == 1 {
                if x.before != 0 || x.after != 0 || x.target != 0 {
                    return false;
                }
            } else if kind < 5 {
                if x.before >= 100 || x.after != (x.before + gain as u8).min(100) || x.target != 0 {
                    return false;
                }
            } else if x.before != o.reading
                || x.after != x.before - gain as u8
                || x.target < gain as u8
                || x.target > if kind == 5 { 16 } else { 12 }
            {
                return false;
            }
            used[o.topic][x.choice] -= 1;
        }
        if let Some(o) = self.open {
            if !o.valid(self, day)
                || o.calendar != t / DAY
                || o.id != self.serial
                || o.day != day
                || o.day < prev + 3
                || o.id <= id
            {
                return false;
            }
        }
        for (i, row) in self.settled.iter().enumerate() {
            if u64::from(row[0])
                + u64::from(row[1])
                + u64::from(self.open.is_some_and(|o| o.topic == i))
                > u64::from(self.offered[i])
                || self.recent.len() < KEEP && used[i] != [0, 0]
            {
                return false;
            }
        }
        true
    }
}
impl Society {
    pub(in crate::living::village) fn active_care(&self, l: &Living, g: &Game) -> bool {
        let mut rows = [[None; 5]; 5];
        for x in self.rangers.recent.iter().filter(|x| x.choice == 1) {
            let o = x.report;
            if self.era.day - o.day > 4
                || o.calendar > g.tick / DAY
                || u64::from(self.era.day - o.day) != g.tick / DAY - o.calendar
            {
                continue;
            }
            let [_, _, _, _, _, _, _, n, duration, mode] = SITES[o.topic];
            let end = (o.calendar + u64::from(duration)) * DAY;
            if end > g.tick {
                rows[o.home][n as usize] = Some((mode, end))
            }
        }
        l.habitats.iter().zip(rows).all(|(h, a)| h.matches_care(a))
    }
    pub(in crate::living::village) fn ranger_terms(&self) -> [[u32; 10]; N] {
        SITES
    }
    pub(super) fn survey(&mut self, areas: &[ecology::Habitat; 5], seed: u32, t: u64) {
        let b = &mut self.rangers;
        let day = self.era.day;
        b.open = None;
        if day < b.last + 3 {
            return;
        }
        let season = at(t).index as usize;
        let mut best = None;
        for i in season * 6..season * 6 + 6 {
            let [_, kind, limit, _, _, gain, _, resource, ..] = SITES[i];
            for (k, h) in areas.iter().enumerate() {
                let reading = h.reading(kind);
                if h.tended(resource, t) {
                    continue;
                }
                let dest = if kind < 5 {
                    if u32::from(reading) > limit {
                        continue;
                    }
                    None
                } else {
                    if u32::from(reading) < limit {
                        continue;
                    }
                    let cap = if kind == 5 { 16 } else { 12 };
                    let Some(to) = (0..5)
                        .filter(|&j| {
                            j != k
                                && u32::from(areas[j].reading(kind)) + gain <= cap
                                && (areas[j].reading(kind) < reading
                                    || areas[j].reading(resource) > h.reading(resource))
                        })
                        .min_by_key(|&j| (areas[j].reading(kind), hash(seed ^ day ^ j as u32)))
                    else {
                        continue;
                    };
                    Some(to)
                };
                let key = (
                    b.offered[i],
                    hash(seed ^ day.wrapping_mul(329) ^ ((i * 5 + k) as u32)),
                    i,
                    k,
                    reading,
                    dest,
                );
                if best.map_or(true, |p| key < p) {
                    best = Some(key)
                }
            }
        }
        if let Some((_, _, topic, home, reading, dest)) = best {
            b.serial += 1;
            b.last = day;
            b.offered[topic] += 1;
            b.open = Some(Report {
                id: b.serial,
                topic,
                home,
                day,
                calendar: t / DAY,
                reading,
                dest,
            });
        }
    }
    pub(super) fn tend(
        &mut self,
        serial: u32,
        choice: usize,
        areas: &mut [ecology::Habitat; 5],
        ports: &mut [Port; 5],
        cash: &mut crate::voyage::Cargo,
        t: u64,
    ) -> Option<usize> {
        let b = &mut self.rangers;
        let o = b
            .open
            .filter(|o| o.id == serial && o.day == self.era.day && o.calendar == t / DAY)?;
        let [_, kind, _, item, qty, gain, fee, resource, days, mode] = SITES[o.topic];
        let k = o.home;
        let p = &mut ports[k];
        let n = item as usize;
        let mut x = Receipt {
            report: o,
            choice,
            before: 0,
            after: 0,
            target: 0,
        };
        if choice == 0 {
            if p.stock[n] < qty + [18, 5, 5, 4][n] {
                return None;
            }
            x.before = areas[k].reading(kind);
            if let Some(j) = o.dest {
                let cap = if kind == 5 { 16 } else { 12 };
                let target = areas[j].reading(kind) + gain as u8;
                if target > cap || x.before != o.reading {
                    return None;
                }
                x.target = target;
                x.after = x.before - gain as u8;
                areas[j].set_reading(kind, target);
            } else {
                x.after = (x.before + gain as u8).min(100);
                if x.before == x.after {
                    return None;
                }
            }
            areas[k].set_reading(kind, x.after);
            p.stock[n] -= qty;
            p.spent[n] += u64::from(qty);
        } else if choice == 1 {
            if cash.gold < fee || p.cash >= 1_000_000 - fee || areas[k].tended(resource, t) {
                return None;
            }
            cash.gold -= fee;
            p.cash += fee;
            areas[k].care_for(resource, mode, days, t);
        } else {
            return None;
        }
        b.settled[o.topic][choice] += 1;
        b.open = None;
        if b.recent.len() == KEEP {
            b.recent.remove(0);
        }
        b.recent.push(x);
        Some(k)
    }
}
