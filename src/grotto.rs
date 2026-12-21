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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Dive {
    pub site: usize,
    pub team: [usize; 2],
    pub event: u8,
    pub tick: u64,
    pub moves: Vec<u8>,
    pub outcome: Option<End>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum End {
    Lost,
    Won,
    Left,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Enter { site: usize, team: [usize; 2] },
    Move { choice: u8, turn: usize },
    Leave,
}
fn island(seed: u32, site: usize) -> usize {
    let h = hash(seed ^ 0x975aba);
    (h as usize % 5 + site * (1 + ((h >> 12) % 4) as usize)) % 5
}
fn chapter(site: usize) -> u8 {
    1 + 8 * site as u8
}
impl Voyage {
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
            && self.harbors.is_some()
            && self.callings.is_some()
            && self.dives.len() <= 9
            && self.dives.iter().enumerate().all(|(n, d)| {
                let [i, j] = d.team;
                d.site < 3
                    && i < 3
                    && j < 3
                    && i != j
                    && d.tick <= g.tick
                    && d.event <= self.event
                    && d.event >= chapter(d.site)
                    && (n == 0
                        || (self.dives[n - 1].tick <= d.tick && self.dives[n - 1].event <= d.event))
                    && self.dives[..n].iter().filter(|r| r.site == d.site).count() < 3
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
                    moves: vec![],
                    outcome: None,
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
    pub fn grotto_info(&self, g: &Game) -> Option<Value> {
        self.callings.as_ref()?;
        self.harbors.as_ref()?;
        let sites = [0, 1, 2].map(|i| {
            let k = island(g.map.seed, i);
            let pos = g.map.landmark(k as u8 + 1, "ruin").pos;
            let home = g.map.landmark(k as u8 + 1, "village").pos;
            json!({"id":i,"island":k,"pos":pos,"distance":distance(pos,home),
                "chapter":chapter(i),"open":self.event>=chapter(i),"ready":self.can_dive(g,i),
                "tries":self.dives.iter().filter(|r|r.site==i).count()})
        });
        let crew =
            [0, 1, 2].map(|i| json!({"invite":self.partner(g,i),"decline":self.decline(g,i)}));
        let board = self.dives.last().and_then(|d| self.replay(g, d));
        let moves = board.as_ref().map(Board::options);
        Some(
            json!({"sites":sites,"crew":crew,"active":self.diving(),"runs":self.dives,"board":board,"moves":moves}),
        )
    }
}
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
