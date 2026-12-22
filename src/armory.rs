//! Expedition trophies. Lifetime clear counts are the source of materials.
//! Keep one copy per recipe, so spending and free stock are derived, never a second ledger.
use super::*;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Armory {
    owned: u32,
    equipped: [Option<usize>; 9],
    revision: u32,
}
// Permanent pieces tied to five ruins. Each yields one shard per clear, three per boss.
// Upgraded campaigns retain their victories. A shard cannot be resold.
const PRICE: [u32; 5] = [1, 2, 3, 4, 6];
impl Armory {
    pub(super) fn empty(&self) -> bool {
        self.revision == 0
    }
    fn spent(&self, k: usize) -> u32 {
        (0..5)
            .filter(|&n| self.owned & (1 << (k * 5 + n)) != 0)
            .map(|n| PRICE[n])
            .sum()
    }
    pub(super) fn valid(&self, q: &Quest, heroes: usize, schema: u32) -> bool {
        if self.owned >> 25 != 0
            || self.revision > 10_000_000
            || self.owned.count_ones() > self.revision
            || (self.revision > 0 && (schema < 31 || self.owned == 0))
        {
            return false;
        }
        let mut wear = 0;
        for (i, slot) in self.equipped.iter().enumerate() {
            let Some(n) = *slot else { continue };
            if n >= 25 || i >= heroes || self.owned & (1 << n) == 0 || wear & (1 << n) != 0 {
                return false;
            }
            wear |= 1 << n;
        }
        (0..5).all(|k| u64::from(self.spent(k))+q.satchel.spent(k) <= u64::from(q.cleared[k])+3*u64::from(q.bosses[k]))
    }
}
impl Quest {
    pub(super) fn shard_count(&self, k: usize) -> u32 {
        self.cleared[k] + 3 * self.bosses[k] - self.armory.spent(k) - self.satchel.spent(k) as u32
    }
    pub(in crate::living::village) fn armory_info(&self) -> serde_json::Value {
        let stock: [u32; 5] = std::array::from_fn(|k| self.shard_count(k));
        serde_json::json!({"stock":stock,"cost":PRICE,"provisions":self.pack_prices()})
    }
    pub(in crate::living::village::society) fn equip(
        &mut self,
        hero: usize,
        n: usize,
        revision: u32,
        craft: bool,
    ) -> bool {
        if self.party.is_some()
            || n >= 25
            || hero >= 9
            || revision != self.armory.revision
            || revision >= 10_000_000
        {
            return false;
        }
        let mask = 1 << n;
        if craft {
            if self.armory.owned & mask != 0 || self.shard_count(n / 5) < PRICE[n % 5] {
                return false;
            }
            self.armory.owned |= mask;
        } else if self.armory.owned & mask == 0 {
            return false;
        }
        let worn = &mut self.armory.equipped;
        if let Some(other) = worn.iter().position(|&s| s == Some(n)) {
            if other != hero {
                return false;
            }
            worn[hero] = None;
        } else {
            worn[hero] = Some(n);
        }
        self.armory.revision += 1;
        true
    }
}

// Equipment bonuses are party-wide and only apply when the bearer is in combat.
// Individual bonuses are bounded to keep even three specialists below the hit ceiling.
impl Armory {
    pub(super) fn apply(
        &self,
        team: &Team,
        heroes: &[Adventurer],
        stance: usize,
        intel: u32,
        storm: bool,
    ) -> Skills {
        let mut out = Skills::default();
        let round = team.round;
        let wounded = team
            .members
            .iter()
            .filter(|&&i| heroes[i].agent.hp < 60)
            .count();
        let tired = team.members.iter().any(|&i| heroes[i].agent.energy <= 24);
        let shell = team.boss && (team.k == 2 || team.k == 0 && round % 3 == 1);
        let weak = team.hp * 2 <= team.max_hp;
        for &i in &team.members {
            let Some(n) = self.equipped[i] else { continue };
            match n {
                0 if round == 1 => out.attack += 5,
                1 if shell => out.pierce += 6,
                2 if round == 1 => out.guard += 3,
                3 if stance == 1 => out.attack += 3,
                4 if team.boss && round % 3 == 1 => {
                    out.guard += 2;
                    out.pierce += 4
                }
                5 if round % 3 == 0 => out.attack += 6,
                6 if storm => out.guard += 3,
                7 if tired => out.attack += 3,
                8 if round % 3 == 0 => {
                    out.guard += 3;
                    out.heal += 3
                }
                9 if team.boss && round == 3 => {
                    out.attack += 8;
                    out.guard += 3
                }
                10 if !team.boss => out.attack += 3,
                11 if round % 2 == 0 => out.guard += 2,
                12 if stance == 2 => out.guard += 2,
                13 if intel > 0 => out.attack += 2 * intel.min(3),
                14 if shell => {
                    out.guard += 2;
                    out.attack += 4
                }
                15 if wounded > 0 => out.heal += 5,
                16 if round == 2 => out.heal += 10,
                17 if heroes[i].agent.hp <= 50 => out.guard += 3,
                18 if team.rescued => {
                    out.attack += 4;
                    out.heal += 4
                }
                19 if wounded >= 2 => {
                    out.guard += 2;
                    out.heal += 7
                }
                20 if weak => out.attack += 4,
                21 if round >= 4 => out.guard += 2,
                22 if team.boss && intel == 0 => out.heal += 4,
                23 if weak && team.boss => out.guard += 3,
                24 if stance == 0 && round % 2 == 1 => {
                    out.attack += 4;
                    out.heal += 4
                }
                _ => {}
            }
        }
        out
    }
}

