//! Tide charts. Only a direction log is accepted from the player. The
//! server simulates every move, including replays loaded from disk.
use super::*;
use serde_json::{json, Value};
const NCHART: usize = 18;
const MAP: [&str; NCHART] = [
    "S..#..B.#.#.#..#...#....#....#...#...R.#.H",
    "S..~..H.##.##..R#..#..#.#.~....#.#.##...#B",
    "...B..#.#~##...#...#HS..#.#.###~.#.R......",
    "S#R...#.#.##...~...#B.##~.#...#..#.B...#~H",
    "R.#..#H.#.~.#..#.#.B..B.#.#.##.~.#.S..#...",
    "B..#..R.#.~.#.~#.#.#....#..B##~##~.S..#H..",
    "S..>..B.###.#..~R#v#.##...#.B..#.#H.#...~.",
    "B..#R...#~#.v....>..#.###~..S.~.#.B..#H.<.",
    "S#...#H.#^#.#..>.#.~.~#...#BR.#v.#.#B...<.",
    "B#..~.H.#^##.#.>.#B..~#.#.#...R#.v.S#..~..",
    "B..#.R..#v.~#.~#.#.#...>..~.S#.#..B..B#H..",
    "R.#...B..~.#^...>.#.##v#B..H...#~#.B#.S.#.",
    "S....LH.###~#L.R.#.#B.#~#v#...K..#.B.#..~.",
    "B.#H#.B.~#L##..#...#...K#.~.S#.#.v.R..>.#B",
    "H#..K.RL#^##.#...#~...##B.#.B.~..#B.#.S.<.",
    "B..#K#H.#~#.#L.#.>..BS.~#.#..##R~#.B...#..",
    "R..L.#H.#v#.#LB#.~.#B.~.#L#...K#..B.#..S#.",
    "B..#H#R.#~#L#..>.B..~S##v##...K#..B#~...#.",
];
const PAR: [[usize; 4]; NCHART] = [
    [21, 21, 21, 21],
    [22, 22, 24, 23],
    [29, 28, 27, 27],
    [22, 21, 21, 23],
    [24, 23, 23, 23],
    [25, 28, 27, 26],
    [27, 27, 26, 26],
    [22, 22, 22, 22],
    [19, 22, 21, 20],
    [21, 21, 23, 22],
    [28, 27, 30, 29],
    [36, 35, 36, 35],
    [20, 20, 22, 21],
    [35, 34, 33, 33],
    [32, 31, 30, 29],
    [24, 23, 23, 25],
    [23, 23, 23, 23],
    [28, 27, 27, 29],
];
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub(super) struct Logbook {
    revision: u32,
    tracks: [Vec<u8>; NCHART],
    best: [Vec<u8>; NCHART],
    medals: [u8; NCHART],
}
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, Serialize)]
struct Boat {
    pos: usize,
    turn: usize,
    lights: u64,
    rescued: bool,
    key: bool,
    home: bool,
}
struct Chart {
    cells: &'static [u8],
    phase: usize,
    par: usize,
    limit: usize,
    target: u64,
    port: usize,
}
impl Chart {
    fn new(i: usize, level: u8, choice: u8) -> Self {
        let cells = MAP[i].as_bytes();
        let phase = (i + choice as usize) % 4;
        let par = PAR[i][phase];
        Self {
            cells,
            phase,
            par,
            limit: par + [12, 7, 3][usize::from(level.min(2))],
            target: cells
                .iter()
                .enumerate()
                .filter(|(_, x)| **x == b'B')
                .fold(0, |m, (n, _)| m | 1u64 << n),
            port: (i * 3 + choice as usize) % 5,
        }
    }
    fn launch(&self) -> Boat {
        Boat {
            pos: self.cells.iter().position(|c| *c == b'S').unwrap(),
            turn: 0,
            lights: 0,
            rescued: false,
            key: false,
            home: false,
        }
    }
    fn sail(&self, b: Boat, a: u8) -> Option<Boat> {
        if b.home || b.turn >= self.limit {
            return None;
        }
        let forced = b"^>v<".iter().position(|x| *x == self.cells[b.pos]);
        if forced.is_some_and(|f| f != usize::from(a)) {
            return None;
        }
        let pos = match a {
            0 => b.pos.checked_sub(7)?,
            1 if b.pos % 7 != 6 => b.pos + 1,
            2 => b.pos + 7,
            3 if b.pos % 7 != 0 => b.pos - 1,
            4 => b.pos,
            _ => return None,
        };
        let turn = b.turn + 1;
        let tile = *self.cells.get(pos)?;
        if tile == b'#'
            || tile == b'L' && !b.key
            || tile == b'~' && (turn + self.phase) % 4 < 2
            || tile == b'H' && b.lights != self.target
        {
            return None;
        }
        Some(Boat {
            pos,
            turn,
            lights: b.lights | if tile == b'B' { 1 << pos } else { 0 },
            rescued: b.rescued || tile == b'R',
            key: b.key || tile == b'K',
            home: tile == b'H',
        })
    }
    fn replay(&self, path: &[u8]) -> Option<Boat> {
        if path.len() > self.limit {
            return None;
        }
        path.iter().try_fold(self.launch(), |b, &a| self.sail(b, a))
    }
    fn grade(&self, b: Boat) -> u8 {
        if !b.home {
            0
        } else if !b.rescued {
            1
        } else if b.turn > self.par {
            2
        } else {
            3
        }
    }
}
fn source(i: usize) -> usize {
    i / 6 * 8 + i % 6
}
fn open(v: &Voyage, i: usize) -> bool {
    i < NCHART && source(i) < v.history.len() && v.history[source(i)].event == 1 + source(i) as u8
}
impl Logbook {
    pub(super) fn empty(&self) -> bool {
        self.revision == 0
            && self.tracks.iter().all(Vec::is_empty)
            && self.best.iter().all(Vec::is_empty)
            && self.medals == [0; NCHART]
    }
    pub(super) fn valid(&self, v: &Voyage, g: &Game) -> bool {
        if self.empty() {
            return true;
        }
        if g.schema < 49 || !v.has_island_council() || self.revision > 10_000_000 {
            return false;
        }
        let mut actions = 0;
        for i in 0..NCHART {
            let m = self.medals[i];
            let path = &self.tracks[i];
            if path.is_empty() && self.best[i].is_empty() && m == 0 {
                continue;
            }
            if !open(v, i) {
                return false;
            }
            let c = Chart::new(i, v.difficulty, v.history[source(i)].choice);
            let Some(b) = c.replay(path) else {
                return false;
            };
            let Some(record) = c.replay(&self.best[i]) else {
                return false;
            };
            if (!self.best[i].is_empty() && !record.home) || c.grade(record) != m || c.grade(b) > m
            {
                return false;
            }
            actions += path.len()
                + if self.best[i] == *path {
                    0
                } else {
                    self.best[i].len()
                };
        }
        self.revision as usize >= actions.max(1)
    }
    pub(super) fn info(&self, v: &Voyage) -> Value {
        let charts:Vec<_>=(0..NCHART).filter(|&i|open(v,i)).map(|i|{
            let c=Chart::new(i,v.difficulty,v.history[source(i)].choice);
            let b=c.replay(&self.tracks[i]).unwrap();
            let next:Vec<_>=(0..5).map(|a|c.sail(b,a).map(|n|n.pos)).collect();
            json!({"event":source(i)+1,"board":MAP[i],"phase":c.phase,"par":c.par,"limit":c.limit,"port":c.port,"boat":b,"moves":next})
        }).collect();
        json!({"revision":self.revision,"charts":charts})
    }
}
impl Voyage {
    pub(super) fn steer_chart(&mut self, i: usize, revision: u32, action: u8) -> bool {
        if !open(self, i) {
            return false;
        }
        let c = Chart::new(i, self.difficulty, self.history[source(i)].choice);
        let book = &mut self.living.as_mut().unwrap().pilotage;
        if book.revision != revision || revision >= 10_000_000 {
            return false;
        }
        let path = &mut book.tracks[i];
        if action == 5 || action == 6 {
            if path.is_empty() {
                return false;
            }
            if action == 5 {
                if c.replay(path).is_some_and(|b| b.home) {
                    return false;
                }
                path.pop();
            } else {
                path.clear();
            }
        } else {
            let Some(b) = c.replay(path).and_then(|b| c.sail(b, action)) else {
                return false;
            };
            path.push(action);
            if b.home && c.grade(b) > book.medals[i] {
                let m = c.grade(b) - book.medals[i];
                book.medals[i] += m;
                book.best[i] = path.clone();
                self.ports[c.port].goodwill(i32::from(m));
                let reward = match i % 3 {
                    0 => &mut self.ledger.food,
                    1 => &mut self.ledger.wood,
                    _ => &mut self.ledger.herb,
                };
                *reward = (*reward + u32::from(m)).min(99_999_999);
            }
        }
        book.revision += 1;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{living::Order, storage};
    use std::collections::{HashSet, VecDeque};
    fn route(c: &Chart, rescue: bool) -> Vec<u8> {
        let mut q = VecDeque::from([(c.launch(), Vec::new())]);
        let mut seen = HashSet::new();
        while let Some((b, path)) = q.pop_front() {
            if b.home && (!rescue || b.rescued) {
                return path;
            }
            if !seen.insert(Boat {
                turn: b.turn % 4,
                ..b
            }) {
                continue;
            }
            for a in 0..5 {
                if let Some(next) = c.sail(b, a) {
                    let mut moves = path.clone();
                    moves.push(a);
                    q.push_back((next, moves));
                }
            }
        }
        panic!(
            "no route for {} tide {}",
            String::from_utf8_lossy(c.cells),
            c.phase
        )
    }
    #[test]
    fn pilot_charts_solvable() {
        let mut results = vec![];
        for i in 0..NCHART {
            for choice in 0..4 {
                let c = Chart::new(i, 2, choice);
                let best = route(&c, true);
                assert_eq!(best.len(), c.par, "{i} phase {}", c.phase);
                assert_eq!(c.grade(c.replay(&best).unwrap()), 3);
                for kind in [b'S', b'R', b'H'] {
                    assert_eq!(c.cells.iter().filter(|&&v| v == kind).count(), 1);
                }
                assert_eq!(c.cells.len(), 42);
                assert!((1..=3).contains(&c.target.count_ones()));
                if i >= 12 {
                    assert!(c.replay(&best).unwrap().key);
                }
                results.push(json!([
                    i,
                    c.phase,
                    c.par,
                    route(&c, false).len(),
                    best.iter().filter(|&&a| a == 4).count()
                ]));
            }
        }
        eprintln!("PILOT {}", json!(results));
    }
    fn send(g: &mut Game, i: usize, a: u8, revision: u32) -> bool {
        let mut v = g.voyage.take().unwrap();
        let tick = g.tick;
        let ok = v.enterprise(
            g,
            Order::Pilot {
                tick,
                chart: i,
                revision,
                action: a,
            },
        );
        g.voyage = Some(v);
        ok
    }
    fn saved(g: &Game) -> Game {
        storage::decode(&serde_json::to_vec(g).unwrap()).unwrap()
    }
    #[test]
    fn voyage_chart_rewards_and_replay() {
        let mut g = crate::server::full_campaign(741, 1);
        g.speed = 0;
        assert!(!send(&mut g, 0, 1, 0));
        for _ in 0..5400 {
            if g.voyage.as_ref().unwrap().event == 25 {
                break;
            }
            g.step();
        }
        assert_eq!(g.voyage.as_ref().unwrap().event, 25);
        g.speed = 0;
        let mut revision = 0;
        assert!(!send(&mut g, NCHART, 1, 0));
        assert!(!send(&mut g, 0, 9, 0));
        assert!(!send(&mut g, 0, 0, 0));
        for i in 0..NCHART {
            let v = g.voyage.as_ref().unwrap();
            let c = Chart::new(i, 1, v.history[source(i)].choice);
            let reward = |g: &Game| {
                let cash = &g.voyage.as_ref().unwrap().ledger;
                [cash.food, cash.wood, cash.herb][i % 3]
            };
            let before = reward(&g);
            let take = |g: &mut Game, r: &mut u32, a: u8| {
                assert!(send(g, i, a, *r));
                assert!(!send(g, i, a, *r));
                *r += 1;
            };
            take(&mut g, &mut revision, 4);
            take(&mut g, &mut revision, 5);
            let path = route(&c, true);
            let mut slow = vec![4; 4];
            slow.extend_from_slice(&path);
            for run in [&route(&c, false), &slow, &path, &path] {
                for (n, &a) in run.iter().enumerate() {
                    take(&mut g, &mut revision, a);
                    if i == 0 && n == 4 {
                        g = saved(&g);
                    }
                }
                assert!(!send(&mut g, i, 5, revision));
                assert!(!send(&mut g, i, 1, revision));
                g = saved(&g);
                take(&mut g, &mut revision, 6);
            }
            assert_eq!(reward(&g), before + 3);
            g = saved(&g);
        }
        let raw = json!(&g);
        for key in ["best", "medals", "tracks", "revision"] {
            let mut fake = raw.clone();
            let book = &mut fake["voyage"]["living"]["pilotage"];
            match key {
                "medals" => book[key][0] = json!(2),
                "revision" => book[key] = json!(0),
                _ => book[key][0] = json!([10]),
            };
            assert!(storage::decode(&serde_json::to_vec(&fake).unwrap()).is_err());
        }
    }
}
