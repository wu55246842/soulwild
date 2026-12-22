//! Optional tide-cave expeditions. The three chart fragments point to distinct
//! ruins on the current world's map, one new destination per chapter.
use crate::{
    sim::{Game, Mind},
    voyage::Voyage,
    world::{distance, hash},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
#[path = "tide.rs"]
mod tide;
use tide::Board;
#[path = "forge.rs"]
mod forge;
#[path = "tactician.rs"]
mod tactician;
use forge::{Craft, Tool};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Dive {
    pub site: usize,
    pub team: [usize; 2],
    pub event: u8,
    pub tick: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bell: bool,
    pub moves: Vec<u8>,
    pub outcome: Option<End>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bonds: Option<[i16; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize: Option<Prize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub craft: Option<Craft>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equipped: Option<usize>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum End {
    Lost,
    Won,
    Left,
}
#[derive(Serialize, Deserialize, Clone, Debug, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Split {
    Sell,
    Supply,
    Gift,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Prize {
    pub split: Split,
    pub gold: u32,
    pub herbs: u32,
    pub ore: u32,
    pub port: usize,
    pub trust: i32,
}
impl Board {
    fn prize(&self, seed: u32, split: Split) -> Prize {
        let pearls = self.pearls + if self.bell { 4 } else { 0 };
        let value = 4 + self.site as u32 * 2 + u32::from(self.level + pearls);
        let mut r = Prize {
            port: island(seed, self.site),
            split,
            gold: 0,
            herbs: 0,
            ore: 0,
            trust: 0,
        };
        match split {
            Split::Sell => r.gold = value,
            Split::Supply => {
                r.ore = 1 + self.site as u32;
                r.herbs = 1 + u32::from(pearls) / 3;
            }
            Split::Gift => {
                r.herbs = 2 + u32::from(pearls) / 2;
                r.trust = (value / 2) as i32;
            }
        }
        r
    }
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Enter { site: usize, team: [usize; 2] },
    Move { choice: u8, turn: usize },
    Claim { run: usize, split: Split },
    Forge { offer: Craft },
    Equip { run: Option<usize> },
    Bell { enabled: bool },
    Leave,
}
fn island(seed: u32, site: usize) -> usize {
    let h = hash(seed ^ 0x975aba);
    (h as usize % 5 + site * (1 + ((h >> 12) % 4) as usize)) % 5
}
fn chapter(site: usize) -> u8 {
    1 + 8 * site as u8
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Study {
    pub generation: u64,
    pub instance: String,
    pub run: usize,
    pub step: usize,
    #[serde(default)]
    pub branch: Option<Vec<u8>>,
    #[serde(default)]
    pub auto: bool,
}
impl Voyage {
    pub fn study(&self, g: &Game, q: Study) -> Option<Value> {
        if self.id != q.instance {
            return None;
        }
        let mut d = self.dives.get(q.run)?.clone();
        if d.outcome.is_none() || q.step > d.moves.len() {
            return None;
        }
        let next = d.moves.get(q.step).copied();
        d.moves.truncate(q.step);
        let practice = q.branch.is_some();
        if q.auto && !practice {
            return None;
        }
        let mut branch = q.branch.unwrap_or_default();
        if branch.len() > 15 {
            return None;
        }
        let mut b = self.replay(g, &d)?;
        for &m in &branch {
            if !b.advance(m) {
                return None;
            }
        }
        if q.auto {
            if b.depth < 3 || b.end().is_some() {
                return None;
            }
            while b.end().is_none() {
                let m = b.advice()?;
                if !b.advance(m) {
                    return None;
                }
                branch.push(m);
            }
        }
        let options = if practice { b.options() } else { vec![] };
        Some(json!({"board":b,"next":next,"end":b.end(),"branch":branch,"options":options}))
    }
    fn replay(&self, g: &Game, d: &Dive) -> Option<Board> {
        if d.moves.len() > 32 {
            return None;
        }
        let roles = self.callings.as_ref()?;
        let mut b = Board::new(
            g.map.seed,
            d.site,
            self.difficulty,
            d.team.map(|i| roles[i].role),
        );
        if d.bell {
            if g.schema < 18 {
                return None;
            }
            b.ring();
        }
        if let Some(k) = d.equipped {
            let c = self.dives.get(k)?.craft.as_ref()?;
            b.tool = Some(c.tool);
            b.rare = c.gain == 3;
            if c.tool == Tool::Lantern {
                b.charge = if b.rare { 2 } else { 1 };
            }
        }
        for &m in &d.moves {
            if !b.advance(m) {
                return None;
            }
        }
        Some(b)
    }
    pub fn diving(&self) -> bool {
        self.dives.last().is_some_and(|d| d.outcome.is_none())
    }
    pub fn dives_valid(&self, g: &Game) -> bool {
        if self.dives.is_empty() {
            return true;
        }
        g.schema >= 16
            && self.difficulty <= 2
            && self.harbors.is_some()
            && self.callings.is_some()
            && self.dives.len() <= 9
            && self.dives.iter().enumerate().all(|(n, d)| {
                let [i, j] = d.team;
                d.site < 3
                    && i < 3
                    && j < 3
                    && i != j
                    && self.craft_valid(g, n, d)
                    && d.tick <= g.tick
                    && d.event <= self.event
                    && d.event >= chapter(d.site)
                    && (d.event == 1
                        || self
                            .history
                            .get(d.event as usize - 2)
                            .is_some_and(|h| h.tick <= d.tick))
                    && (d.event == self.event
                        || self
                            .history
                            .get(d.event as usize - 1)
                            .is_some_and(|h| h.tick >= d.tick))
                    && match d.outcome {
                        Some(End::Won) => d
                            .bonds
                            .is_some_and(|b| b.iter().all(|x| (0..=3).contains(x))),
                        _ => d.bonds.is_none(),
                    }
                    && (n == 0
                        || (self.dives[n - 1].tick <= d.tick && self.dives[n - 1].event <= d.event))
                    && self.dives[..n].iter().filter(|r| r.site == d.site).count() < 3
                    && !self.dives[..n]
                        .iter()
                        .any(|r| r.site == d.site && r.outcome == Some(End::Won))
                    && d.prize.as_ref().map_or(true, |p| {
                        d.outcome == Some(End::Won)
                            && self
                                .replay(g, d)
                                .is_some_and(|b| b.prize(g.map.seed, p.split) == *p)
                    })
                    && (d.outcome.is_some()
                        || (n + 1 == self.dives.len()
                            && g.speed == 0
                            && d.event == self.event
                            && d.tick == g.tick))
                    && self.replay(g, d).is_some_and(|b| match d.outcome {
                        Some(End::Left) => b.end().is_none(),
                        other => b.end() == other,
                    })
            })
    }
    fn can_dive(&self, g: &Game, site: usize) -> bool {
        site < 3
            && self.event >= chapter(site)
            && self.harbors.is_some()
            && self.callings.is_some()
            && !self.diving()
            && g.schema >= 16
            && g.speed == 0
            && self.ledger.food >= 1
            && !self
                .dives
                .iter()
                .any(|r| r.site == site && r.outcome == Some(End::Won))
            && self.dives.iter().filter(|r| r.site == site).count() < 3
            && !self.challenging()
            && self.watch().is_none()
            && self.distress().is_none()
            && self.field().is_none()
            && self.mail_run().is_none()
    }
    pub fn dive_order(&mut self, g: &Game, act: Action) -> bool {
        if g.speed != 0 {
            return false;
        }
        match act {
            Action::Enter { site, team: [i, j] } => {
                if i >= 3 || !self.can_dive(g, site) || self.partner(g, i) != Some(j) {
                    return false;
                }
                self.ledger.food -= 1;
                self.dives.push(Dive {
                    site,
                    team: [i, j],
                    event: self.event,
                    tick: g.tick,
                    bell: false,
                    moves: vec![],
                    outcome: None,
                    bonds: None,
                    prize: None,
                    craft: None,
                    equipped: None,
                });
            }
            Action::Move { choice, turn } => {
                if !self.diving() {
                    return false;
                }
                let d = self.dives.last().unwrap();
                let Some(mut b) = self.replay(g, d) else {
                    return false;
                };
                if b.turn != turn || !b.advance(choice) {
                    return false;
                }
                let run = self.dives.last_mut().unwrap();
                run.moves.push(choice);
                run.outcome = b.end();
                if run.outcome == Some(End::Won) {
                    let [i, j] = run.team;
                    let bonus = if b.used == [true, true] { 3 } else { 2 };
                    run.bonds = Some([(i, j), (j, i)].map(|(a, b)| {
                        let t = &mut self.people[a].trust[b];
                        let change = (100 - *t).clamp(0, bonus);
                        *t += change;
                        change
                    }));
                }
            }
            Action::Claim { run, split } => {
                let Some(d) = self.dives.get(run) else {
                    return false;
                };
                if self.diving() || d.outcome != Some(End::Won) || d.prize.is_some() {
                    return false;
                }
                let Some(b) = self.replay(g, d) else {
                    return false;
                };
                let prize = b.prize(g.map.seed, split);
                if split == Split::Gift {
                    let p = &mut self.ports[prize.port];
                    if p.stock[2] + prize.herbs >= 1_000_000 {
                        return false;
                    }
                    p.stock[2] += prize.herbs;
                    p.goodwill(prize.trust);
                } else {
                    if self.ledger.gold + prize.gold >= 100_000_000
                        || self.ledger.ore + prize.ore >= 100_000_000
                        || self.ledger.herb + prize.herbs >= 100_000_000
                    {
                        return false;
                    }
                    self.ledger.gold += prize.gold;
                    self.ledger.herb += prize.herbs;
                    self.ledger.ore += prize.ore;
                }
                self.dives[run].prize = Some(prize);
            }
            Action::Forge { offer } => return self.forge(g, offer),
            Action::Equip { run } => return self.equip(run),
            Action::Bell { enabled } => {
                if g.schema < 18 || !self.diving() {
                    return false;
                }
                let d = self.dives.last_mut().unwrap();
                if !d.moves.is_empty() || d.bell == enabled {
                    return false;
                }
                d.bell = enabled;
            }
            Action::Leave => {
                if !self.diving() {
                    return false;
                }
                self.dives.last_mut().unwrap().outcome = Some(End::Left);
            }
        }
        true
    }
    fn decline(&self, g: &Game, i: usize) -> Option<&'static str> {
        let a = &g.agents[i];
        if self.busy(i) || a.feelings.remaining > 0 {
            Some("busy")
        } else if !Mind::allowed_goals(&a.persona).contains(&"探险") {
            Some("ban")
        } else if a.hp < 30 || a.energy < 12 {
            Some("weak")
        } else if a.wary() && a.mind.nature == "谨慎" {
            Some("wary")
        } else {
            None
        }
    }
    fn partner(&self, g: &Game, i: usize) -> Option<usize> {
        let roles = self.callings.as_ref()?;
        if self.decline(g, i).is_some() {
            return None;
        }
        (0..3)
            .filter(|&j| {
                j != i
                    && self.decline(g, j).is_none()
                    && self.people[j].trust[i] >= -5
                    && self.people[i].trust[j] >= -5
            })
            .max_by_key(|&j| {
                let trust = i32::from(self.people[i].trust[j]);
                let affinity = match (g.agents[i].mind.nature.as_str(), roles[j].role) {
                    ("谨慎", 1 | 2) | ("好奇", 0 | 5) | ("勇敢", 4) | ("精明", 3) => 5,
                    ("仁慈", _) if g.agents[j].hp < 75 => 4,
                    _ => 0,
                };
                (
                    trust + affinity + 3 * i32::from(roles[i].role != roles[j].role),
                    std::cmp::Reverse(j),
                )
            })
    }
    pub fn cave_memory(&self, i: usize) -> String {
        let mut facts = String::new();
        for d in self
            .dives
            .iter()
            .rev()
            .filter(|d| d.team.contains(&i) && d.outcome.is_some())
            .take(3)
        {
            let slot = usize::from(d.team[1] == i);
            let name = ["盐晶回廊", "鲸骨沉井", "鸣潮王座"][d.site];
            let result = match d.outcome {
                Some(End::Won) => "压制了守卫",
                Some(End::Left) => "主动撤回",
                _ => "败退",
            };
            let share = match d.prize.as_ref().map(|p| p.split) {
                Some(Split::Sell) => "，变卖入账",
                Some(Split::Gift) => "，捐药给当地港口",
                Some(Split::Supply) => "，换取铜和药草",
                None => "",
            };
            let change = d.bonds.map_or(0, |b| b[slot]);
            facts.push_str(&format!(
                "第{}步与旅人{}在{name}{result}{share}，信任增加{change}。",
                d.tick,
                d.team[1 - slot] + 1
            ));
        }
        facts
    }
    fn honors(&self, g: &Game) -> Value {
        // Derive honors only from actual wins. Practice has no path to this log.
        let mut medals = [0u8; 3];
        let mut clears = 0;
        let mut points = 0u32;
        let mut scores = vec![];
        for (run, d) in self.dives.iter().enumerate() {
            if !d.bell || d.outcome != Some(End::Won) {
                continue;
            }
            let Some(b) = self.replay(g, d) else {
                continue;
            };
            let goals = [d.moves.starts_with(&[1, 1, 1]), b.linked, b.life >= 7];
            let earned = goals.iter().filter(|&&ok| ok).count() as u8;
            medals[d.site] = earned;
            let score = 100
                + 25 * u32::from(self.difficulty)
                + 20 * u32::from(earned)
                + u32::from(b.life + b.pearls)
                + 5 * b.turns_left as u32;
            points += score;
            clears += 1;
            scores.push(json!({"run":run,"goals":goals,"score":score,"life":b.life,
                "pearls":b.pearls,"left":b.turns_left}));
        }
        json!({"clears":clears,"points":points,"medals":medals,"scores":scores})
    }
    pub fn grotto_info(&self, g: &Game) -> Option<Value> {
        self.callings.as_ref()?;
        self.harbors.as_ref()?;
        let sites = [0, 1, 2].map(|i| {
            let k = island(g.map.seed, i);
            let pos = g.map.landmark(k as u8 + 1, "ruin").pos;
            let home = g.map.landmark(k as u8 + 1, "village").pos;
            json!({"id":i,"island":k,"pos":pos,"distance":distance(pos,home),
                "chapter":chapter(i),"open":self.event>=chapter(i),"ready":self.can_dive(g,i),
                "won":self.dives.iter().any(|r|r.site==i && r.outcome==Some(End::Won)),
                "tries":self.dives.iter().filter(|r|r.site==i).count()})
        });
        let crew =
            [0, 1, 2].map(|i| json!({"invite":self.partner(g,i),"decline":self.decline(g,i)}));
        let claims: Vec<_> = self
            .dives
            .iter()
            .enumerate()
            .filter(|(_, r)| r.outcome == Some(End::Won) && r.prize.is_none())
            .filter_map(|(i, r)| {
                let b = self.replay(g, r)?;
                let options =
                    [Split::Sell, Split::Supply, Split::Gift].map(|s| b.prize(g.map.seed, s));
                Some(json!({"run":i,"options":options}))
            })
            .collect();
        let board = self.dives.last().and_then(|d| self.replay(g, d));
        let moves = board.as_ref().map(Board::options);
        let advice = board
            .as_ref()
            .filter(|_| self.diving())
            .and_then(Board::advice);
        Some(
            json!({"honors":self.honors(g),"sites":sites,"crew":crew,"active":self.diving(),"runs":self.dives,"board":board,"advice":advice,"link":board.as_ref().map(Board::link),"moves":moves,"claims":claims,"cores":self.forge_info(g)}),
        )
    }
}
#[cfg(test)]
#[path = "../tests/internal/undertow.rs"]
mod undertow;

#[cfg(test)]
mod tests {
    use super::*;
    fn game() -> (Game, Voyage) {
        let mut g = Game::new(741);
        g.schema = crate::storage::LATEST;
        g.speed = 0;
        let mut v = Voyage::new("cave".into(), false, 1);
        v.callings = Some([0, 1, 2].map(crate::calling::Calling::new));
        v.harbors = Some(Default::default());
        (g, v)
    }
    #[test]
    fn both_skills_raise_mutual_trust_and_only_participants_remember() {
        let (g, mut v) = game();
        let team = [0, v.partner(&g, 0).unwrap()];
        assert!(v.dive_order(&g, Action::Enter { site: 0, team }));
        for choice in [0, 0, 0, 5, 6, 3, 3, 4, 2] {
            if !v.diving() {
                break;
            }
            let turn = v.dives[0].moves.len();
            assert!(v.dive_order(&g, Action::Move { choice, turn }));
        }
        assert_eq!(v.dives[0].bonds, Some([3, 3]));
        assert_eq!(v.people[0].trust[team[1]], 3);
        assert_eq!(v.people[team[1]].trust[0], 3);
        let mut results = vec![];
        for split in [Split::Gift, Split::Supply, Split::Sell] {
            let mut branch = v.clone();
            assert!(branch.dive_order(&g, Action::Claim { run: 0, split }));
            assert!(!branch.dive_order(&g, Action::Claim { run: 0, split }));
            assert!(!branch.dive_order(&g, Action::Enter { site: 0, team }));
            assert!(branch.dives_valid(&g));
            for i in 0..3 {
                assert_eq!(
                    branch.cave_memory(i).contains("盐晶回廊"),
                    team.contains(&i)
                );
            }
            results.push(branch);
        }
        assert!(results[0].ports[island(g.map.seed, 0)].stock[2] > 12);
        assert!(results[1].ledger.ore > v.ledger.ore);
        assert!(results[2].ledger.gold > v.ledger.gold);
    }
    #[test]
    fn rations_locks_and_withdrawal() {
        let (g, mut v) = game();
        let team = [0, v.partner(&g, 0).unwrap()];
        let food = v.ledger.food;
        assert!(!v.dive_order(&g, Action::Enter { site: 1, team }));
        assert!(!v.dive_order(
            &g,
            Action::Enter {
                site: 0,
                team: [0, 0]
            }
        ));
        for _ in 0..3 {
            assert!(v.dive_order(&g, Action::Enter { site: 0, team }));
            assert!(v.blocked() && v.dives_valid(&g));
            assert!(!v.dive_order(&g, Action::Enter { site: 0, team }));
            assert!(v.dive_order(&g, Action::Leave));
            assert!(!v.dive_order(&g, Action::Leave));
        }
        assert!(!v.dive_order(&g, Action::Enter { site: 0, team }));
        assert_eq!(v.ledger.food, food - 3);
    }
    #[test]
    fn reloading_replays_without_awarding_again() {
        let (mut g, mut v) = game();
        let team = [0, v.partner(&g, 0).unwrap()];
        assert!(v.dive_order(&g, Action::Enter { site: 0, team }));
        for (turn, choice) in [1, 0, 0, 3, 3, 4, 2].into_iter().enumerate() {
            assert!(v.dive_order(&g, Action::Move { choice, turn }));
            assert!(!v.dive_order(&g, Action::Move { choice, turn }));
            g.voyage = Some(v);
            let raw = serde_json::to_vec(&g).unwrap();
            g = crate::storage::decode(&raw).unwrap();
            v = g.voyage.take().unwrap();
        }
        assert!(v.dive_order(
            &g,
            Action::Claim {
                run: 0,
                split: Split::Sell
            }
        ));
        g.voyage = Some(v);
        let save = serde_json::to_value(&g).unwrap();
        assert!(crate::storage::decode(&serde_json::to_vec(&save).unwrap()).is_ok());
        for (path, value) in [
            ("/moves/0", json!(6)),
            ("/prize/gold", json!(900)),
            ("/outcome", json!("left")),
            ("/site", json!(10)),
            ("/team/1", json!(0)),
            ("/moves", json!(vec![0; 40])),
        ] {
            let mut forged = save.clone();
            *forged["voyage"]["dives"][0].pointer_mut(path).unwrap() = value;
            assert!(
                crate::storage::decode(&serde_json::to_vec(&forged).unwrap()).is_err(),
                "{path}"
            );
        }
    }
    #[test]
    fn traveler_can_decline_and_change_partner() {
        let mut g = Game::new(741);
        let mut v = Voyage::new("caves".into(), false, 1);
        v.callings = Some([0, 1, 2].map(crate::calling::Calling::new));
        for a in &mut g.agents {
            a.persona.soul = "谨慎".into();
            a.persona.prompt = "探险".into();
        }
        v.people[0].trust[2] = 12;
        assert_eq!(v.partner(&g, 0), Some(2));
        g.agents[2].persona.soul = "绝不探险".into();
        assert_eq!(v.decline(&g, 2), Some("ban"));
        assert_eq!(v.partner(&g, 0), Some(1));
        v.people[1].trust[0] = -6;
        assert_eq!(v.partner(&g, 0), None);
        g.agents[0].energy = 0;
        assert_eq!(v.decline(&g, 0), Some("weak"));
    }
    #[test]
    fn chart_uses_three_real_islands() {
        for seed in [0, 741, 19, 49283, u32::MAX] {
            let mut ids = [0, 1, 2].map(|k| island(seed, k));
            ids.sort();
            assert!(ids[0] < ids[1] && ids[1] < ids[2] && ids[2] < 5);
        }
    }
}
