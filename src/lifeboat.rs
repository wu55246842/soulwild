//! Optional three-person response drills based on decisions already made.
//! Positions and medals always follow from the dispatch sequence.
use super::*;
use serde_json::{json, Value};
const N: usize = 9;
const EVENT: [u8; N] = [2, 5, 8, 10, 12, 15, 17, 19, 23];
const PORT: [usize; N] = [1, 3, 3, 1, 0, 2, 3, 1, 4];
const SURGE: [[usize; 8]; N] = [
    [0, 1, 0, 1, 2, 1, 0, 2],
    [1, 2, 2, 0, 0, 1, 2, 1],
    [2, 2, 0, 0, 2, 1, 1, 0],
    [1, 0, 2, 1, 1, 0, 2, 1],
    [0, 0, 2, 1, 1, 2, 0, 2],
    [2, 1, 0, 2, 0, 2, 1, 0],
    [0, 2, 0, 2, 1, 0, 2, 1],
    [0, 1, 2, 1, 2, 1, 1, 0],
    [2, 0, 2, 1, 2, 0, 1, 1],
];
const LOAD: [[u8; 3]; N] = [
    [4, 7, 3],
    [6, 3, 7],
    [7, 6, 4],
    [4, 9, 5],
    [9, 4, 6],
    [5, 6, 9],
    [9, 6, 5],
    [6, 8, 5],
    [6, 6, 7],
];
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub(super) struct Missions {
    revision: u32,
    sites: [Option<Log>; N],
}
#[derive(Serialize, Deserialize, Clone, Debug)]
struct Log {
    // First dispatch locks the team's aptitudes, even if a persona changes later.
    nature: [u8; 3],
    moves: Vec<u8>,
    record: Vec<u8>,
}
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, Hash)]
struct Status {
    remaining: [u8; 3],
    energy: [u8; 3],
    round: usize,
    sealed: u8,
}
impl Status {
    fn finished(self) -> bool {
        self.round == 8 || self.remaining == [0; 3]
    }
    fn grade(self) -> u8 {
        if self.finished() {
            self.sealed.count_ones() as u8
        } else {
            0
        }
    }
}
struct Exercise {
    site: usize,
    weak: usize,
    level: u8,
    nature: [u8; 3],
}
fn apt(g: &Game) -> [u8; 3] {
    std::array::from_fn(|i| {
        crate::sim::TRAITS
            .iter()
            .position(|&x| x == g.agents[i].mind.nature)
            .unwrap_or(0) as u8
    })
}
impl Exercise {
    fn new(v: &Voyage, i: usize, nature: [u8; 3]) -> Option<Self> {
        let event = *EVENT.get(i)?;
        let r = v.history.get(event as usize - 1)?;
        if r.event != event || nature.iter().any(|n| *n >= 5) {
            return None;
        }
        Some(Self {
            site: i,
            weak: (usize::from(r.choice) + i) % 3,
            level: v.difficulty.min(2),
            nature,
        })
    }
    fn initial(&self) -> Status {
        let mut remaining = LOAD[self.site];
        remaining[self.weak] += self.level;
        Status {
            remaining,
            energy: [3; 3],
            round: 0,
            sealed: 0,
        }
    }
    fn threat(&self, r: usize) -> usize {
        (SURGE[self.site][r] + self.weak) % 3
    }
    fn play(&self, mut s: Status, a: u8) -> Option<Status> {
        if s.finished() || a > 18 {
            return None;
        }
        if a == 18 {
            if s.energy == [3; 3] {
                return None;
            }
            s.energy = [3; 3];
            let danger = self.threat(s.round);
            if s.remaining[danger] != 0 {
                s.remaining[danger] += 1
            }
            s.round += 1;
            return Some(s);
        }
        let lane = usize::from(a / 6);
        let lead = usize::from(a % 6 / 2);
        let mate = (lead + 1 + usize::from(a % 2)) % 3;
        let rest = 3 - lead - mate;
        if s.remaining[lane] == 0 || s.energy[lead] < 2 || s.energy[mate] < 1 {
            return None;
        }
        // Navigator, medic and shipwright. Personality shapes how they assist.
        let danger = self.threat(s.round);
        let bonus = match self.nature[mate] {
            0 => lane == danger,
            1 => s.energy[lead] == 2,
            2 => lane == 0,
            3 => lane == 1,
            _ => lane == 2,
        };
        let power = 2 + u8::from(lead == lane || mate == lane) + u8::from(bonus);
        s.remaining[lane] = s.remaining[lane].saturating_sub(power);
        if s.remaining[lane] == 0 {
            s.sealed |= 1 << lane
        }
        // Work on a threatened line holds it. Completed lines never reopen.
        if danger != lane && s.remaining[danger] != 0 {
            s.remaining[danger] += 1;
        }
        s.energy[lead] -= 2;
        s.energy[mate] -= 1;
        s.energy[rest] = 3;
        s.round += 1;
        Some(s)
    }
    fn replay(&self, moves: &[u8]) -> Option<Status> {
        if moves.len() > 8 {
            return None;
        }
        moves
            .iter()
            .try_fold(self.initial(), |s, &a| self.play(s, a))
    }
}
impl Missions {
    pub(super) fn empty(&self) -> bool {
        self.revision == 0 && self.sites.iter().all(Option::is_none)
    }
    pub(super) fn valid(&self, v: &Voyage, g: &Game) -> bool {
        if self.empty() {
            return true;
        }
        if g.schema < 50
            || !v.has_island_council()
            || self.revision > 1_000_000
            || self.sites.iter().all(Option::is_none)
        {
            return false;
        }
        let mut min = 0;
        for (i, log) in self.sites.iter().enumerate() {
            let Some(log) = log else { continue };
            let Some(ex) = Exercise::new(v, i, log.nature) else {
                return false;
            };
            let Some(s) = ex.replay(&log.moves) else {
                return false;
            };
            let Some(b) = ex.replay(&log.record) else {
                return false;
            };
            if (!log.record.is_empty() && b.grade() == 0) || s.grade() > b.grade() {
                return false;
            }
            min += log.moves.len().max(1);
            if log.record != log.moves {
                min += log.record.len()
            }
        }
        self.revision as usize >= min
    }
    pub(super) fn info(&self, v: &Voyage, g: &Game) -> Value {
        let team = apt(g);
        let mut sites = Vec::new();
        for (i, entry) in self.sites.iter().enumerate() {
            let log = entry.as_ref();
            let Some(ex) = Exercise::new(v, i, log.map_or(team, |l| l.nature)) else {
                break;
            };
            let moves = log.map_or(&[][..], |l| &l.moves);
            let Some(s) = ex.replay(moves) else { break };
            let best = log
                .and_then(|l| ex.replay(&l.record))
                .map_or(0, Status::grade);
            let options: Vec<_> = (0..19).map(|a| ex.play(s, a)).collect();
            let surge: Vec<_> = (0..8).map(|r| ex.threat(r)).collect();
            sites.push(json!({
                "event":EVENT[i],"port":PORT[i],"team":ex.nature,"moves":moves,"weak":ex.weak,
                "surge":surge,"state":s,"finished":s.finished(),"best":best,"options":options
            }));
        }
        json!({"revision":self.revision,"sites":sites})
    }
}
impl Voyage {
    pub(super) fn send_crew(&mut self, g: &Game, i: usize, revision: u32, a: u8) -> bool {
        let book = &self.living.as_ref().unwrap().lifeboat;
        if revision >= 1_000_000 || revision != book.revision || i >= N {
            return false;
        }
        let mut log = book.sites[i].clone().unwrap_or_else(|| Log {
            nature: apt(g),
            moves: vec![],
            record: vec![],
        });
        let Some(ex) = Exercise::new(self, i, log.nature) else {
            return false;
        };
        let s = ex.replay(&log.moves).unwrap();
        if a == 19 || a == 20 {
            if log.moves.is_empty() || a == 19 && s.finished() {
                return false;
            }
            if a == 19 {
                log.moves.pop();
            } else {
                log.moves.clear()
            }
        } else {
            let Some(next) = ex.play(s, a) else {
                return false;
            };
            log.moves.push(a);
            let best = ex.replay(&log.record).unwrap().grade();
            if next.grade() > best {
                let earned = next.grade() - best;
                self.ports[PORT[i]].goodwill(i32::from(earned));
                for who in 0..3 {
                    let other = (who + 1 + i % 2) % 3;
                    let t = &mut self.people[who].trust[other];
                    *t = (*t + i16::from(earned)).min((*t).max(60));
                }
                log.record = log.moves.clone();
            }
        }
        let book = &mut self.living.as_mut().unwrap().lifeboat;
        book.sites[i] = Some(log);
        book.revision += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn solve(
        ex: &Exercise,
        s: Status,
        path: &mut Vec<u8>,
        seen: &mut std::collections::HashSet<Status>,
    ) -> bool {
        if s.finished() {
            return s.grade() == 3;
        }
        if !seen.insert(s) {
            return false;
        }
        let mut opts: Vec<_> = (0..19)
            .filter_map(|a| ex.play(s, a).map(|v| (a, v)))
            .collect();
        opts.sort_unstable_by_key(|(a, n)| {
            (
                n.remaining.iter().sum::<u8>(),
                9 - n.energy.iter().sum::<u8>(),
                *a,
            )
        });
        for (a, next) in opts {
            path.push(a);
            if solve(ex, next, path, seen) {
                return true;
            }
            path.pop();
        }
        false
    }
    fn send(g: &mut Game, i: usize, a: u8, rev: u32) -> bool {
        let mut v = g.voyage.take().unwrap();
        let ok = v.enterprise(
            g,
            Order::Lifeboat {
                tick: g.tick,
                site: i,
                revision: rev,
                action: a,
            },
        );
        g.voyage = Some(v);
        ok
    }
    #[test]
    fn pay_only_the_difference() {
        let mut g = crate::server::full_campaign(741, 1);
        g.speed = 0;
        assert!(!send(&mut g, 0, 0, 0));
        for _ in 0..5400 {
            if g.voyage.as_ref().unwrap().event == 25 {
                break;
            }
            g.step();
        }
        g.speed = 0;
        assert_eq!(g.voyage.as_ref().unwrap().event, 25);
        let mut r = 0;
        let take = |g: &mut Game, i, a, r: &mut u32| {
            assert!(send(g, i, a, *r));
            assert!(!send(g, i, a, *r));
            *r += 1;
        };
        let saved = |g: &Game| crate::storage::decode(&serde_json::to_vec(g).unwrap()).unwrap();
        for i in 0..N {
            let ex = Exercise::new(g.voyage.as_ref().unwrap(), i, apt(&g)).unwrap();
            let mut path = vec![];
            assert!(solve(&ex, ex.initial(), &mut path, &mut Default::default()));
            let score = |g: &Game| g.voyage.as_ref().unwrap().people[0].trust[1 + i % 2];
            let baseline = score(&g);
            for a in [18, 19, 20, 21, 255] {
                assert!(!send(&mut g, i, a, r));
            }
            take(&mut g, i, 0, &mut r);
            take(&mut g, i, 19, &mut r);
            g = saved(&g);
            for run in 0..3 {
                let mut state = ex.initial();
                let mut moves = vec![];
                while !state.finished() {
                    let a = if run == 0 {
                        (0..19).find(|&a| ex.play(state, a).is_some()).unwrap()
                    } else {
                        path[state.round]
                    };
                    moves.push(a);
                    state = ex.play(state, a).unwrap();
                    take(&mut g, i, a, &mut r);
                    if state.round == 2 {
                        g = saved(&g);
                    }
                }
                if run == 0 {
                    eprintln!(
                        "BOAT_CASE {}",
                        json!([i, ex.weak, ex.nature, moves, state.grade(), path])
                    );
                }
                assert_eq!(score(&g), baseline + i16::from(state.grade()));
                assert!(!send(&mut g, i, 19, r));
                g = saved(&g);
                take(&mut g, i, 20, &mut r);
                g = saved(&g);
            }
        }
        let raw = json!(&g);
        for k in ["nature", "moves", "record"] {
            let mut corrupted = raw.clone();
            corrupted["voyage"]["living"]["lifeboat"]["sites"][0][k] = json!([99, 0, 0]);
            assert!(crate::storage::decode(&serde_json::to_vec(&corrupted).unwrap()).is_err());
        }
    }
    #[test]
    fn from_departure_to_council() {
        for (seed, difficulty) in [(741, 1), (19, 0), (49283, 2)] {
            let mut g = crate::server::full_campaign(seed, difficulty);
            let mut i = 0;
            let mut r = 0;
            let mut outcomes = vec![];
            for _ in 0..5400 {
                g.step();
                if i < N && g.voyage.as_ref().unwrap().event > EVENT[i] {
                    let speed = g.speed;
                    g.speed = 0;
                    let ex = Exercise::new(g.voyage.as_ref().unwrap(), i, apt(&g)).unwrap();
                    let mut path = vec![];
                    assert!(solve(&ex, ex.initial(), &mut path, &mut Default::default()));
                    let before = g.voyage.as_ref().unwrap().people.clone();
                    for &a in &path {
                        assert!(send(&mut g, i, a, r));
                        r += 1;
                    }
                    g = crate::storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
                    let v = g.voyage.as_ref().unwrap();
                    for who in 0..3 {
                        let peer = (who + 1 + i % 2) % 3;
                        let old = before[who].trust[peer];
                        assert_eq!(v.people[who].trust[peer], (old + 3).min(old.max(60)));
                    }
                    outcomes.push(json!([EVENT[i], ex.weak, path.len()]));
                    i += 1;
                    g.speed = speed;
                }
                if g.voyage.as_ref().unwrap().ending.is_some() {
                    break;
                }
            }
            assert_eq!(i, N);
            let v = g.voyage.as_ref().unwrap();
            assert!(v.ending.is_some() && v.fleet.is_some() && v.minutes.is_some());
            eprintln!(
                "CREW_SEASON {}",
                json!({"seed":seed,"level":difficulty,"cases":outcomes,"ending":v.ending,"tick":g.tick})
            );
        }
    }
    #[test]
    fn three_stations() {
        let mut unsolved = vec![];
        for i in 0..N {
            for weak in 0..3 {
                let mut failed = vec![];
                let mut lengths = [0; 9];
                for n in 0..125 {
                    let nature = [n / 25, n / 5 % 5, n % 5];
                    let ex = Exercise {
                        site: i,
                        weak,
                        level: 2,
                        nature,
                    };
                    let mut path = vec![];
                    if !solve(&ex, ex.initial(), &mut path, &mut Default::default()) {
                        failed.push(nature);
                    } else {
                        assert_eq!(ex.replay(&path).unwrap().grade(), 3);
                        lengths[path.len()] += 1;
                    }
                }
                eprintln!("CREW_GRID {}", json!([i, weak, lengths]));
                if !failed.is_empty() {
                    unsolved.push((i, weak, failed));
                }
            }
        }
        assert!(unsolved.is_empty(), "{unsolved:?}");
    }
}
