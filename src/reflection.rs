//! First-hand freight outcomes and time-limited recommendations. No authored
//! strings, future prices or other travelers' private plans enter this record.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Lane {
    pub from: usize,
    pub to: usize,
    pub good: usize,
}
impl Lane {
    fn valid(self) -> bool {
        self.from < 5 && self.to < 5 && self.from != self.to && self.good < 4
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Lesson {
    lane: Lane,
    count: u32,
    score: i32,
    last: i32,
    rough: bool,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Tip {
    peer: usize,
    tick: u64,
    lane: Lane,
    positive: bool,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Choice {
    tick: u64,
    lane: Lane,
    baseline: Lane,
    margin: i32,
    personal: i32,
    shared: i32,
    peer: Option<usize>,
    result: Option<i32>,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub(super) struct Journal {
    lessons: Vec<Lesson>,
    tip: Option<Tip>,
    choice: Option<Choice>,
    credibility: [i8; 3],
    sent: u32,
    heard: u32,
    pub(super) changed: u32,
    checked: u32,
    correct: u32,
    #[serde(default)]
    last_sent: u64,
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Candidate {
    pub lane: Lane,
    pub margin: i32,
    pub base: i32,
    personal: i32,
    shared: i32,
    peer: Option<usize>,
}
#[derive(Default)]
pub(super) struct Deliberation {
    baseline: Option<Candidate>,
    selected: Option<Candidate>,
}
impl Candidate {
    fn score(self) -> i32 {
        self.base + self.personal + self.shared
    }
}
impl Deliberation {
    pub(super) fn consider(&mut self, c: Candidate) -> bool {
        // Non-viable trades cannot be made viable by second-hand opinion.
        if c.base <= 0 {
            return false;
        }
        if self.baseline.map_or(true, |b| c.base > b.base) {
            self.baseline = Some(c);
        }
        if c.score() > self.selected.map_or(0, Candidate::score) {
            self.selected = Some(c);
            return true;
        }
        false
    }
    pub(super) fn commit(self, journal: &mut Journal, tick: u64) {
        if let (Some(b), Some(c)) = (self.baseline, self.selected) {
            journal.changed = journal.changed.saturating_add(u32::from(c.lane != b.lane));
            journal.choice = Some(Choice {
                tick,
                lane: c.lane,
                baseline: b.lane,
                margin: c.margin,
                personal: c.personal,
                shared: c.shared,
                peer: c.peer,
                result: None,
            });
        }
    }
}
impl Journal {
    fn valid(&self, i: usize, tick: u64) -> bool {
        self.lessons.len() <= 12
            && self.lessons.iter().enumerate().all(|(n, l)| {
                l.lane.valid()
                    && l.count > 0
                    && l.score.unsigned_abs() <= 12
                    && l.last.unsigned_abs() <= 200
                    && !self.lessons[..n].iter().any(|prev| prev.lane == l.lane)
            })
            && self.credibility.iter().all(|v| v.unsigned_abs() <= 4)
            && self.credibility[i] == 0
            && self.correct <= self.checked
            && self.last_sent <= tick
            && self.tip.map_or(true, |t| {
                t.tick <= tick && t.lane.valid() && t.peer < 3 && t.peer != i
            })
            && self.choice.map_or(true, |c| {
                c.tick <= tick
                    && c.lane.valid()
                    && c.baseline.valid()
                    && c.margin.unsigned_abs() <= 200
                    && c.personal.unsigned_abs() <= 12
                    && c.shared.unsigned_abs() <= 5
                    && c.result.map_or(true, |m| m.unsigned_abs() <= 200)
                    && c.peer.is_some() == (c.shared != 0)
                    && c.peer.map_or(true, |j| j < 3 && j != i)
            })
    }
    pub(super) fn assess(
        &self,
        lane: Lane,
        margin: i32,
        base: i32,
        nature: &str,
        tick: u64,
        trust: &[i16; 3],
    ) -> Candidate {
        let personal = self.lessons.iter().find(|l| l.lane == lane).map_or(0, |l| {
            let risk = match nature {
                "谨慎" if l.rough => 5,
                "好奇" if l.count > 2 => 2,
                "精明" if l.last < 1 => 3,
                _ => 0,
            };
            (l.score / 2 - risk).clamp(-12, 12)
        });
        let mut c = Candidate {
            lane,
            margin,
            base,
            personal,
            shared: 0,
            peer: None,
        };
        if let Some(t) = self
            .tip
            .filter(|t| t.lane == lane && tick.saturating_sub(t.tick) < 720)
        {
            let weight = (2
                + i32::from(self.credibility[t.peer])
                + i32::from(trust[t.peer]).clamp(-6, 6) / 3)
                .clamp(0, 5);
            if weight > 0 && trust[t.peer] >= 0 {
                c.peer = Some(t.peer);
                c.shared = if t.positive { weight } else { -weight };
            }
        }
        c
    }
    pub(super) fn settle(&mut self, lane: Lane, margin: i32, rough: bool) {
        // Older saves can contain freight that set sail before journals existed.
        let mut lesson = self
            .lessons
            .iter()
            .position(|l| l.lane == lane)
            .map(|p| self.lessons.remove(p))
            .unwrap_or(Lesson {
                lane,
                count: 0,
                score: 0,
                last: 0,
                rough: false,
            });
        lesson.count = lesson.count.saturating_add(1);
        lesson.score =
            (lesson.score * 3 / 4 + margin.clamp(-5, 5) - if rough { 2 } else { 0 }).clamp(-12, 12);
        lesson.rough = rough;
        lesson.last = margin;
        self.lessons.insert(0, lesson);
        self.lessons.truncate(12);
        if let Some(c) = self
            .choice
            .as_mut()
            .filter(|c| c.lane == lane && c.result.is_none())
        {
            c.result = Some(margin);
            if let Some(peer) = c.peer {
                let right = (c.shared > 0) == (margin > 0);
                self.checked = self.checked.saturating_add(1);
                self.correct = self.correct.saturating_add(u32::from(right));
                self.credibility[peer] =
                    (self.credibility[peer] + if right { 1 } else { -1 }).clamp(-4, 4);
            }
        }
    }
    fn inherit(&self) -> Self {
        let mut next = self.clone();
        next.tip = None;
        next.choice = None;
        next.last_sent = 0;
        for l in &mut next.lessons {
            l.score /= 2;
            l.rough = false;
        }
        next
    }
    fn summary(&self, tick: u64) -> String {
        let mut s = String::new();
        for l in self.lessons.iter().take(2) {
            s.push_str(&format!(
                " 商队{}→{}{}净{}，经验{:+}。",
                l.lane.from + 1,
                l.lane.to + 1,
                ["粮", "木", "药", "铜"][l.lane.good],
                l.last,
                l.score
            ));
        }
        if let Some(t) = self.tip.filter(|t| tick.saturating_sub(t.tick) < 720) {
            s.push_str(&format!(
                " 旅人{}称{}→{}运{}{}，过去核验信用{:+}，仅供参考。",
                t.peer + 1,
                t.lane.from + 1,
                t.lane.to + 1,
                ["粮", "木", "药", "铜"][t.lane.good],
                if t.positive { "盈利" } else { "未盈利" },
                self.credibility[t.peer]
            ));
        }
        s
    }
}
impl Living {
    pub(super) fn journals_valid(&self, tick: u64) -> bool {
        self.journals.iter().enumerate().all(|(i, j)| {
            j.valid(i, tick)
                && j.choice.map_or(true, |c| {
                    c.result.is_some()
                        || self.convoys.iter().any(|ship| {
                            ship.owner == i
                                && ship.start == c.tick
                                && c.lane
                                    == Lane {
                                        from: ship.from,
                                        to: ship.to,
                                        good: ship.good,
                                    }
                        })
                })
        })
    }
    pub(super) fn inherit_journals(&mut self, prior: &Self) {
        self.journals = std::array::from_fn(|i| prior.journals[i].inherit());
    }
    // One new first-hand report per sender per dawn. Never relay a rumor.
    pub(super) fn correspond(&mut self, v: &Voyage, tick: u64) {
        let mut delivered = [false; 3];
        for offset in 0..3 {
            let i = ((tick / 360) as usize + offset) % 3;
            let me = &self.journals[i];
            let Some(c) = me.choice.filter(|c| {
                c.result.is_some() && c.tick > me.last_sent && tick.saturating_sub(c.tick) < 720
            }) else {
                continue;
            };
            let Some(peer) = (0..3)
                .filter(|&j| j != i && !delivered[j] && v.people[i].trust[j] >= 0)
                .max_by_key(|&j| {
                    (
                        v.people[i].trust[j],
                        std::cmp::Reverse(self.journals[j].heard),
                    )
                })
            else {
                continue;
            };
            delivered[peer] = true;
            let src = &mut self.journals[i];
            src.last_sent = c.tick;
            src.sent = src.sent.saturating_add(1);
            let dest = &mut self.journals[peer];
            dest.tip = Some(Tip {
                peer: i,
                tick,
                lane: c.lane,
                positive: c.result.unwrap() > 0,
            });
            dest.heard = dest.heard.saturating_add(1);
        }
    }
}
impl Voyage {
    pub fn trade_reflection(&self, i: usize, tick: u64) -> String {
        self.living
            .as_ref()
            .and_then(|l| l.journals.get(i))
            .map_or_else(String::new, |j| j.summary(tick))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{calling::Calling, storage};
    const A: Lane = Lane {
        from: 1,
        to: 2,
        good: 1,
    };
    const B: Lane = Lane {
        from: 1,
        to: 3,
        good: 1,
    };
    fn pick(j: &mut Journal, nature: &str, t: u64) {
        let mut d = Deliberation::default();
        d.consider(j.assess(A, 3, 10, nature, t, &[0; 3]));
        d.consider(j.assess(B, 2, 9, nature, t, &[0; 3]));
        d.commit(j, t);
    }
    #[test]
    fn personality_changes_the_same_choice() {
        let mut j = Journal::default();
        j.settle(A, 3, true);
        let mut merchant = j.clone();
        pick(&mut j, "谨慎", 360);
        pick(&mut merchant, "精明", 360);
        assert_eq!(j.choice.unwrap().baseline, A);
        assert_eq!(j.choice.unwrap().lane, B);
        assert_eq!(merchant.choice.unwrap().lane, A);
        assert_eq!(j.changed, 1);
        assert_eq!(merchant.changed, 0);
        let mut d = Deliberation::default();
        assert!(!d.consider(merchant.assess(A, 0, 0, "精明", 360, &[0; 3])));
    }
    #[test]
    fn rumor_expires_and_cannot_create_income_or_double_credit() {
        let mut j = Journal::default();
        j.tip = Some(Tip {
            peer: 2,
            tick: 360,
            lane: B,
            positive: true,
        });
        let mut aged = j.clone();
        assert_eq!(j.assess(B, 2, 9, "精明", 420, &[0, 0, -1]).shared, 0);
        pick(&mut j, "精明", 420);
        assert_eq!(j.choice.unwrap().lane, B);
        assert_eq!(j.checked, 0);
        j.settle(B, -2, false);
        j.settle(B, -2, false);
        assert_eq!((j.checked, j.correct, j.credibility[2]), (1, 0, -1));
        pick(&mut aged, "精明", 1080);
        assert_eq!(aged.choice.unwrap().lane, A);
        assert!(aged.summary(1080).is_empty());
        let heir = j.inherit();
        assert!(heir.choice.is_none() && heir.tip.is_none());
        assert_eq!(heir.lessons[0].score, j.lessons[0].score / 2);
        assert_eq!(heir.credibility[2], -1);
    }
    #[test]
    fn retained_reports_and_malformed_saves() {
        let mut g = Game::new(741);
        g.schema = storage::LATEST;
        let mut v = Voyage::new("routes".into(), true, 1);
        v.callings = Some([0, 1, 2].map(Calling::new));
        v.harbors = Some(Default::default());
        v.start_living(&g);
        g.voyage = Some(v);
        let mut old = serde_json::json!(&g);
        old["schema"] = 23.into();
        old["voyage"]["living"]
            .as_object_mut()
            .unwrap()
            .remove("journals");
        g = storage::decode(&serde_json::to_vec(&old).unwrap()).unwrap();
        assert!(g.voyage.as_ref().unwrap().trade_reflection(0, 0).is_empty());
        for _ in 0..5400 {
            g.step();
        }
        let v = g.voyage.as_ref().unwrap();
        let js = &v.living.as_ref().unwrap().journals;
        let sent = js.iter().map(|j| j.sent).sum::<u32>();
        assert!(sent > 0);
        assert_eq!(sent, js.iter().map(|j| j.heard).sum::<u32>());
        let index = js.iter().position(|j| !j.lessons.is_empty()).unwrap();
        assert!(crate::agents::View::build(&g, index, 0, true)
            .observation
            .contains("净"));
        let saved = serde_json::to_vec(&g).unwrap();
        let copy = storage::decode(&saved).unwrap();
        assert_eq!(
            v.trade_reflection(index, g.tick),
            copy.voyage.unwrap().trade_reflection(index, g.tick)
        );
        let mut bad = serde_json::json!(&g);
        bad["voyage"]["living"]["journals"][index]["lessons"][0]["lane"]["good"] = 4.into();
        assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
        println!(
            "5400 ticks reports={sent}, changes={}, checked={}",
            js.iter().map(|j| j.changed).sum::<u32>(),
            js.iter().map(|j| j.checked).sum::<u32>()
        );
    }
}
