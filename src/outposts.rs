//! Resident outposts exchange finished batches for supplies at their home port.
//! Workers are local island households, separate from the five-port census.
use super::*;
use crate::voyage::Port;

#[path = "petitions.rs"]
mod petitions;
pub(super) use petitions::details;
const CAP: u32 = 16;
const MAX_DAYS: u32 = 100_000_000;
const EXPORT: [usize; COUNT] = [3, 1, 1, 0, 0, 0, 3];
const IMPORT: [usize; COUNT] = [0, 3, 2, 2, 1, 3, 2];
const YIELD: [u32; COUNT] = [2, 2, 3, 4, 3, 2, 2];
const FLOOR: [u32; 4] = [32, 10, 10, 7];
const TARGET: [u32; 4] = [46, 32, 32, 24];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Post {
    pub(super) island: usize,
    #[serde(default, skip_serializing_if = "petitions::Petitions::empty")]
    petitions: petitions::Petitions,
    mode: u8, // 0 balanced, 1 food first, 2 exports, 3 close the pier
    people: u32,
    food: u32,
    raw: u32,
    crates: u32,
    days: u32,
    meals: u32,
    harvest: u32,
    mined: u32,
    packed: u32,
    sold: u32,
    hunger: u32,
    lean: u32,
    stable: u32,
    arrivals: u32,
    departures: u32,
    status: u8,
    last: [u32; 4], // harvest, raw, batches packed, exports
}
impl Post {
    pub(super) fn new(island: usize) -> Self {
        Self {
            island,
            petitions: Default::default(),
            mode: 0,
            people: 4,
            food: 4,
            raw: 0,
            crates: 0,
            days: 0,
            meals: 0,
            harvest: 0,
            mined: 0,
            packed: 0,
            sold: 0,
            hunger: 0,
            lean: 0,
            stable: 0,
            arrivals: 0,
            departures: 0,
            status: 0,
            last: [0; 4],
        }
    }
    fn valid(&self) -> bool {
        let p = self;
        if p.island >= COUNT || p.days > MAX_DAYS {
            return false;
        }
        let Some((paid, gains)) = p.petitions.accounts(p.island, p.days) else {
            return false;
        };
        p.mode < 4
            && (3..=12).contains(&p.people)
            && p.days <= MAX_DAYS
            && p.food <= 24
            && p.raw <= CAP
            && p.crates <= 8
            && p.status <= 8
            && p.hunger <= p.days
            && p.lean <= 2
            && p.lean <= p.hunger
            && p.stable <= 5
            && p.stable <= p.days - p.hunger
            && (p.lean == 0 || p.stable == 0)
            && p.arrivals <= p.days / 6
            && p.arrivals * 6 + p.stable <= p.sold.min(p.days - p.hunger)
            && p.departures <= p.hunger / 3
            && p.departures * 3 + p.lean <= p.hunger
            && p.people + p.departures == 4 + p.arrivals + gains[3]
            && p.harvest <= p.days * 6
            && p.meals <= p.days * 3
            && p.meals >= p.days - p.hunger
            && p.mined <= p.days * 5
            && p.packed <= p.days
            && p.sold <= p.packed + gains[2]
            && p.sold <= p.days
            && p.food + p.meals + paid[0] == 4 + p.harvest + gains[0]
            && p.raw + p.packed * 3 + gains[2] * 2 + paid[1] == p.mined + gains[1]
            && p.sold + p.crates + paid[2] + gains[4] == p.packed + gains[2]
            && p.last[0] <= p.harvest
            && p.last[1] <= p.mined
            && p.last[2] <= p.packed
            && p.last[3] <= p.sold
            && p.last[0] <= 6
            && p.last[1] <= 5
            && p.last[2] <= 1
            && p.last[3] <= 1
            && (p.days != 0 || p.last == [0; 4])
            && (p.status == 1) == (p.last[3] == 1)
            && (p.days == 0) == (p.status == 0)
    }
    pub(super) fn policy(&mut self, mode: u8) -> bool {
        if mode >= 4 || mode == self.mode {
            return false;
        }
        self.mode = mode;
        true
    }
    fn dawn(&mut self, p: &mut Port, rich: bool, storm: bool, closed: bool) {
        if self.days == MAX_DAYS {
            return;
        }
        let k = self.island;
        self.days += 1;
        let shift = (self.days + k as u32) % 4;
        let demand = (self.people + 3) / 4;
        let hands = ((self.people + 1) / 2).max(2);
        // Prioritize fishing after a missed meal. During a gale the fishers
        // cannot sail. Export focus keeps only a small emergency food stock.
        let fishers =
            if self.food < demand || self.lean > 0 || (self.mode == 1 && self.food < 4 * demand) {
                hands
            } else if self.mode == 2 {
                1
            } else if self.food < 2 * demand + 2 {
                (demand + 1).min(hands)
            } else {
                demand.saturating_sub(1).max(1)
            };
        let catch = if storm {
            0
        } else {
            (fishers + u32::from(shift == 0) + u32::from(k == 3))
                .min(6)
                .min(24 - self.food)
        };
        self.food += catch;
        self.harvest += catch;
        let eat = demand.min(self.food);
        self.food -= eat;
        self.meals += eat;
        let hungry = eat < demand;
        if hungry {
            self.hunger += 1;
            self.lean += 1;
            self.stable = 0;
            if self.lean == 3 {
                if self.people > 3 {
                    self.people -= 1;
                    self.departures += 1;
                }
                self.lean = 0;
            }
        } else {
            self.lean = 0;
        }
        let gather = if hungry || fishers == hands {
            0
        } else {
            (hands - fishers + u32::from(rich) + u32::from(shift == 1))
                .min(5)
                .min(CAP - self.raw)
        };
        self.raw += gather;
        self.mined += gather;
        if !hungry {
            self.special_batch();
        }
        let pack = u32::from(!hungry && self.raw >= 3 && self.crates < 8);
        self.raw -= pack * 3;
        self.packed += pack;
        self.crates += pack;
        let input = IMPORT[k];
        let output = EXPORT[k];
        self.status = if self.mode == 3 {
            2
        } else if storm {
            3
        } else if closed {
            4
        } else if self.crates == 0 {
            5
        } else if p.stock[input] <= FLOOR[input] {
            6
        } else if p.stock[output] >= TARGET[output] && self.mode != 2
            || p.stock[output] + YIELD[k] > 60
        {
            7
        } else if hungry {
            8
        } else {
            p.stock[input] -= 1;
            p.spent[input] += 1;
            p.stock[output] += YIELD[k];
            self.sold += 1;
            self.crates -= 1;
            // Bartered goods supply the new households and maintain the pier.
            if self.people < 12 && self.food >= 2 * demand {
                self.stable += 1
            }
            if self.stable == 6 {
                self.stable = 0;
                self.people += 1;
                self.arrivals += 1
            }
            1
        };
        self.last = [catch, gather, pack, u32::from(self.status == 1)];
    }
}
pub(super) fn terms(k: usize) -> [u32; 5] {
    let p = IMPORT[k];
    let q = EXPORT[k];
    [p as u32, FLOOR[p], q as u32, YIELD[k], TARGET[q]]
}
impl Chart {
    pub(super) fn posts_valid(&self, g: &Game) -> bool {
        (self.posts.is_empty() || g.schema >= 36)
            && self.posts.len() <= COUNT
            && self.posts.iter().enumerate().all(|(i, p)| {
                p.valid()
                    && (g.schema >= 37 || p.petitions.empty())
                    && self.known[p.island] == 7
                    && self.posts[..i].iter().all(|other| other.island != p.island)
            })
    }
}
impl Voyage {
    pub(crate) fn outpost_dawn(&mut self, tick: u64, storm: bool) {
        if self.frontier.posts.is_empty() || tick % crate::climate::DAY != 0 {
            return;
        }
        let season = crate::climate::at(tick).index;
        for i in 0..self.frontier.posts.len() {
            let k = self.frontier.posts[i].island;
            let home = usize::from(HOME[k] - 1);
            let closed = !self.ports[home].route || self.advice_blocked(home, tick);
            if self.frontier.posts[i].days == MAX_DAYS {
                continue;
            }
            self.frontier.posts[i].dawn(&mut self.ports[home], season == RICH[k], storm, closed);
            self.frontier.posts[i].local_news(
                &mut self.ports[home],
                season == RICH[k],
                storm,
                closed,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{calling::Calling, storage};
    fn start(seed: u32) -> Game {
        let mut g = Game::new(seed);
        g.schema = storage::LATEST;
        let mut v = Voyage::new("settlement".into(), true, 1);
        v.callings = Some([0, 1, 2].map(Calling::new));
        v.harbors = Some(Default::default());
        v.start_living(&g);
        assert!(v.start_villages(&g));
        assert!(v.start_society(&g));
        g.voyage = Some(v);
        g.speed = 0;
        g
    }
    #[test]
    fn accounts_through_suspension_hunger_and_recovery() {
        let mut g = start(741);
        let v = g.voyage.as_mut().unwrap();
        for k in 0..7 {
            let mut b = Post::new(k);
            let p = &mut v.ports[usize::from(HOME[k] - 1)];
            let i = IMPORT[k];
            let o = EXPORT[k];
            p.stock[i] = 44;
            p.stock[o] = 0;
            let before = p.spent[i];
            for _ in 0..8 {
                b.dawn(p, true, false, true);
                assert!(b.valid());
            }
            assert!(b.crates > 0);
            assert_eq!(b.sold, 0);
            b.dawn(p, false, false, false);
            assert_eq!(p.stock[i], 43);
            assert_eq!(p.stock[o], YIELD[k]);
            assert_eq!(p.spent[i], before + 1);
            assert!(b.policy(3));
            for _ in 0..12 {
                b.dawn(p, false, false, false)
            }
            assert_eq!(b.crates, 8);
            assert_eq!(b.sold, 1);
            assert!(b.policy(0));
            p.stock[i] = FLOOR[i];
            b.dawn(p, false, false, false);
            assert_eq!(b.status, 6);
            p.stock[i] += 1;
            p.stock[o] = TARGET[o];
            b.dawn(p, false, false, false);
            assert_eq!(b.status, 7);
            assert!(b.policy(2));
            b.dawn(p, false, false, false);
            assert_eq!(b.status, 1);
            for _ in 0..36 {
                b.dawn(p, false, true, false);
                assert!(b.valid())
            }
            assert_eq!(b.people, 3);
            assert!(b.hunger >= 3);
            assert!(b.policy(0));
            for _ in 0..120 {
                p.stock[i] = FLOOR[i] + 1;
                p.stock[o] = 0;
                b.dawn(p, true, false, false);
                assert!(b.valid());
            }
            assert!(b.people > 4);
            assert_eq!(b.lean, 0);
        }
    }
    fn settled_world(seed: u32) -> Game {
        let mut g = start(seed);
        let mut v = g.voyage.take().unwrap();
        // Seed the survey prerequisite and charter budget only. All exchanges
        // below use normal dawn processing, including the five other towns.
        v.ledger.food = 28;
        v.ledger.wood = 14;
        v.ledger.gold = 28;
        for k in 0..COUNT {
            let rev = v.frontier.revision;
            let begin = || Order::Found { island: k, tick: 0 };
            assert!(!v.explore_outer(&g, rev, begin()));
            v.frontier.known[k] = 7;
            v.frontier.gathered[k] = 3;
            v.frontier.rare[k] = 3;
            v.frontier.visits[k] = 1;
            assert!(v.explore_outer(&g, rev, begin()));
            assert!(!v.explore_outer(&g, rev, begin()));
            assert!(!v.explore_outer(&g, rev + 1, begin()));
        }
        assert_eq!((v.ledger.food, v.ledger.wood, v.ledger.gold), (0, 0, 0));
        g.voyage = Some(v);
        g
    }
    #[test]
    fn seven_outposts_in_one_world() {
        let mut g = settled_world(741);
        let long = std::env::var("SW_MATRIX").as_deref() == Ok("long");
        let days = if long { 180 } else { 24 };
        for d in 1..=days {
            for _ in 0..crate::climate::DAY {
                g.step()
            }

            if d % 6 == 0 {
                g = storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
            }
        }
        let c = &g.voyage.as_ref().unwrap().frontier;
        assert_eq!(c.posts.len(), COUNT);
        for p in &c.posts {
            assert_eq!(p.days, days);
            assert!(p.valid() && p.packed > 0);
            if long {
                assert!(p.sold > 0 && p.hunger <= days / 10)
            }
        }
        let mut bad = serde_json::json!(g);
        bad["schema"] = 35.into();
        assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
        bad["schema"] = storage::LATEST.into();
        bad["voyage"]["frontier"]["posts"][0]["sold"] = u32::MAX.into();
        assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
        let mut next = c.next_season();
        assert!(next.valid(&g));
        next.posts[0].island = 1;
        assert!(!next.valid(&g));
        println!("OUTPOSTS {}", serde_json::json!(c.posts));
    }
    #[test]
    fn responses_with_port_markets() {
        for seed in [741, 19, 49283] {
            exercise_market(seed)
        }
    }
    fn exercise_market(seed: u32) {
        let mut g = settled_world(seed);
        let long = std::env::var("SW_MATRIX").as_deref() == Ok("long");
        let days = if long { 180 } else { 18 };
        let mut offered = [0u32; 28];
        let mut paid = [[0u32; 2]; 28];
        let mut success = [[0u32; 2]; 28];
        for day in 1..=days {
            for _ in 0..crate::climate::DAY {
                g.step()
            }
            g.speed = 0;
            let mut v = g.voyage.take().unwrap();
            for k in 0..COUNT {
                let b = &v.frontier.posts[k];
                let book = serde_json::json!(b.petitions);
                if let Some(r) = book["recent"].as_array().unwrap().last() {
                    if r["started"].as_u64().unwrap() + 4 == day
                        && r["result"].as_u64().unwrap() > 0
                    {
                        success[r["topic"].as_u64().unwrap() as usize]
                            [r["choice"].as_u64().unwrap() as usize] += 1;
                    }
                }
                let r = &book["current"];
                if !r["choice"].is_null() || r.is_null() {
                    continue;
                }
                let topic = r["topic"].as_u64().unwrap() as usize;
                let posted = r["posted"].as_u64().unwrap() as u32;
                if posted as u64 == day {
                    offered[topic] += 1
                }
                let plan = details(k)[topic % 4];
                let prefer = usize::from(paid[topic][0] > paid[topic][1]);
                let food = b.food;
                let people = b.people;
                for choice in [prefer, 1 - prefer] {
                    let n = 1 + choice * 3;
                    if plan[n] == 0 && food < u32::from(plan[n + 1]) + (people + 3) / 4 {
                        continue;
                    }
                    if plan[n + 2] == 5 && people == 12 {
                        continue;
                    }
                    let rev = v.frontier.revision;
                    let order = || Order::Petition {
                        island: k,
                        tick: g.tick,
                        posted,
                        topic,
                        choice: choice as u8,
                    };
                    if v.explore_outer(&g, rev, order()) {
                        paid[topic][choice] += 1;
                        assert!(
                            !v.explore_outer(&g, rev, order())
                                && !v.explore_outer(&g, rev + 1, order())
                        );
                        break;
                    }
                }
            }
            g.voyage = Some(v);
            if day % 6 == 0 {
                g = storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
            }
        }
        let posts = &g.voyage.as_ref().unwrap().frontier.posts;
        let hunger = posts.iter().map(|p| p.hunger).sum::<u32>();
        let people = posts.iter().map(|p| p.people).sum::<u32>();
        let sold = posts.iter().map(|p| p.sold).sum::<u32>();
        assert!(paid.iter().flatten().sum::<u32>() > 0);
        println!(
            "PETITION_MARKET {}",
            serde_json::json!({"seed":seed,"days":days,"offered":offered,"paid":paid,"benefit":success,"hunger":hunger,"people":people,"sold":sold,"posts":posts})
        );
    }
}
