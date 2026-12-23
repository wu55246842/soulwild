//! The green sun. Five optional, once-per-season decisions. The crew's signed
//! opinions survive later edits to their personalities. No network is involved.
use super::*;
use serde_json::{json, Value};

const AFTER: [u8; 5] = [2, 8, 12, 16, 24];
const PORTS: [[usize; 2]; 5] = [[1, 0], [1, 0], [1, 3], [3, 4], [1, 0]];
// The left course stays with the shore. The right course sails further.
const LEAN: [[i8; 5]; 5] = [
    [-2, 2, 1, -2, 1],
    [-1, 1, 1, -2, 2],
    [-2, 1, 2, -1, 1],
    [-1, 2, 2, -2, -1],
    [-2, 1, 1, -1, 2],
];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Album {
    entries: Vec<Letter>,
    inherited: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Letter {
    tick: u64,
    nature: [u8; 3],
    votes: [u8; 3],
    choice: u8,
    result: u8,
}
#[derive(Serialize)]
struct Voice {
    nature: u8,
    lean: i8,
    memory: i8,
    story: i8,
    vote: u8,
}

fn portrait(g: &Game) -> [u8; 3] {
    std::array::from_fn(|i| {
        crate::sim::TRAITS
            .iter()
            .position(|&name| name == g.agents[i].mind.nature)
            .unwrap_or(2) as u8
    })
}

fn vote(v: &Voyage, past: &[Letter], nature: [u8; 3]) -> Option<[Voice; 3]> {
    let n = past.len();
    let gate = *AFTER.get(n)?;
    if v.history.get(gate as usize - 1)?.event != gate || nature.iter().any(|&t| t >= 5) {
        return None;
    }
    let story = match n {
        0 => {
            if v.history[1].choice == 0 {
                -1
            } else {
                1
            }
        }
        1 => match v.fleet.as_ref()?.on_time? {
            [false, true] => -2,
            [true, false] => 2,
            _ => 0,
        },
        2 => {
            if v.history[11].choice == 0 {
                -1
            } else {
                1
            }
        }
        3 => {
            if v.history[15].choice == 0 {
                -1
            } else {
                1
            }
        }
        _ => match v.history[23].choice {
            0 => -1,
            1 => 0,
            _ => 1,
        },
    };
    Some(std::array::from_fn(|i| {
        let lean = LEAN[n][nature[i] as usize];
        // Dissenters press their case. A traveler who was heard makes room
        // for a dissenting colleague, especially after two identical choices.
        let memory = match past.last() {
            None => 0,
            Some(last) => {
                let repeats = past.len() > 1 && past[past.len() - 2].result == last.result;
                let direction = if last.result == 0 { 1 } else { -1 };
                if last.votes[i] != last.result {
                    direction * 3
                } else if repeats || last.votes.contains(&(1 - last.result)) {
                    direction
                } else {
                    0
                }
            }
        };
        let total = lean + story + memory;
        let vote = u8::from(total > 0 || total == 0 && lean > 0);
        Voice {
            nature: nature[i],
            lean,
            memory,
            story,
            vote,
        }
    }))
}

fn majority(votes: [u8; 3]) -> u8 {
    u8::from(votes.iter().sum::<u8>() >= 2)
}
fn stamp(rows: &[Letter]) -> Option<u8> {
    if rows.len() != 5 {
        return None;
    }
    let far = rows.iter().map(|r| r.result).sum::<u8>();
    Some(match far {
        0 | 1 => 0,
        4 | 5 => 1,
        _ => 2,
    })
}
fn trust(old: i16, change: i16) -> i16 {
    (old + change).clamp(old.min(-60), old.max(60))
}
fn bond(i: usize, n: usize) -> usize {
    (i + 1 + n % 2) % 3
}

impl Album {
    pub(super) fn empty(&self) -> bool {
        self.entries.is_empty() && self.inherited == 0
    }
    fn collection(&self) -> u8 {
        self.inherited | stamp(&self.entries).map_or(0, |s| 1 << s)
    }
    pub(super) fn inherit(&mut self, prior: &Self) {
        self.inherited = prior.collection();
    }
    pub(super) fn valid(&self, v: &Voyage, g: &Game) -> bool {
        if self.empty() {
            return true;
        }
        if g.schema < 51
            || !v.has_island_council()
            || self.inherited > 7
            || self.inherited != 0 && v.legacy.is_none()
            || self.entries.len() > AFTER.len()
        {
            return false;
        }
        let mut last = 0;
        for (n, r) in self.entries.iter().enumerate() {
            let Some(voices) = vote(v, &self.entries[..n], r.nature) else {
                return false;
            };
            if r.tick < last
                || r.tick > g.tick
                || r.tick < v.history[AFTER[n] as usize - 1].tick
                || r.choice > 2
                || r.votes != voices.map(|x| x.vote)
                || r.result
                    != if r.choice == 2 {
                        majority(r.votes)
                    } else {
                        r.choice
                    }
            {
                return false;
            }
            last = r.tick;
        }
        true
    }
    pub(super) fn recall(&self, i: usize) -> String {
        let Some(r) = self.entries.last() else {
            return String::new();
        };
        let plans = ["留岸照应", "出海接应"];
        format!(
            "绿色太阳第{}封，我主张{}，最后{}，{}。",
            self.entries.len(),
            plans[r.votes[i] as usize],
            plans[r.result as usize],
            if r.votes[i] == r.result {
                "有人听见了我的话"
            } else {
                "下次还要替另一边争取"
            }
        )
    }
    pub(super) fn info(&self, v: &Voyage, g: &Game) -> Value {
        let rows = &self.entries;
        let n = rows.len();
        let next = vote(v, rows, portrait(g)).map(|voices| {
            let panel = majority(std::array::from_fn(|i| voices[i].vote));
            let options: Vec<_> = (0..2)
                .map(|side| {
                    let port = PORTS[n][side];
                    let old = v.ports[port].trust;
                    let mut changed = v.ports[port].clone();
                    changed.goodwill(3);
                    let bonds: Vec<_> = (0..3)
                        .map(|i| {
                            let other = bond(i, n);
                            let old = v.people[i].trust[other];
                            let diff =
                                trust(old, if voices[i].vote == side as u8 { 2 } else { -1 }) - old;
                            [other as i16, diff]
                        })
                        .collect();
                    json!({"port":port,"gain":changed.trust-old,"bonds":bonds})
                })
                .collect();
            json!({"voices":voices,"majority":panel,"options":options})
        });
        json!({"revision":n,"after":AFTER,"next":next,"stamp":stamp(rows),"collection":self.collection()})
    }
}
impl Voyage {
    pub(super) fn answer_sun(&mut self, g: &Game, revision: usize, choice: u8) -> bool {
        let album = &self.living.as_ref().unwrap().sunletters;
        if choice > 2 || revision != album.entries.len() {
            return false;
        }
        let nature = portrait(g);
        let Some(voices) = vote(self, &album.entries, nature) else {
            return false;
        };
        let votes = voices.map(|v| v.vote);
        let result = if choice == 2 { majority(votes) } else { choice };
        let k = PORTS[revision][result as usize];
        self.ports[k].goodwill(3);
        for i in 0..3 {
            let other = bond(i, revision);
            let score = &mut self.people[i].trust[other];
            *score = trust(*score, if votes[i] == result { 2 } else { -1 });
        }
        let album = &mut self.living.as_mut().unwrap().sunletters;
        album.entries.push(Letter {
            tick: g.tick,
            nature,
            votes,
            choice,
            result,
        });
        if let Some(seal) = stamp(&album.entries) {
            // Every ending establishes a different permanent opening benefit.
            match seal {
                0 => self.ports[1].goodwill(5),
                1 => self.ports[0].goodwill(5),
                _ => {
                    for p in &mut self.ports {
                        p.goodwill(1)
                    }
                }
            }
        }
        true
    }
    pub(super) fn sun_opening(&mut self) {
        let bits = self.living.as_ref().unwrap().sunletters.inherited;
        for (bit, k) in [(1, 1), (2, 0), (4, 3)] {
            if bits & bit != 0 {
                self.ports[k].goodwill(2);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage;

    fn send(g: &mut Game, n: usize, choice: u8) -> bool {
        let mut v = g.voyage.take().unwrap();
        let ok = v.enterprise(
            g,
            Order::Sunletter {
                tick: g.tick,
                revision: n,
                choice,
            },
        );
        g.voyage = Some(v);
        ok
    }
    fn full() -> Game {
        let mut g = crate::server::full_campaign(741, 1);
        g.speed = 0;
        assert!(!send(&mut g, 0, 0));
        while g.voyage.as_ref().unwrap().event < 25 {
            g.step();
            assert!(g.tick < 5400)
        }
        g.speed = 0;
        g
    }
    fn read(g: &Game) -> Game {
        storage::decode(&serde_json::to_vec(g).unwrap()).unwrap()
    }
    #[test]
    fn every_route_reloads_and_never_repays() {
        let base = full();
        let mut counts = [0; 3];
        for mut route in 0..243 {
            let mut g = base.clone();
            for n in 0..5 {
                assert!(send(&mut g, n, (route % 3) as u8));
                route /= 3;
                let raw = serde_json::to_vec(&g).unwrap();
                assert!(!send(&mut g, n, 2));
                assert!(raw == serde_json::to_vec(&g).unwrap());
            }
            let mut restored = read(&g);
            assert!(!send(&mut restored, 5, 0));
            let v = restored.voyage.as_ref().unwrap();
            let a = &v.living.as_ref().unwrap().sunletters;
            let end = stamp(&a.entries).unwrap();
            counts[end as usize] += 1;
            let mut next = Game::new(743);
            next.schema = storage::LATEST;
            let mut fresh = v.carry_over("next".into()).unwrap();
            let old = fresh.ports.clone();
            fresh.living_legacy(v, &next);
            assert_eq!(
                fresh.living.as_ref().unwrap().sunletters.inherited,
                1 << end
            );
            let k = [1, 0, 3][end as usize];
            assert!(fresh.ports[k].trust >= old[k].trust + 2);
            next.voyage = Some(fresh);
            assert!(read(&next)
                .voyage
                .unwrap()
                .living
                .unwrap()
                .sunletters
                .entries
                .is_empty());
        }
        assert!(counts.iter().all(|&n| n > 0));
    }
    #[test]
    fn dissent_and_late_ships_reverse_the_majority() {
        let mut game = full();
        let v = game.voyage.as_mut().unwrap();
        let mut first = Letter {
            tick: game.tick,
            nature: [1; 3],
            votes: [1; 3],
            choice: 0,
            result: 0,
        };
        let panel = |v: &Voyage, r: &Letter| {
            majority(
                vote(v, std::slice::from_ref(r), [0; 3])
                    .unwrap()
                    .map(|q| q.vote),
            )
        };
        v.fleet.as_mut().unwrap().on_time = Some([true, true]);
        assert_eq!(panel(v, &first), 1);
        first.result = 1;
        assert_eq!(panel(v, &first), 0);
        v.fleet.as_mut().unwrap().on_time = Some([true, false]);
        assert_eq!(panel(v, &first), 1);
        v.fleet.as_mut().unwrap().on_time = Some([false, true]);
        assert_eq!(panel(v, &first), 0);
    }
    #[test]
    fn bonuses_are_capped_and_distinct_seals_stack_only_once() {
        let mut game = full();
        let v = game.voyage.as_mut().unwrap();
        v.living.as_mut().unwrap().sunletters.inherited = 7;
        let old = v.ports.clone();
        v.sun_opening();
        for i in 0..5 {
            let mut expected = old[i].clone();
            if [0, 1, 3].contains(&i) {
                expected.goodwill(2);
            }
            assert_eq!(v.ports[i].trust, expected.trust);
        }
        v.ports[1].trust = 99;
        v.people[0].trust[1] = 60;
        let v = game.voyage.as_ref().unwrap();
        let facts = v.living.as_ref().unwrap().sunletters.info(v, &game);
        assert_eq!(facts["next"]["options"][0]["gain"], 1);
        let diff = facts["next"]["options"][0]["bonds"][0][1].as_i64().unwrap();
        assert!(send(&mut game, 0, 0));
        let v = game.voyage.as_ref().unwrap();
        assert_eq!(v.ports[1].trust, 100);
        assert_eq!(v.people[0].trust[1], 60 + diff as i16);
        let mut next = Album::default();
        next.inherit(&v.living.as_ref().unwrap().sunletters);
        assert_eq!(next.inherited, 7);
    }
    #[test]
    fn memory_and_personality_affect_votes() {
        let mut g = full();
        let v = g.voyage.as_ref().unwrap();
        assert_ne!(
            vote(v, &[], [0; 3]).unwrap()[0].vote,
            vote(v, &[], [1; 3]).unwrap()[0].vote
        );
        for a in &mut g.agents {
            a.mind.nature = "勇敢".into()
        }
        assert!(send(&mut g, 0, 0));
        let v = g.voyage.as_ref().unwrap();
        let rows = &v.living.as_ref().unwrap().sunletters.entries;
        assert_eq!(rows[0].votes, [1; 3]);
        assert_eq!(vote(v, rows, [0; 3]).unwrap()[0].memory, 3);
        assert!(v.recall(1).contains("绿色太阳"));
        for a in &mut g.agents {
            a.mind.nature = "仁慈".into()
        }
        let mut restored = read(&g);
        assert!(!send(&mut restored, 1, 3));
        assert!(send(&mut restored, 1, 2));
        let v = restored.voyage.as_ref().unwrap();
        let rows = &v.living.as_ref().unwrap().sunletters.entries;
        assert_eq!(rows[0].nature, [1; 3]);
        assert_eq!(rows[1].nature, [3; 3]);
        assert_eq!(rows[1].result, majority(rows[1].votes));
        for (key, value) in [
            ("tick", json!(u64::MAX)),
            ("votes", json!([7, 7, 7])),
            ("nature", json!([0, 5, 0])),
            ("choice", json!(9)),
            ("result", json!(9)),
        ] {
            let mut corrupt = json!(restored);
            corrupt["voyage"]["living"]["sunletters"]["entries"][0][key] = value;
            assert!(storage::decode(&serde_json::to_vec(&corrupt).unwrap()).is_err());
        }
    }
}
