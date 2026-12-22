//! School decisions have no economic effect on labor until graduation.
//! Student IDs are permanent; the existing family record travels with them.
use super::*;
const N: usize = 24;
// Family job, earliest age, other craft. The original craft is the row number.
const TRACKS: [[usize; 3]; N] = [
    [0, 6, 15],
    [0, 8, 12],
    [0, 10, 19],
    [0, 12, 10],
    [0, 14, 14],
    [0, 16, 11],
    [1, 6, 18],
    [1, 8, 2],
    [1, 10, 20],
    [1, 12, 21],
    [1, 14, 16],
    [1, 16, 5],
    [2, 6, 1],
    [2, 8, 7],
    [2, 10, 4],
    [2, 12, 9],
    [2, 14, 3],
    [2, 16, 23],
    [3, 6, 0],
    [3, 8, 8],
    [3, 10, 13],
    [3, 12, 17],
    [3, 14, 6],
    [3, 16, 9],
];
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Schoolhouse {
    serial: u32,
    last: u32,
    offered: [u32; N],
    enrolled: [[u32; 2]; N],
    pub(super) graduated: u32,
    placed: u32,
    open: Option<Notice>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Notice {
    serial: u32,
    topic: usize,
    person: u32,
    day: u32,
    age: u32,
    home: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Study {
    offer: Notice,
    choice: usize,
    started: u32,
    first: Option<(u32, usize, u32)>,
}
impl Notice {
    fn valid(&self, board: &Schoolhouse, day: u32) -> bool {
        self.serial > 0
            && self.serial <= board.serial
            && self.day > 0
            && self.day <= day
            && self.home < 5
            && self.topic < N
            && board.offered[self.topic] > 0
            && (TRACKS[self.topic][1]..TRACKS[self.topic][1] + 2).contains(&(self.age as usize))
    }
    fn due(&self) -> u32 {
        self.day + (18 - self.age).min(2)
    }
    fn craft(&self, choice: usize) -> usize {
        if choice == 0 {
            self.topic
        } else {
            TRACKS[self.topic][2]
        }
    }
}
impl Schoolhouse {
    pub(super) fn empty(&self) -> bool {
        self.serial == 0
    }
    pub(super) fn supersede(&mut self, person: u32) {
        if self.open.as_ref().is_some_and(|o| o.person == person) {
            self.open = None
        }
    }
}
impl Society {
    pub(super) fn valid_schoolhouse(&self, c: &Villages, schema: u32) -> bool {
        let b = &self.schoolhouse;
        let d = self.era.day;
        if d > 10_000_000
            || schema < 43 && !b.empty()
            || b.last > d
            || (b.last == 0) != b.empty()
            || b.serial > d
            || b.offered.iter().map(|&n| u64::from(n)).sum::<u64>() != u64::from(b.serial)
            || b.placed > b.graduated
        {
            return false;
        }
        let mut counts = b.enrolled;
        let mut ids = std::collections::HashSet::new();
        let mut paid = 0;
        for (i, row) in counts.iter().enumerate() {
            if u64::from(row[0])
                + u64::from(row[1])
                + u64::from(b.open.as_ref().is_some_and(|o| o.topic == i))
                > u64::from(b.offered[i])
            {
                return false;
            }
            paid += row[0] + row[1];
        }
        if b.graduated > paid {
            return false;
        }
        if let Some(o) = &b.open {
            if !o.valid(b, d)
                || o.day != b.last
                || o.serial != b.serial
                || d >= o.due()
                || !ids.insert(o.serial)
            {
                return false;
            }
            let Some(i) = self
                .memorial
                .index(o.person)
                .filter(|&i| i < c.residents.len())
            else {
                return false;
            };
            let r = &c.residents[i];
            if r.dead
                || r.home != o.home
                || r.job != o.topic / 6
                || r.child != Some(o.age + d - o.day)
                || self.citizens[i].book.course.is_some()
            {
                return false;
            }
        }
        let mut graduates = 0;
        let mut placed = 0;
        for (i, p) in self.citizens.iter().enumerate() {
            let Some(a) = &p.book.study else { continue };
            let o = &a.offer;
            if !o.valid(b, d)
                || o.day > b.last
                || !ids.insert(o.serial)
                || o.person != self.memorial.number(i)
                || a.choice > 1
                || counts[o.topic][a.choice] == 0
                || a.started < o.day
                || a.started >= o.due()
                || a.started > d
                || p.book.start != Some(a.started)
                || p.book.course != Some(o.craft(a.choice) / 6)
            {
                return false;
            }
            counts[o.topic][a.choice] -= 1;
            let r = &c.residents[i];
            let mature = o.day + 18 - o.age;
            if (d < mature) != (r.age < 18)
                || r.age < 18
                    && (r.home != o.home || r.job != o.topic / 6 || r.age != o.age + d - o.day)
            {
                return false;
            }
            if p.book.graduated() {
                graduates += 1;
            }
            if let Some((day, k, wage)) = a.first {
                if !p.book.graduated()
                    || day < mature
                    || day > d
                    || k >= 5
                    || wage != 1
                    || p.legacy.is_some_and(|(_, _, death)| death <= day)
                {
                    return false;
                }
                placed += 1;
            }
        }
        let archived = counts.iter().map(|x| x[0] + x[1]).sum::<u32>();
        archived <= self.memorial.born
            && graduates <= b.graduated
            && b.graduated - graduates <= archived
            && placed <= b.placed
            && b.placed - placed <= b.graduated - graduates
    }
    pub(in crate::living::village) fn courses(&self, c: &Villages) -> serde_json::Value {
        let mut faculty = [[false; 4]; 5];
        for r in &c.residents {
            if !r.dead && r.child.is_none() && r.experience >= 5 {
                faculty[r.home][r.job] = true;
            }
        }
        serde_json::json!({"rules":TRACKS,"faculty":faculty})
    }
    pub(super) fn school_dawn(&mut self, c: &Villages, seed: u32) {
        let day = self.era.day;
        let b = &mut self.schoolhouse;
        if let Some(o) = &b.open {
            if day < o.due() {
                return;
            }
            b.open = None;
        }
        if day < b.last + 3 {
            return;
        }
        let mut faculty = [[false; 4]; 5];
        for r in &c.residents {
            if !r.dead && r.child.is_none() && r.experience >= 5 {
                faculty[r.home][r.job] = true;
            }
        }
        let candidate = c
            .residents
            .iter()
            .enumerate()
            .filter_map(|(i, r)| {
                if r.dead
                    || r.child.is_none()
                    || r.age < 6
                    || self.citizens[i].book.course.is_some()
                {
                    return None;
                }
                let topic = r.job * 6 + (r.age as usize - 6) / 2;
                if !faculty[r.home][r.job] || !faculty[r.home][TRACKS[topic][2] / 6] {
                    return None;
                }
                let person = self.memorial.number(i);
                Some((
                    b.offered[topic],
                    hash(seed ^ day.wrapping_mul(101) ^ person),
                    topic,
                    person,
                    r.home,
                    r.age,
                ))
            })
            .min();
        if let Some((_, _, topic, person, home, age)) = candidate {
            b.serial += 1;
            b.offered[topic] += 1;
            b.last = day;
            b.open = Some(Notice {
                serial: b.serial,
                day,
                person,
                topic,
                home,
                age,
            });
        }
    }
    pub(super) fn scholarship(
        &mut self,
        c: &[Resident],
        ports: &mut [Port; 5],
        cash: &mut crate::voyage::Cargo,
        serial: u32,
        choice: usize,
        tick: u64,
    ) -> bool {
        let day = self.era.day;
        let Some(o) = self.schoolhouse.open.clone() else {
            return false;
        };
        if choice > 1 || serial != o.serial || day >= o.due() {
            return false;
        }
        let Some(student) = self.memorial.index(o.person).filter(|&i| i < c.len()) else {
            return false;
        };
        let r = &c[student];
        let trade = o.craft(choice) / 6;
        let extra = choice as u32;
        if r.home != o.home
            || r.job != o.topic / 6
            || cash.gold < 2 + extra
            || ports[o.home].cash >= 1_000_000 - 2 - extra
        {
            return false;
        }
        if !self.family_order(
            Order::School {
                tick,
                student,
                trade,
            },
            tick,
            c,
            ports,
            cash,
        ) {
            return false;
        }
        cash.gold -= extra;
        ports[o.home].cash += extra;
        self.schoolhouse.enrolled[o.topic][choice] += 1;
        self.citizens[student].book.study = Some(Study {
            offer: o,
            choice,
            started: day,
            first: None,
        });
        true
    }
    pub(super) fn preference(&self, i: usize, n: usize) -> bool {
        let book = &self.citizens[i].book;
        book.graduated()
            && book
                .study
                .as_ref()
                .is_some_and(|a| a.offer.craft(a.choice) == n)
    }
    pub(super) fn hired(&mut self, i: usize, n: usize, k: usize, wage: u32) {
        if !self.preference(i, n) {
            return;
        }
        let a = self.citizens[i].book.study.as_mut().unwrap();
        if a.first.is_none() {
            a.first = Some((self.era.day, k, wage));
            self.schoolhouse.placed += 1;
        }
    }
}
