//! Residents volunteer after the market settles. Plans share a dawn snapshot,
//! then compete for the actual remaining supplies in rotating order.
use super::*;
#[path="questions.rs"]
pub(super) mod questions;

const REST: usize = 4;
const SEATS: usize = 12;
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Entry {
    day: u32,
    job: usize,
    why: usize,
    // Port for freight and clinics, permanent resident number otherwise.
    target: Option<u32>,
    done: bool,
    peer: Option<(u32, usize)>,
    suggested: Option<usize>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    counsel: Option<usize>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Volunteer {
    id: u32,
    aim: usize,
    energy: u8,
    belief: [i8; 4],
    helped: [u32; 4],
    goal: u32,
    successes: u32,
    changes: u32,
    joined: u32,
    diary: Vec<Entry>,
    appeal: Option<(usize, u32)>,
}
impl Volunteer {
    fn new(id: u32, seed: u32, day: u32) -> Self {
        Self {
            id,
            aim: hash(seed ^ id.wrapping_mul(919)) as usize % 4,
            energy: 3,
            belief: [0; 4],
            helped: [0; 4],
            goal: 3,
            successes: 0,
            changes: 0,
            joined: day,
            diary: vec![],
            appeal: None,
        }
    }
    fn choose(
        &self,
        day: u32,
        need: [i32; 4],
        trade: usize,
        kin: bool,
        peer: Option<(u32, usize)>,
        counsel:Option<usize>,
    ) -> Entry {
        let suggested = self.appeal.filter(|&(_, until)| day <= until).map(|p| p.0);
        let mut entry = Entry {
            day,
            job: REST,
            why: if self.energy == 0 { 6 } else { 7 },
            target: None,
            done: false,
            peer,
            suggested,
            counsel,
        };
        if counsel==Some(8) {entry.why=10;return entry;}
        if self.energy == 0 {
            return entry;
        }
        let mut best = 0;
        for j in 0..4 {
            if need[j] == 0 {
                continue;
            }
            if entry.job == REST {
                entry.why = 8;
            }
            let scores = [
                need[j],
                if self.aim == j { 6 } else { 0 },
                i32::from(self.belief[j]),
                if peer.is_some_and(|(_, n)| n == j) {
                    5
                } else {
                    0
                },
                if suggested == Some(j) { 9 } else { 0 },
                if matches!((trade, j), (0, 0) | (2, 1) | (1, 2) | (3, 3)) || (kin && j == 1) {
                    4
                } else {
                    0
                },
            ];
            let bias=if counsel==Some(j){8}else if counsel==Some(j+4){-12}else{0};
            let score = scores.iter().sum::<i32>()+bias;
            if score > best {
                best = score;
                entry.job = j;
                entry.why = (0..6).max_by_key(|&i| scores[i]).unwrap();
                if bias>scores[entry.why]{entry.why=9;}
            }
        }
        entry
    }
    fn finish(&mut self, e: Entry) {
        let n = e.job;
        // An inactive trade loses one point of discouragement per dawn.
        for (j, b) in self.belief.iter_mut().enumerate() {
            if j != n && *b < 0 {
                *b += 1;
            }
        }
        if n < 4 {
            self.energy -= 1;
            self.belief[n] = (self.belief[n] + if e.done { 2 } else { -3 }).clamp(-7, 7);
            if e.done {
                self.helped[n] += 1;
                if n == self.aim {
                    self.successes += 1;
                }
            }
            if self.successes == self.goal || (n == self.aim && self.belief[n] <= -5) {
                self.changes += 1;
                self.successes = 0;
                self.goal = 3 + self.changes.min(4);
                self.aim = (1..=3)
                    .map(|i| (self.aim + i) % 4)
                    .max_by_key(|&j| self.belief[j])
                    .unwrap();
            }
        } else {
            self.energy = (self.energy + 2).min(3)
        }
        if self.appeal.is_some_and(|(_, until)| until <= e.day) {
            self.appeal = None
        }
        if self.diary.len() == 6 {
            self.diary.remove(0);
        }
        self.diary.push(e);
    }
    fn valid(&self, day: u32, end: u32) -> bool {
        let count = day.saturating_sub(self.joined) + 1;
        self.id < end
            && self.aim < 4
            && self.energy <= 3
            && self.joined > 0
            && self.joined <= day
            && self.goal == 3 + self.changes.min(4)
            && self.successes < self.goal
            && self.changes <= count
            && self.belief.iter().all(|x| x.unsigned_abs() <= 7)
            && self.helped.iter().map(|&v| u64::from(v)).sum::<u64>() <= u64::from(count)
            && self
                .appeal
                .map_or(true, |(n, d)| n < 4 && d > day && d <= day + 3)
            && self.diary.len() == count.min(6) as usize
            && self.diary.iter().rev().enumerate().all(|(i, e)| {
                e.day == day - i as u32
                    && e.job <= REST
                    && e.why < 11
                    && e.counsel.map_or(true,|n|n<=8)
                    && (e.why!=9||e.counsel==Some(e.job))
                    && (e.why==10)==(e.counsel==Some(8))
                    && (e.why != 3 || e.peer.is_some_and(|(_, n)| n == e.job))
                    && (e.why != 4 || e.suggested == Some(e.job))
                    && matches!(e.why,6..=8|10) == (e.job == REST)
                    && e.suggested.map_or(true, |n| n < 4)
                    && e.peer
                        .map_or(true, |(id, n)| id < end && id != self.id && n < 4)
                    && e.done == e.target.is_some()
                    && e.target.map_or(true, |t| match e.job {
                        0 | 1 => t < 5,
                        2 | 3 => t < end && t != self.id,
                        _ => false,
                    })
            })
    }
}
impl Society {
    pub(super) fn valid_circle(&self, c: &Villages, schema: u32) -> bool {
        if self.circle.is_empty() {
            return true;
        }
        if schema < 26 || self.circle.len() > 5 * SEATS {
            return false;
        }
        let mut seen = std::collections::HashSet::new();
        let end = self.memorial.count + c.residents.len() as u32;
        self.circle.iter().all(|m| {
            m.valid(self.era.day, end)
                && (schema>=41||m.diary.iter().all(|e|e.counsel.is_none()))
                && seen.insert(m.id)
                && self
                    .memorial
                    .index(m.id)
                    .and_then(|i| c.residents.get(i))
                    .is_some_and(|r| !r.dead && r.child.is_none())
        })
    }
    pub(super) fn suggest(&mut self, number: u32, task: usize) -> bool {
        if task >= 4 {
            return false;
        }
        let Some(m) = self
            .circle
            .iter_mut()
            .find(|m| m.id == number && m.appeal.is_none())
        else {
            return false;
        };
        m.appeal = Some((task, self.era.day + 3));
        true
    }
    // Schedule once, before both staffed and voluntary care see the queue.
    pub(super) fn checkups(&self, towns: &[Town; 5], ports: &mut [Port; 5]) {
        for (k, t) in towns.iter().enumerate() {
            if t.residents >= 12
                && ports[k].patients == 0
                && (self.era.day + k as u32) % 5 == 0
                && t.output.iter().sum::<u32>() >= 8
            {
                // Larger wards share a visit but each patient is counted once.
                ports[k].patients = 1 + t.residents / 36;
            }
        }
    }
    pub(super) fn volunteer(
        &mut self,
        c: &mut Villages,
        towns: &mut [Town; 5],
        ports: &mut [Port; 5],
        t: u64,
        seed: u32,
    ) {
        let day = self.era.day;
        let mut past = std::collections::BTreeMap::new();
        for m in std::mem::take(&mut self.circle) {
            past.insert(m.id, m);
        }
        let mut disputes = vec![None; c.residents.len()];
        for (j, tie) in self.ties.iter().enumerate() {
            if tie.trust.iter().any(|&x| x <= -4)
                && tie.peace <= t
                && c.residents[tie.a].home == c.residents[tie.b].home
            {
                disputes[tie.a] = Some(j);
                disputes[tie.b] = Some(j);
            }
        }
        let reserve: [u32; 5] = std::array::from_fn(|k| 2 * (1 + towns[k].residents / 8));
        // Small settlements also need a working stock to receive migrants.
        let target = reserve.map(|n| n.max(18));
        // A volunteer who moves keeps their diary. Only vacated seats
        // are filled. Initial recruitment is limited to 12 per port.
        let mut seats = 5 * SEATS;
        for (i, r) in c.residents.iter().enumerate() {
            if !r.dead && past.contains_key(&self.memorial.number(i)) {
                seats -= 1
            }
        }
        let mut plans = vec![];
        for k in 0..5 {
            let mut adults: Vec<_> = c
                .residents
                .iter()
                .enumerate()
                .filter(|(_, r)| r.home == k && !r.dead && r.child.is_none())
                .map(|(i, _)| i)
                .collect();
            adults.sort_by_key(|&i| {
                (
                    !past.contains_key(&self.memorial.number(i)),
                    self.memorial.number(i),
                )
            });
            let port = &ports[k];
            let dest = (0..5)
                .filter(|&h| k != h && ports[h].route && ports[h].stock[0] < target[h])
                .min_by_key(|&h| ports[h].stock[0]);
            let mut pupil = [None; 4];
            for &i in &adults {
                let r = &c.residents[i];
                if r.age < 64 && r.experience < 10 {
                    pupil[r.job] = Some(i)
                }
            }
            let incumbents = adults
                .iter()
                .take_while(|&&i| past.contains_key(&self.memorial.number(i)))
                .count();
            let recruit = SEATS
                .saturating_sub(incumbents)
                .min(seats)
                .min(adults.len() - incumbents);
            seats -= recruit;
            adults.truncate(incumbents + recruit);
            let len = adults.len();
            if len == 0 {
                continue;
            }
            adults.rotate_left(day as usize % len);
            for i in adults {
                let r = &c.residents[i];
                let id = self.memorial.number(i);
                let m = past
                    .get(&id)
                    .cloned()
                    .unwrap_or_else(|| Volunteer::new(id, seed, day));
                let peer = [
                    r.friend.filter(|_| r.rapport >= 3),
                    self.citizens[i].partner,
                ]
                .into_iter()
                .flatten()
                .filter(|&j| !c.residents[j].dead)
                .find_map(|j| {
                    let x = past.get(&self.memorial.number(j))?;
                    let e = x.diary.last()?;
                    e.done.then_some((x.id, e.job))
                });
                let need = [
                    if dest.is_some() && port.route && port.stock[0] >= target[k] + 6 {
                        6
                    } else {
                        0
                    },
                    if port.patients > 0 && port.stock[2] > 3 {
                        3 + port.patients.min(10) as i32
                    } else {
                        0
                    },
                    if pupil[r.job].is_some() && r.experience >= 10 {
                        4
                    } else {
                        0
                    },
                    if disputes[i].is_some() { 5 } else { 0 },
                ];
                let e = m.choose(day, need, r.job, self.citizens[i].dependents > 0, peer,self.questions.advice(id,day));
                plans.push((k, i, m, e, dest, pupil[r.job]));
            }
        }
        let mut used = [[false; 4]; 5];
        for (k, i, mut m, mut e, dest, pupil) in plans {
            let n = e.job;
            if n < 4 && !used[k][n] {
                e.target = match n {
                    0 => dest
                        .filter(|&h| {
                            ports[k].stock[0] >= target[k] + 6 && ports[h].stock[0] < target[h]
                        })
                        .map(|h| {
                            ports[k].stock[0] -= 2;
                            ports[h].stock[0] += 2;
                            c.districts[k].sent += 1;
                            c.districts[h].received += 1;
                            h as u32
                        }),
                    1 if ports[k].patients > 0 && ports[k].stock[2] > 3 => {
                        let p = &mut ports[k];
                        p.stock[2] -= 1;
                        p.spent[2] += 1;
                        p.treat(1);
                        Some(k as u32)
                    }
                    2 => pupil.filter(|&j| c.residents[j].experience < 10).map(|j| {
                        c.residents[j].experience += 1;
                        self.memorial.number(j)
                    }),
                    3 => disputes[i].and_then(|j| {
                        let link = &mut self.ties[j];
                        if link.peace > t {
                            return None;
                        }
                        for v in &mut link.trust {
                            *v = (*v + 4).min(20)
                        }
                        link.peace = t + 2 * DAY;
                        Some(
                            self.memorial
                                .number(if link.a == i { link.b } else { link.a }),
                        )
                    }),
                    _ => None,
                };
                e.done = e.target.is_some();
                used[k][n] = e.done;
            }
            m.finish(e);
            self.circle.push(m)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn experience_and_a_trusted_peer_can_both_change_the_same_decision() {
        let mut m = Volunteer::new(2, 741, 1);
        m.aim = 3;
        let need = [6, 5, 0, 0];
        let decide = |m: &Volunteer, peer| m.choose(2, need, 1, false, peer,None).job;
        assert_eq!(decide(&m, None), 0);
        assert_eq!(decide(&m, Some((7, 1))), 1);
        let blocked = m.choose(1, need, 1, false, None,None);
        m.finish(blocked);
        assert_eq!(decide(&m, None), 1);
        m.appeal = Some((0, 4));
        assert_eq!(decide(&m, None), 0);
        assert_eq!(m.choose(5, need, 1, false, None,None).job, 1);
        assert_eq!(m.choose(3, [0, 5, 0, 0], 1, false, None,None).job, 1);
        m.energy = 0;
        assert_eq!(decide(&m, None), REST);
        for day in 5..=11 {
            m.finish(m.choose(day, [0; 4], 1, false, None,None));
        }
        assert_eq!(m.belief[0], 0);
        assert_eq!(decide(&m, None), 0);
    }
    #[test]
    fn shared_stocks_and_clinics_are_not_double_spent() {
        let mut g = super::super::tests::world(19);
        let v = g.voyage.as_mut().unwrap();
        let l = v.living.as_mut().unwrap();
        let c = l.villages.as_mut().unwrap();
        let mut s = c.society.take().unwrap();
        s.era.day = 1;
        for (k, p) in v.ports.iter_mut().enumerate() {
            p.stock[0] = if k == 0 { 16 } else { 30 };
            p.route = true;
            p.stock[2] = 6;
            p.patients = 2;
        }
        s.volunteer(c, &mut l.towns, &mut v.ports, DAY, 19);
        assert_eq!(v.ports.iter().map(|p| p.stock[0]).sum::<u32>(), 136);
        assert_eq!(v.ports[0].stock[0], 18);
        for p in &v.ports {
            assert_eq!(p.stock[2], 5);
            assert_eq!(p.patients, 1);
            assert_eq!(p.spent[2], 1);
        }
        assert_eq!(s.circle.iter().filter(|m| m.diary[0].done).count(), 6);
        assert!(s.valid_circle(c, 26));
    }
}
