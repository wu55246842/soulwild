//! A resident asks about a real shift from their last six mornings.
//! Advice alters priorities, never creates a demand, a resource or a reserved seat.
use super::*;

const COUNT: usize = 24;
const KEEP: usize = 12;
// diary condition, duty, advice A, advice B. 0..3 encourage a duty,
// 4..7 scale back a duty, 8 take a morning off (two after exhaustion), 9 focus on own ambition.
const SCENES: [[usize; 4]; COUNT] = [
    [0, 0, 0, 2],
    [0, 1, 1, 8],
    [0, 2, 2, 6],
    [0, 3, 3, 1],
    [1, 0, 4, 1],
    [1, 1, 5, 2],
    [1, 2, 6, 0],
    [1, 3, 7, 8],
    [2, 0, 8, 4],
    [2, 1, 8, 0],
    [2, 2, 8, 9],
    [2, 3, 8, 2],
    [3, 0, 0, 3],
    [3, 1, 1, 2],
    [3, 2, 2, 1],
    [3, 3, 3, 0],
    [4, 0, 9, 4],
    [4, 1, 9, 5],
    [4, 2, 9, 6],
    [4, 3, 9, 7],
    [5, 0, 0, 8],
    [5, 1, 1, 3],
    [5, 2, 2, 8],
    [5, 3, 3, 8],
];

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub(in crate::living::village::society) struct Questions {
    serial: u32,
    offered: [u32; COUNT],
    answers: [u32; 2],
    open: Option<Question>,
    log: Vec<Question>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Question {
    serial: u32,
    topic: usize,
    person: u32,
    home: usize,
    day: u32,
    source: u32,
    peer: Option<u32>,
    aim: usize,
    answer: Option<(usize, u32)>,
    // One actual diary receipt per following dawn. No row for an expired question.
    follow: Vec<(usize, bool, usize)>,
    left: bool,
}
impl Question {
    fn expiry(&self) -> u32 {
        self.answer.map_or(self.day, |(_, d)| d) + 3
    }
    fn valid(&self, day: u32, end: u32, current: bool) -> bool {
        if self.topic >= COUNT
            || self.person >= end
            || self.home >= 5
            || self.day < 6
            || self.day > day
            || self.aim >= 4
            || self.source > self.day
            || self.source <= self.day - 6
            || self.follow.len() > 3
            || self.peer.is_some_and(|p| p >= end || p == self.person)
            || self.peer.is_some() != (self.topic / 4 == 3)
            || (self.topic / 4 == 5 && self.aim != self.topic % 4)
            || self.follow.iter().any(|&(j, ok, why)| {
                j > REST || ok && j == REST || why > 10 || matches!(why, 6..=8 | 10) != (j == REST)
            })
        {
            return false;
        }
        let started = if let Some((choice, d)) = self.answer {
            if choice > 1 || d < self.day || d >= self.day + 3 || d > day {
                return false;
            }
            if self.left {
                if self.follow.len() as u32 >= (day - d).min(3) {
                    return false;
                }
            } else if self.follow.len() as u32 != (day - d).min(3) {
                return false;
            }
            d
        } else {
            if !self.follow.is_empty() {
                return false;
            }
            self.day
        };
        if self.left {
            return !current && day > started;
        }
        current == (day < self.expiry())
    }
    fn advice(&self, person: u32, day: u32) -> Option<usize> {
        let (choice, issued) = self.answer?;
        if self.person != person || day <= issued || day > issued + 3 {
            return None;
        }
        let rule = SCENES[self.topic][2 + choice];
        match rule {
            8 if day > issued + if self.topic / 4 == 2 { 2 } else { 1 } => None,
            9 => Some(self.aim),
            _ => Some(rule),
        }
    }
}
impl Questions {
    pub(in crate::living::village::society) fn empty(&self) -> bool {
        self.serial == 0
    }
    pub(in crate::living::village::society) fn valid(
        &self,
        day: u32,
        end: u32,
        schema: u32,
        people: &[Volunteer],
    ) -> bool {
        if day > 10_000_000
            || schema < 41 && !self.empty()
            || self.serial > (day.saturating_sub(2)) / 4
            || self.offered.iter().map(|&x| u64::from(x)).sum::<u64>() != u64::from(self.serial)
            || self.serial < u32::from(self.open.is_some())
            || self.log.len() != (self.serial as usize - usize::from(self.open.is_some())).min(KEEP)
            || self.answers.iter().map(|&x| u64::from(x)).sum::<u64>() > u64::from(self.serial)
        {
            return false;
        }
        let mut counts = self.offered;
        let mut answered = self.answers;
        let before = self.serial - self.log.len() as u32 - u32::from(self.open.is_some());
        let mut earliest = 6 + 4 * before;
        for (i, q) in self.log.iter().chain(&self.open).enumerate() {
            let current = i == self.log.len();
            if q.serial != before + i as u32 + 1
                || q.day < earliest
                || !q.valid(day, end, current)
                || counts[q.topic] == 0
            {
                return false;
            }
            counts[q.topic] -= 1;
            if let Some((n, _)) = q.answer {
                if answered[n] == 0 {
                    return false;
                }
                answered[n] -= 1;
            }
            if current {
                let Some(m) = people.iter().find(|m| m.id == q.person) else {
                    return false;
                };
                if m.joined > q.day - 5 {
                    return false;
                }
                if q.day == day && (m.aim != q.aim || m.source(q.topic) != Some((q.source, q.peer)))
                {
                    return false;
                }
                if let Some((_, d)) = q.answer {
                    if !m
                        .diary
                        .iter()
                        .filter(|e| e.day > d)
                        .filter(|e| e.counsel == q.advice(q.person, e.day))
                        .map(|e| (e.job, e.done, e.why))
                        .eq(q.follow.iter().copied())
                    {
                        return false;
                    }
                }
            }
            earliest = (q.day + 4).max(if q.left { 0 } else { q.expiry() });
        }
        answered.iter().sum::<u32>() <= before
    }
    pub(in crate::living::village::society) fn reply(
        &mut self,
        day: u32,
        serial: u32,
        choice: usize,
    ) -> bool {
        let Some(q) = self.open.as_mut() else {
            return false;
        };
        if serial != q.serial || choice > 1 || q.answer.is_some() || day < q.day || day >= q.day + 3
        {
            return false;
        }
        q.answer = Some((choice, day));
        self.answers[choice] += 1;
        true
    }
    pub(super) fn advice(&self, person: u32, day: u32) -> Option<usize> {
        self.open.as_ref()?.advice(person, day)
    }
    fn settle(&mut self, people: &[Volunteer], day: u32) {
        let Some(q) = self.open.as_mut() else { return };
        if let Some(m) = people.iter().find(|m| m.id == q.person) {
            if q.answer.is_some() {
                let e = m.diary.last().unwrap();
                q.follow.push((e.job, e.done, e.why));
            }
            if day < q.expiry() {
                return;
            }
        } else {
            q.left = true
        }
        if self.log.len() == KEEP {
            self.log.remove(0);
        }
        self.log.push(self.open.take().unwrap());
    }
}
impl Volunteer {
    fn source(&self, topic: usize) -> Option<(u32, Option<u32>)> {
        let [case, job, _, _] = SCENES[topic];
        if self.diary.len() != 6 {
            return None;
        }
        let mut shifts = self.diary.iter().rev().filter(|e| e.job == job);
        let event = match case {
            0 => shifts.find(|e| e.done)?,
            1 => shifts.find(|e| !e.done)?,
            2 => {
                if self.energy != 0 {
                    return None;
                }
                self.diary.last().filter(|e| e.job == job)?
            }
            3 => {
                let e = self
                    .diary
                    .iter()
                    .rev()
                    .find(|e| e.peer.is_some_and(|(_, j)| j == job))?;
                return Some((e.day, Some(e.peer?.0)));
            }
            4 => {
                let e = shifts.next()?;
                shifts.next()?;
                e
            }
            _ => {
                if self.aim != job {
                    return None;
                }
                shifts.next()?
            }
        };
        Some((event.day, None))
    }
}
impl Society {
    pub(in crate::living::village::society) fn ask_neighbors(&mut self, c: &Villages, seed: u32) {
        let day = self.era.day;
        let b = &mut self.questions;
        b.settle(&self.circle, day);
        if day < 6 || b.open.is_some() || b.log.last().is_some_and(|q| q.day + 4 > day) {
            return;
        }
        let mut best = None;
        let mut top = None;
        for m in &self.circle {
            for topic in 0..COUNT {
                let Some((source, peer)) = m.source(topic) else {
                    continue;
                };
                let repeat = b.log.iter().rev().take(4).any(|q| q.person == m.id);
                let rank = (
                    b.offered[topic],
                    repeat,
                    hash(seed ^ m.id.wrapping_mul(7919) ^ day.wrapping_mul(41) ^ topic as u32),
                );
                if top.is_some_and(|r| r <= rank) {
                    continue;
                }
                top = Some(rank);
                let home = c.residents[self.memorial.index(m.id).unwrap()].home;
                best = Some(Question {
                    serial: b.serial + 1,
                    topic,
                    person: m.id,
                    home,
                    day,
                    source,
                    peer,
                    aim: m.aim,
                    answer: None,
                    follow: vec![],
                    left: false,
                });
            }
        }
        if let Some(q) = best {
            b.serial += 1;
            b.offered[q.topic] += 1;
            b.open = Some(q);
        }
    }
    pub(in crate::living::village) fn question_rules(&self) -> [[usize; 4]; COUNT] {
        SCENES
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::world;
    use super::*;
    use crate::storage;
    #[test]
    fn question_deadline_departure_and_corrupt_receipts() {
        let mut g = world(741);
        for _ in 0..DAY * 6 {
            g.step()
        }
        let s = g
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
        let mut book = s.questions.clone();
        let q = book.open.clone().unwrap();
        assert_eq!(q.serial, 1);
        assert!(!book.reply(9, 1, 0));
        assert!(book.reply(8, 1, 0));
        assert!(!book.reply(8, 1, 1));
        assert_eq!(book.advice(q.person, 8), None);
        assert!(book.advice(q.person, 9).is_some());
        assert!(book.advice(q.person + 1, 9).is_none());
        book.settle(&[], 9);
        assert!(book.open.is_none() && book.log[0].left);
        assert!(book.valid(9, 10000, 41, &[]));
        for (field, x) in [
            ("serial", json!(0)),
            ("topic", json!(24)),
            ("source", json!(0)),
            ("person", json!(u32::MAX)),
            ("peer", json!(q.person)),
            ("day", json!(7)),
            ("answer", json!([2, 6])),
            ("follow", json!([[2, true, 1]])),
            ("left", json!(true)),
        ] {
            let mut raw = json!(g);
            raw["voyage"]["living"]["villages"]["society"]["questions"]["open"][field] = x;
            assert!(
                storage::decode(&serde_json::to_vec(&raw).unwrap()).is_err(),
                "{field}"
            );
        }
        let mut old = json!(g);
        old["schema"] = json!(40);
        assert!(storage::decode(&serde_json::to_vec(&old).unwrap()).is_err());
        for _ in 0..DAY * 3 {
            g.step()
        }
        let s = g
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
        assert!(s.questions.open.is_none());
        assert!(s.questions.log[0].answer.is_none());
        assert!(s.questions.log[0].follow.is_empty());
    }
}
