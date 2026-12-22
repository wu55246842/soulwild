//! A victory supplies one core. Its grade comes from the immutable route,
//! so a reload or a different reward split cannot reroll it.
use super::*;
use crate::voyage::{Bond, Cargo};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    Plate,
    Line,
    Lantern,
}
const TOOLS: [Tool; 3] = [Tool::Plate, Tool::Line, Tool::Lantern];
impl Tool {
    fn cost(self) -> Cargo {
        let mut c = Cargo::default();
        match self {
            Self::Plate => c.ore = 2,
            Self::Line => {
                c.wood = 1;
                c.gold = 2;
            }
            Self::Lantern => {
                c.ore = 1;
                c.herb = 1;
            }
        }
        c
    }
    fn charges(self, b: &mut Bond) -> &mut u8 {
        match self {
            Self::Plate => &mut b.armor,
            Self::Line => &mut b.rope,
            Self::Lantern => &mut b.lamp,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Craft {
    pub run: usize,
    pub owner: usize,
    pub tool: Tool,
    pub cost: Cargo,
    pub before: u8,
    pub gain: u8,
    pub tick: u64,
    pub completed: usize,
}
impl Dive {
    fn rare(&self) -> bool {
        self.moves.iter().take(3).filter(|&&m| m == 1).count() >= 2
    }
    pub(super) fn core_gain(&self) -> u8 {
        if self.rare() {
            3
        } else {
            2
        }
    }
}
impl Voyage {
    fn recipe(&self, g: &Game, run: usize, owner: usize, tool: Tool) -> Option<Craft> {
        let d = self.dives.get(run)?;
        if d.outcome != Some(End::Won) || d.craft.is_some() || self.diving() {
            return None;
        }
        let person = self.people.get(owner)?;
        let before = match tool {
            Tool::Plate => person.armor,
            Tool::Line => person.rope,
            Tool::Lantern => person.lamp,
        };
        Some(Craft {
            run,
            owner,
            tool,
            cost: tool.cost(),
            before,
            gain: d.core_gain(),
            tick: g.tick,
            completed: self.dives.len(),
        })
    }
    pub(super) fn forge(&mut self, g: &Game, offer: Craft) -> bool {
        let (run, owner, tool) = (offer.run, offer.owner, offer.tool);
        if g.schema < 17
            || g.speed != 0
            || self.recipe(g, run, owner, tool).as_ref() != Some(&offer)
            || offer.before + offer.gain > 12
            || !self.ledger.enough(&offer.cost)
        {
            return false;
        }
        self.ledger.pay(&offer.cost);
        *tool.charges(&mut self.people[owner]) += offer.gain;
        self.dives[run].craft = Some(offer);
        true
    }
    pub(super) fn craft_valid(&self, g: &Game, n: usize, d: &Dive) -> bool {
        if let Some(c) = &d.craft {
            if g.schema < 17
                || d.outcome != Some(End::Won)
                || c.run != n
                || c.owner >= 3
                || c.completed <= n
                || c.completed > self.dives.len()
                || c.tick > g.tick
                || (c.completed == self.dives.len() && self.diving())
                || c.tick < self.dives[c.completed - 1].tick
                || self.dives.get(c.completed).is_some_and(|r| r.tick < c.tick)
                || c.cost != c.tool.cost()
                || c.gain != d.core_gain()
                || c.before > 12 - c.gain
            {
                return false;
            }
        }
        if let Some(run) = d.equipped {
            if g.schema < 17 || run >= n {
                return false;
            }
            return self.dives[run]
                .craft
                .as_ref()
                .is_some_and(|c| c.completed <= n && d.team.contains(&c.owner));
        }
        true
    }
    pub(super) fn equip(&mut self, run: Option<usize>) -> bool {
        if !self.diving() {
            return false;
        }
        let index = self.dives.len() - 1;
        let d = &self.dives[index];
        if !d.moves.is_empty() || d.equipped == run {
            return false;
        }
        if let Some(k) = run {
            if k >= index
                || !self.dives[k]
                    .craft
                    .as_ref()
                    .is_some_and(|c| d.team.contains(&c.owner))
            {
                return false;
            }
        }
        self.dives[index].equipped = run;
        true
    }
    pub(super) fn forge_info(&self, g: &Game) -> Vec<Value> {
        self.dives
            .iter()
            .enumerate()
            .filter(|(_, d)| d.outcome == Some(End::Won))
            .map(|(run, d)| {
                let plans: Vec<_> = if g.speed == 0 && !self.diving() && d.craft.is_none() {
                    (0..3)
                        .flat_map(|i| {
                            TOOLS
                                .into_iter()
                                .filter_map(move |tool| self.recipe(g, run, i, tool))
                        })
                        .collect()
                } else {
                    vec![]
                };
                json!({"run":run,"rare":d.rare(),"gain":d.core_gain(),"plans":plans,"made":d.craft})
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "../tests/internal/forge.rs"]
mod tests;