impl Society {
    pub(in crate::living::village) fn armory_info(&self) -> serde_json::Value {
        self.era.quest.armory_info()
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::world;
    use super::*;
    fn team() -> Team {
        Team {
            members: [0, 1, 2],
            k: 0,
            boss: true,
            started: 1,
            next: 1,
            hp: 100,
            max_hp: 200,
            round: 1,
            last_hit: 0,
            rescued: false,
            spent:None,
        }
    }
    #[test]
    fn every_piece_has_a_distinct_trigger_and_cost() {
        let mut g = world(741);
        let mut v = g.voyage.take().unwrap();
        let s = v
            .living
            .as_mut()
            .unwrap()
            .villages
            .as_mut()
            .unwrap()
            .society
            .as_mut()
            .unwrap();
        s.recruit(&g);
        let mut heroes = s.heroes.clone();
        let mut q = Quest::default();
        q.cleared = [10; 5];
        q.bosses = [2; 5];
        let mut signatures = std::collections::HashSet::new();
        for n in 0..25 {
            let before = q.shard_count(n / 5);
            assert!(q.equip(0, n, n as u32, true));
            assert_eq!(before - q.shard_count(n / 5), PRICE[n % 5]);
            assert!(!q.equip(0, n, n as u32, false));
            assert!(!q.equip(1, n, n as u32 + 1, false));
            assert!(!q.equip(0, n, n as u32 + 1, true));
            assert!(q.armory.valid(&q, 3, 31));
            let mut sig = vec![];
            for x in 0..512u32 {
                let mut t = team();
                t.boss = x & 1 != 0;
                t.round = (x / 2) % 6 + 1;
                t.k = (x % 5) as usize;
                t.hp = if x & 4 == 0 { 50 } else { 200 };
                t.rescued = x & 8 != 0;
                heroes[0].agent.hp = if x & 16 != 0 { 42 } else { 96 };
                heroes[1].agent.hp = if x & 32 != 0 { 45 } else { 95 };
                heroes[0].agent.energy = if x & 64 != 0 { 12 } else { 54 };
                let a = q.armory.apply(
                    &t,
                    &heroes,
                    ((x / 13) % 3) as usize,
                    if x & 128 != 0 { 2 } else { 0 },
                    x & 256 != 0,
                );
                sig.push((a.attack, a.guard, a.pierce, a.heal));
            }
            assert!(sig.iter().any(|row| *row != (0, 0, 0, 0)), "inactive {n}");
            assert!(
                sig.iter().any(|row| *row == (0, 0, 0, 0)),
                "unconditional {n}"
            );
            assert!(signatures.insert(sig), "duplicate {n}");
        }
        assert_eq!(q.armory_info()["stock"], json!([0, 0, 0, 0, 0]));
        assert!(q.equip(0, 24, 25, false));
        assert!(q.equip(1, 24, 26, false));
        assert!(!q.armory.valid(&q, 1, 31));
        assert!(!q.armory.valid(&q, 3, 30));
        q.party = Some(team());
        assert!(!q.equip(1, 24, 27, false));
        assert!(q.armory.valid(&q, 3, 31));
        q.armory.equipped[0] = Some(24);
        assert!(!q.armory.valid(&q, 3, 31));
        q.armory.equipped[0] = None;
        q.cleared[0] -= 1;
        assert!(!q.armory.valid(&q, 3, 31));
    }
}
