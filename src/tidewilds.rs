//! Tidewilds. The signed watch log is the only expedition state saved.
//! UI previews, validation and live play share the same transition function.
use super::*;
use crate::{climate::DAY, world::hash};
use serde_json::{json, Value};

const WATCH: u64 = 90;
const ROUNDS: usize = 12;
const APT: [usize; 5] = [1, 1, 0, 2, 0];

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Atlas {
    traditions: [u8; 5],
    mentors: [u8; 3],
    levels: [u8; 5],
    seed: u32,
    logs: Vec<Run>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Run {
    port: usize,
    since: u64,
    nature: [u8; 3],
    moves: Vec<Move>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Move {
    tick: u64,
    action: u8,
    leader: u8,
    auto: bool,
}

#[derive(Clone, Debug, Serialize, Default)]
struct Region {
    port: usize,
    terrain: [u8; 12],
    storms: [usize; 3],
    seen: u16,
    stock: [i16; 3],
    works: [u8; 3],
    hp: i16,
    round: usize,
    tired: Option<usize>,
    hits: [i16; 3],
    rescues: u8,
    stores: u8,
}
#[derive(Clone, Debug, Default, Serialize)]
struct Survey {
    skills: [[u8; 3]; 3],
    charters: [u8; 5],
    levels: [u8; 5],
    tries: [u8; 5],
    earned: [bool; 5],
    camp: Region,
    nature: [u8; 3],
    difficulty: i16,
}
#[derive(Serialize, Clone)]
struct Forecast {
    action: usize,
    leader: usize,
    field: usize,
    yield_count: i16,
    cost: i16,
    strain: i16,
    deficit: i16,
    tier: u8,
    hp: i16,
    stock: [i16; 3],
    trained: bool,
    score: i32,
}
fn rank(x: u8) -> u8 {
    (x / 3).min(3)
}
fn best(a: [u8; 3]) -> usize {
    (0..3).max_by_key(|&k| (a[k], 3 - k)).unwrap()
}
fn portrait(g: &Game) -> [u8; 3] {
    std::array::from_fn(|i| {
        crate::sim::TRAITS
            .iter()
            .position(|&name| name == g.agents[i].mind.nature)
            .unwrap_or(2) as u8
    })
}
impl Region {
    fn new(seed: u32, port: usize, difficulty: i16, tradition: u8) -> Self {
        let key = hash(seed ^ (port as u32 + 1) * 71273);
        let mut terrain = std::array::from_fn(|i| (i % 6) as u8);
        for i in (1..12).rev() {
            terrain.swap(i, hash(key ^ i as u32) as usize % (i + 1));
        }
        let mut storms = [0, 1, 2];
        storms.rotate_left(key as usize % 3);
        if key & 4 != 0 {
            storms.swap(1, 2)
        }
        // The first threat always has a safe, reachable source on the beach.
        let beach = terrain
            .iter()
            .position(|&x| x as usize == storms[0])
            .unwrap();
        terrain.swap(beach, (key as usize / 11) % 3);
        let mut stock = [1; 3];
        if tradition != 0 {
            stock[tradition as usize - 1] += 1
        }
        Self {
            port,
            terrain,
            storms,
            stock,
            hp: 10 - difficulty * 2,
            ..Default::default()
        }
    }
    fn done(&self) -> bool {
        self.round == ROUNDS || self.hp == 0
    }
    fn won(&self) -> bool {
        self.round == ROUNDS && self.hp > 0
    }
    // The local economy breaks ties. A dedicated second level beats local custom.
    fn local(&self) -> usize {
        [0, 2, 1, 1, 2][self.port]
    }
    fn tradition(&self) -> usize {
        (0..3)
            .max_by_key(|&i| (self.works[i], i == self.local(), i == self.storms[0], 3 - i))
            .unwrap()
    }
    fn tier(&self) -> u8 {
        let sites = self.seen.count_ones();
        let built = self.works.iter().sum::<u8>();
        if sites >= 7 && built >= 3 {
            3
        } else if sites >= 5 && built >= 2 {
            2
        } else if sites >= 3 && built >= 1 {
            1
        } else {
            0
        }
    }
    fn open(&self, i: usize) -> bool {
        let has = |j: usize| self.seen & (1 << j) != 0;
        !has(i)
            && (i < 3
                || has(i - 3)
                || i % 3 > 0 && has(i - 1)
                || i % 3 < 2 && has(i + 1)
                || i < 9 && has(i + 3))
    }
    fn need(&self, wave: usize, difficulty: i16) -> [i16; 3] {
        let k = self.storms[wave];
        let mut need = [0; 3];
        need[k] = (5 + 2 * wave as i16 + difficulty - i16::from(self.works[k])).max(1);
        if wave > 0 {
            need[(k + 1) % 3] = wave as i16 + 1 + difficulty
        }
        need
    }
    fn forecast(&self, difficulty: i16) -> Vec<[i16; 3]> {
        (0..3).map(|wave| self.need(wave, difficulty)).collect()
    }
}
impl Survey {
    fn take(&mut self, action: usize, leader: usize) -> Option<Forecast> {
        let c = &mut self.camp;
        if c.done() || leader >= 3 || action > 16 {
            return None;
        }
        let wave = c.round / 4;
        let field = match action {
            0..=11 => usize::from(c.terrain[action] % 3),
            12..=14 => action - 12,
            15 => 2,
            _ => c.storms[wave],
        };
        let old = c.stock;
        let previous_hp = c.hp;
        let previous_tier = c.tier();
        let trait_match = APT[self.nature[leader] as usize] == field;
        let xp = &mut self.skills[leader][field];
        let trained = rank(*xp) > 0;
        let tired = c.tired == Some(leader);
        let mut strain = 0;
        let mut cost = 0;
        let mut yield_count = 0;
        let mut score = 0;
        let before = c.need(wave, self.difficulty);
        let need = |req: [i16; 3], stock: [i16; 3]| {
            (0..3).map(|j| (req[j] - stock[j]).max(0)).sum::<i16>()
        };
        match action {
            0..=11 => {
                if !c.open(action) {
                    return None;
                }
                let rough = c.terrain[action] >= 3;
                c.seen |= 1 << action;
                yield_count = 2
                    + i16::from(rough)
                    + i16::from(trait_match)
                    + i16::from(rank(*xp))
                    + i16::from(c.works[field] > 0)
                    - i16::from(tired);
                strain = i16::from(rough && !trained && !trait_match)
                    + i16::from(tired && self.difficulty == 2);
                c.stock[field] += yield_count;
                score += 10 + i32::from(yield_count) + i32::from(action >= 9) * 2;
            }
            12..=14 => {
                let level = c.works[field];
                cost = 1 + i16::from(level);
                if level >= 2
                    || c.stock[field] < cost
                    || !(0..12)
                        .any(|i| c.seen & (1 << i) != 0 && usize::from(c.terrain[i] % 3) == field)
                {
                    return None;
                }
                c.works[field] += 1;
                c.stock[field] -= cost;
                score += if level == 0 { 14 } else { 8 };
            }
            15 => {
                if c.hp >= 10 - self.difficulty * 2 || c.stock[2] < 1 {
                    return None;
                }
                cost = 1;
                c.stock[2] -= 1;
                c.hp = (c.hp + 2 + i16::from(trained)).min(10 - self.difficulty * 2);
                score += if previous_hp <= 3 { 21 } else { 1 };
            }
            _ => {
                if c.stores & (1 << wave) != 0 {
                    return None;
                }
                c.stores |= 1 << wave;
                for x in &mut c.stock {
                    *x += 1
                }
                yield_count = 1;
                score -= 4;
            }
        }
        c.hp = (c.hp - strain).max(0);
        let next = c.need(wave, self.difficulty);
        let deficit = need(next, c.stock);
        score += i32::from(need(before, old) - deficit) * (6 + 4 * (c.round % 4) as i32);
        score += i32::from(trait_match) * 2 - i32::from(tired) * 5 - i32::from(strain) * 8;
        if c.tier() > previous_tier {
            score += 11
        }
        if c.round % 4 == 3 && c.hp > 0 {
            for j in 0..3 {
                c.stock[j] = (c.stock[j] - next[j]).max(0)
            }
            c.hits[wave] = deficit;
            if deficit == 0 {
                c.rescues += 1
            }
            c.hp = (c.hp - deficit * 2).max(0);
        }
        c.round += 1;
        c.tired = Some(leader);
        let was = rank(*xp);
        if action < 16 {
            *xp = (*xp + 1).min(9)
        }
        if c.hp == 0 {
            score -= 1000
        }
        if c.done() && c.won() && c.tier() == 0 {
            score -= 80
        }
        Some(Forecast {
            action,
            leader,
            field,
            yield_count,
            cost,
            strain,
            deficit,
            tier: c.tier(),
            hp: c.hp,
            stock: c.stock,
            trained: rank(*xp) > was,
            score,
        })
    }
    fn options(&self) -> Vec<Forecast> {
        (0..17)
            .flat_map(|a| (0..3).filter_map(move |i| self.clone().take(a, i)))
            .collect()
    }
    fn recommend(options: &[Forecast]) -> Option<&Forecast> {
        options
            .iter()
            .max_by_key(|p| (p.score, 3 - p.leader, 17 - p.action))
    }
    fn settle(&mut self) {
        let c = &self.camp;
        if !c.done() {
            return;
        }
        let k = c.port;
        if c.won() {
            self.earned[k] = true;
            if c.tier() >= self.levels[k] && c.tier() > 0 {
                self.charters[k] = c.tradition() as u8 + 1;
                self.levels[k] = c.tier()
            }
        }
    }
}

impl Atlas {
    pub(super) fn empty(&self) -> bool {
        self.logs.is_empty()
            && self.mentors == [0; 3]
            && self.traditions == [0; 5]
            && self.levels == [0; 5]
            && self.seed == 0
    }
    fn revision(&self) -> usize {
        self.logs.iter().map(|r| r.moves.len() + 1).sum()
    }
    fn last(&self) -> Option<u64> {
        self.logs
            .last()
            .map(|r| r.moves.last().map_or(r.since, |m| m.tick))
    }
    fn replay(&self, difficulty: u8, now: u64, gate: u64, strict: bool) -> Option<Survey> {
        if self.logs.len() > 10
            || difficulty > 2
            || self.mentors.iter().any(|&x| x > 3)
            || (0..5).any(|i| {
                self.traditions[i] > 3
                    || self.levels[i] > 3
                    || (self.levels[i] == 0) != (self.traditions[i] == 0)
            })
        {
            return None;
        }
        let mut s = Survey {
            difficulty: i16::from(difficulty),
            charters: self.traditions,
            levels: self.levels,
            ..Default::default()
        };
        for (i, &k) in self.mentors.iter().enumerate() {
            if k != 0 {
                s.skills[i][k as usize - 1] = 3
            }
        }
        let mut last = gate;
        for (idx, r) in self.logs.iter().enumerate() {
            let k = r.port;
            if k >= 5
                || s.earned[k]
                || s.tries[k] >= 2
                || r.since < last
                || r.since > now
                || r.moves.len() > ROUNDS
                || r.nature.iter().any(|&n| n >= 5)
                || idx > 0 && !s.camp.done()
            {
                return None;
            }
            s.tries[k] += 1;
            s.nature = r.nature;
            s.camp = Region::new(self.seed, k, s.difficulty, s.charters[k]);
            if s.tries[k] == 2 {
                s.camp.stock[s.camp.storms[0]] += 1
            }
            last = r.since;
            for m in &r.moves {
                if m.tick < last
                    || m.tick > now
                    || m.tick - last > WATCH
                    || m.auto != (m.tick - last == WATCH)
                {
                    return None;
                }
                let (a, i) = (usize::from(m.action), usize::from(m.leader));
                if strict && m.auto {
                    let options = s.options();
                    let best = Survey::recommend(&options)?;
                    if (a, i) != (best.action, best.leader) {
                        return None;
                    }
                }
                s.take(a, i)?;
                last = m.tick;
            }
            s.settle();
        }
        if strict && !self.logs.is_empty() && !s.camp.done() && now - last >= WATCH {
            return None;
        }
        Some(s)
    }
    fn state(&self, difficulty: u8) -> Survey {
        self.replay(difficulty, u64::MAX, 0, false)
            .expect("validated expedition")
    }
    pub(super) fn valid(&self, v: &Voyage, g: &Game) -> bool {
        if self.empty() {
            return true;
        }
        if g.schema < 52
            || !v.has_island_council()
            || self.seed != g.map.seed
            || (v.legacy.is_none() && (self.mentors != [0; 3] || self.traditions != [0; 5]))
        {
            return false;
        }
        if self.logs.is_empty() && self.mentors == [0; 3] && self.traditions == [0; 5] {
            return false;
        }
        let gate = if self.logs.is_empty() {
            0
        } else if let Some(r) = v.history.get(7) {
            r.tick
        } else {
            return false;
        };
        self.replay(v.difficulty, g.tick, gate, true).is_some()
    }
    pub(super) fn inherit(&mut self, old: &Self, difficulty: u8, seed: u32) {
        if old.empty() {
            return;
        }
        let s = old.state(difficulty);
        self.seed = seed;
        self.traditions = s.charters;
        self.levels = s.levels;
        self.mentors = s.skills.map(|xp| {
            let k = best(xp);
            if xp[k] >= 3 {
                k as u8 + 1
            } else {
                0
            }
        });
        if self.mentors == [0; 3] && self.traditions == [0; 5] {
            self.seed = 0
        }
    }
    pub(super) fn recall(&self, i: usize, difficulty: u8) -> String {
        if self.empty() {
            return String::new();
        }
        let s = self.state(difficulty);
        let [food, wood, care] = s.skills[i].map(rank);
        format!(
            "潮境见习：采集{food}级，营造{wood}级，医护{care}级。五港留下{}项传统。",
            s.charters.iter().filter(|&&x| x > 0).count()
        )
    }
    pub(super) fn info(&self, v: &Voyage, g: &Game) -> Value {
        let mut s = self.state(v.difficulty);
        let active = !self.logs.is_empty() && !s.camp.done();
        let mut options = Vec::new();
        let mut choice = None;
        let mut need = Vec::new();
        if active && g.speed == 0 {
            options = s.options();
            choice = Survey::recommend(&options).map(|x| [x.action, x.leader]);
        }
        if active {
            need = s.camp.forecast(s.difficulty)
        }
        let mut preview = Vec::new();
        for k in 0..if g.speed == 0 { 5 } else { 0 } {
            let camp = Region::new(g.map.seed, k, s.difficulty, s.charters[k]);
            preview.push(json!({"port":k,"local":camp.local(),"storms":camp.storms,"ready":v.history.len()>=8&&!active&&s.tries[k]<2&&!s.earned[k]}))
        }
        // Only first landings and neighbours of surveyed sites are visible.
        let c = &mut s.camp;
        for i in 0..12 {
            if self.logs.is_empty() || !c.open(i) && c.seen & (1 << i) == 0 {
                c.terrain[i] = 6
            }
        }
        let due = if active {
            self.last().map(|t| t.saturating_add(WATCH))
        } else {
            None
        };
        json!({"revision":self.revision(),"active":active,"due":due,"state":s,"need":need,"preview":preview,
            "options":options,"choice":choice,"tier":s.camp.tier(),"leading":s.camp.tradition(),"won":s.camp.won()})
    }
}
impl Living {
    fn resolve_watch(&mut self, v: &mut Voyage, tick: u64, manual: Option<(usize, usize)>) -> bool {
        let a = &mut self.tidewilds;
        if a.logs.is_empty() {
            return false;
        }
        let mut s = a.state(v.difficulty);
        if s.camp.done() {
            return false;
        }
        let (action, leader) = if let Some(pair) = manual {
            pair
        } else {
            let opts = s.options();
            let Some(p) = Survey::recommend(&opts) else {
                return false;
            };
            (p.action, p.leader)
        };
        let Some(step) = s.take(action, leader) else {
            return false;
        };
        a.logs.last_mut().unwrap().moves.push(Move {
            tick,
            action: action as u8,
            leader: leader as u8,
            auto: manual.is_none(),
        });
        let c = &s.camp;
        if step.trained && v.people[leader].xp < 59900 {
            v.people[leader].xp += 1
        }
        let k = c.port;
        let town = &mut self.towns[k];
        let p = &mut v.ports[k];
        if c.round % 4 == 0 {
            let loss = c.hits[c.round / 4 - 1];
            if loss > 0 {
                town.health = (town.health - i32::from(loss.min(4))).max(0)
            }
        }
        if c.done() {
            if c.won() {
                p.goodwill(2 + i32::from(c.tier()));
                town.health = (town.health + 2 * i32::from(c.rescues)).min(100);
            } else {
                p.goodwill(-3);
                town.health = (town.health - 3).max(0);
            }
        }
        true
    }
    pub(super) fn wild_watch(&mut self, v: &mut Voyage, g: &Game) {
        if self
            .tidewilds
            .last()
            .is_some_and(|t| g.tick == t.saturating_add(WATCH))
        {
            self.resolve_watch(v, g.tick, None);
        }
    }
    pub(super) fn wild_dawn(&mut self, v: &mut Voyage, t: u64) {
        if self.tidewilds.empty() || t % (2 * DAY) != 0 {
            return;
        }
        let s = self.tidewilds.state(v.difficulty);
        for k in 0..5 {
            let level = u32::from(s.levels[k]);
            if level == 0 {
                continue;
            }
            let p = &mut v.ports[k];
            let town = &mut self.towns[k];
            let good = s.charters[k] as usize - 1;
            let amount = if level == 3 { 2 } else { 1 };
            p.stock[good] += amount.min(70u32.saturating_sub(p.stock[good]));
            if level >= 2 {
                town.health = (town.health + 1).min(100)
            }
            town.quote(p);
        }
    }
}
impl Voyage {
    pub(crate) fn wild_revision(&self) -> usize {
        self.living.as_ref().map_or(0, |l| l.tidewilds.revision())
    }
    pub(super) fn order_wilds(
        &mut self,
        g: &Game,
        revision: usize,
        action: u8,
        leader: u8,
    ) -> bool {
        if self.history.len() < 8 || self.wild_revision() != revision {
            return false;
        }
        let mut l = self.living.take().unwrap();
        let a = &mut l.tidewilds;
        let ok = if (20..25).contains(&action) && leader == 3 {
            let k = usize::from(action - 20);
            let s = a.state(self.difficulty);
            if (!a.logs.is_empty() && !s.camp.done()) || s.tries[k] >= 2 || s.earned[k] {
                false
            } else {
                a.seed = g.map.seed;
                a.logs.push(Run {
                    port: k,
                    since: g.tick,
                    nature: portrait(g),
                    moves: vec![],
                });
                true
            }
        } else if action == 17 && leader == 3 {
            // Accept the suggested play immediately. Only the clock can sign an automatic watch.
            let opts = a.state(self.difficulty).options();
            if let Some(p) = Survey::recommend(&opts) {
                l.resolve_watch(self, g.tick, Some((p.action, p.leader)))
            } else {
                false
            }
        } else if action <= 16 && leader < 3 {
            l.resolve_watch(self, g.tick, Some((action as usize, leader as usize)))
        } else {
            false
        };
        self.living = Some(l);
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage;
    fn start() -> Game {
        campaign(1)
    }
    fn campaign(difficulty: u8) -> Game {
        let mut g = crate::server::full_campaign(741, difficulty);
        g.speed = 0;
        assert!(!send(&mut g, 20, 3));
        while g.voyage.as_ref().unwrap().event < 25 {
            g.step();
            assert!(g.tick < 5400);
        }
        g.speed = 0;
        g
    }
    fn send(g: &mut Game, action: u8, leader: u8) -> bool {
        let mut v = g.voyage.take().unwrap();
        let ok = v.enterprise(
            g,
            Order::Tidewild {
                tick: g.tick,
                revision: v.wild_revision(),
                action,
                leader,
            },
        );
        g.voyage = Some(v);
        ok
    }
    fn read(g: &Game) -> Game {
        storage::decode(&serde_json::to_vec(g).unwrap()).unwrap()
    }
    fn book(g: &Game) -> &Atlas {
        &g.voyage
            .as_ref()
            .unwrap()
            .living
            .as_ref()
            .unwrap()
            .tidewilds
    }
    #[test]
    fn local_identity_and_player_specialization() {
        for (k, local) in [0, 2, 1, 1, 2].into_iter().enumerate() {
            let mut c = Region::new(741, k, 1, 0);
            c.works = [1; 3];
            assert_eq!(c.tradition(), local);
            for other in 0..3 {
                c.works = [1; 3];
                c.works[other] = 2;
                assert_eq!(c.tradition(), other);
            }
        }
    }
    #[test]
    fn coast_matrix() {
        for d in 0..3 {
            let (mut wins, mut full, mut blind, mut talents, mut towns) = (0, 0, 0, 0, 0);
            for seed in 0..200 {
                for k in 0..5 {
                    let mut s = Survey {
                        camp: Region::new(seed, k, d, 0),
                        difficulty: d,
                        nature: [
                            (seed % 5) as u8,
                            ((seed + 1) % 5) as u8,
                            ((seed + 3) % 5) as u8,
                        ],
                        ..Default::default()
                    };
                    assert!(s.camp.terrain[..3].contains(&(s.camp.storms[0] as u8)));
                    let mut b = s.clone();
                    while !b.camp.done() {
                        let i = (0..12).find(|&i| b.camp.open(i)).unwrap();
                        b.take(i, 0).unwrap();
                    }
                    blind += i32::from(b.camp.won());
                    while !s.camp.done() {
                        let opts = s.options();
                        let p = Survey::recommend(&opts).unwrap();
                        s.take(p.action, p.leader).unwrap();
                        assert_eq!((s.camp.hp, s.camp.stock), (p.hp, p.stock));
                        assert!(s.camp.stock.iter().all(|&x| x >= 0));
                    }
                    wins += i32::from(s.camp.won());
                    full += i32::from(s.camp.won() && s.camp.tier() == 3);
                    towns += i32::from(s.camp.won() && s.camp.tier() > 0);
                    talents += i32::from(s.skills.iter().flatten().any(|&n| n >= 3));
                }
            }
            println!("WILDS d={d} n=1000 wins={wins} cities={full} blind={blind} trained={talents} towns={towns}");
            assert!(wins > blind && wins > 300 && full > 0 && talents > 500);
            assert!([950..=1000, 780..=975, 300..=720][d as usize].contains(&wins));
        }
    }
    #[test]
    fn live_forecast_remains_read_only_and_unfinished_season_closes() {
        let mut g = start();
        assert!(send(&mut g, 23, 3));
        g.speed = 3;
        assert!(!send(&mut g, 17, 3));
        let v = g.voyage.as_ref().unwrap();
        let info = book(&g).info(v, &g);
        assert_eq!(info["options"], json!([]));
        assert_eq!(info["need"].as_array().unwrap().len(), 3);
        assert_eq!(info["due"], g.tick + WATCH);
        let mut next = Game::new(429);
        next.schema = storage::LATEST;
        let mut fresh = v.carry_over("fresh".into()).unwrap();
        fresh.living_legacy(v, &next);
        next.voyage = Some(fresh);
        assert!(book(&read(&next)).empty());
        for _ in 0..WATCH * 12 {
            g.step()
        }
        let verified = read(&g);
        assert!(book(&verified).state(1).camp.done());
        for _ in 0..DAY * 20 {
            g.step()
        }
        assert_eq!(book(&read(&g)).revision(), book(&verified).revision());
    }
    #[test]
    fn active_clock_and_replay_integrity() {
        let mut g = start();
        assert!(send(&mut g, 20, 3));
        assert!(!send(&mut g, 21, 3));
        assert!(!send(&mut g, 9, 0));
        assert!(!send(&mut g, 0, 3));
        assert!(!send(&mut g, 13, 0));
        assert!(send(&mut g, 0, 1));
        assert!(!send(&mut g, 0, 1));
        let rev = book(&g).revision();
        for _ in 0..WATCH - 1 {
            g.step()
        }
        assert_eq!(rev, book(&g).revision());
        g = read(&g);
        g.step();
        assert_eq!(rev + 1, book(&g).revision());
        let r = book(&g).logs.last().unwrap();
        assert!(r.moves[1].auto);
        let mut forged = json!(g);
        forged["voyage"]["living"]["tidewilds"]["logs"][0]["moves"][1]["leader"] =
            json!((r.moves[1].leader + 1) % 3);
        assert!(storage::decode(&serde_json::to_vec(&forged).unwrap()).is_err());
        for (k, x) in [
            ("port", json!(5)),
            ("nature", json!([8, 0, 0])),
            ("since", json!(u64::MAX)),
        ] {
            let mut bad = json!(g);
            bad["voyage"]["living"]["tidewilds"]["logs"][0][k] = x;
            assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err())
        }
        for _ in 0..WATCH * 12 {
            g.step()
        }
        assert!(book(&read(&g)).state(1).camp.done());
        assert!(!send(&mut g, 17, 3));
        assert!(g.voyage.as_ref().unwrap().recall(0).contains("潮境"));
    }
    #[test]
    fn failed_attempts_cost_health_and_stop_at_two() {
        let mut g = campaign(2);
        let mut v = g.voyage.take().unwrap();
        let k = 2;
        v.living.as_mut().unwrap().towns[k].health = 70;
        let initial = v.ports[k].trust;
        g.voyage = Some(v);
        for attempt in 0..2 {
            assert!(send(&mut g, 22, 3));
            let c = book(&g).state(2).camp;
            assert_eq!(c.stock[c.storms[0]], 1 + attempt);
            while !book(&g).state(2).camp.done() {
                let c = book(&g).state(2).camp;
                let n = (0..12)
                    .filter(|&i| c.open(i))
                    .max_by_key(|&i| c.terrain[i] % 3 != c.storms[c.round / 4] as u8)
                    .unwrap();
                assert!(send(&mut g, n as u8, 0));
            }
            assert!(!book(&g).state(2).camp.won());
        }
        assert!(!send(&mut g, 22, 3));
        let g = read(&g);
        let v = g.voyage.unwrap();
        assert_eq!(v.ports[k].trust, initial - 6);
        assert!(v.living.unwrap().towns[k].health <= 64);
    }
    #[test]
    fn five_shores_progress_and_legacy() {
        let mut g = start();
        for port in 0..5 {
            assert!(send(&mut g, 20 + port, 3));
            while send(&mut g, 17, 3) {}
            g = read(&g);
            let s = book(&g).state(1);
            if s.earned[port as usize] {
                assert!(!send(&mut g, 20 + port, 3))
            }
        }
        let s = book(&g).state(1);
        assert!(s.levels.iter().any(|&x| x != 0));
        assert!(s.skills.iter().flatten().any(|&x| x >= 3));
        let mut next = Game::new(743);
        next.schema = storage::LATEST;
        let v = g.voyage.as_ref().unwrap();
        let mut fresh = v.carry_over("wild".into()).unwrap();
        fresh.living_legacy(v, &next);
        next.voyage = Some(fresh);
        let next = read(&next);
        let mut v = next.voyage.unwrap();
        let mut living = v.living.take().unwrap();
        let n = living.tidewilds.state(1);
        assert_eq!(n.charters, s.charters);
        assert_eq!(n.levels, s.levels);
        assert_eq!(n.tries, [0; 5]);
        assert!(n.skills.iter().flatten().any(|&x| x == 3));
        let old = v.ports.clone();
        living.wild_dawn(&mut v, 2 * DAY);
        for k in 0..5 {
            if n.levels[k] > 0 {
                let j = n.charters[k] as usize - 1;
                assert_eq!(
                    v.ports[k].stock[j] - old[k].stock[j],
                    1 + u32::from(n.levels[k] == 3)
                );
            }
        }
    }
}
