//! The expedition shares the travel map, food, recovery and personal equipment.
// Teams use a separate encounter so the three story slots and ruins stay playable.
use super::*;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Team {
    members: [usize; 3],
    k: usize,
    boss: bool,
    started: u64,
    next: u64,
    hp: u32,
    max_hp: u32,
    round: u32,
    last_hit: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub(super) struct Quest {
    pub(super) party: Option<Team>,
    pub(super) stance: usize,
    pub(super) cleared: [u32; 5],
    pub(super) bosses: [u32; 5],
    retreats: u32,
    #[serde(default)]
    scouting: [u32; 5],
    ready: u32,
    log: Vec<(u32, usize, usize, [usize; 3], u32)>,
}
impl Quest {
    pub(super) fn on_team(&self, i: usize) -> bool {
        self.party.as_ref().is_some_and(|p| p.members.contains(&i))
    }
    pub(super) fn valid(&self, heroes: &[Adventurer], day: u32, g: &Game) -> bool {
        let team = |m: [usize; 3]| {
            m.iter().all(|&i| i < heroes.len()) && m[0] != m[1] && m[1] != m[2] && m[0] != m[2]
        };
        self.stance < 3
            && self.ready <= day + 4
            && self.retreats <= 10_000_000
            && self.scouting.iter().all(|&v| v <= 3)
            && self
                .cleared
                .iter()
                .chain(&self.bosses)
                .all(|&n| n <= 10_000_000)
            && self.bosses.iter().sum::<u32>() <= self.cleared.iter().sum::<u32>() / 2
            && self.log.len() <= 20
            && self.log.iter().all(|&(d, k, kind, m, value)| {
                d <= day && k < 5 && kind < 4 && team(m) && value <= 12
            })
            && self.party.as_ref().map_or(true, |p| {
                team(p.members)
                    && p.k < 5
                    && p.round <= 12
                    && p.last_hit < 200
                    && p.started <= g.tick
                    && g.tick - p.started <= 3 * DAY
                    && p.next <= g.tick + 45
                    && p.hp > 0
                    && p.hp <= p.max_hp
                    && (50..=450).contains(&p.max_hp)
                    && p.members.iter().all(|&i| {
                        let a = &heroes[i].agent;
                        a.dest.is_some_and(|id| {
                            g.map.sites[id].kind == "ruin"
                                && g.map.sites[id].island == p.k as u8 + 1
                        })
                    })
            })
    }
}
impl Society {
    pub(super) fn expedition(&mut self, g: &mut Game, ports: &mut [Port; 5], storm: bool) {
        let t = g.tick;
        let day = self.era.day;
        let q = &mut self.era.quest;
        if q.party.is_none() && day >= 4 && day >= q.ready && t % 60 == 0 && !storm {
            let wins = q.cleared.iter().sum::<u32>();
            let giants = q.bosses.iter().sum::<u32>();
            let boss = wins >= 2 * (giants + 1);
            let k = if boss { giants % 5 } else { wins % 5 } as usize;
            let p = &mut ports[k];
            if !p.route || p.stock[0] < 11 {
                return;
            }
            let target = g
                .map
                .sites
                .iter()
                .position(|s| s.island == k as u8 + 1 && s.kind == "ruin")
                .unwrap();
            let mut available: Vec<_> = self
                .heroes
                .iter()
                .enumerate()
                .filter(|(_, h)| h.agent.hp >= 54 && h.agent.feelings.remaining == 0)
                .map(|(i, _)| i)
                .collect();
            if available.len() < 3 {
                return;
            }
            available.sort_by_key(|&i| {
                let h = &self.heroes[i];
                (
                    h.brain
                        .battles
                        .saturating_sub(u32::from(h.brain.ambition == 2) * 2),
                    std::cmp::Reverse(h.agent.hp + if matches!(h.purpose, 0 | 3) { 10 } else { 0 }),
                )
            });
            let captain = available[0];
            available[1..].sort_by_key(|&j| {
                let h = &self.heroes[j];
                std::cmp::Reverse(
                    i32::from(self.heroes[captain].bonds[j + 3]) / 4
                        + if matches!(h.purpose, 5 | 8) { 9 } else { 0 }
                        + h.brain.gear as i32 * 3
                        - h.brain.battles.min(50) as i32
                        + h.agent.hp / 10,
                )
            });
            let members = [captain, available[1], available[2]];
            p.stock[0] -= 3;
            p.spent[0] += 3;
            for i in members {
                let a = &mut self.heroes[i].agent;
                a.cancel();
                a.bag.food += 1;
                a.dest = Some(target);
                a.path = g.map.path(a.pos, g.map.sites[target].pos);
            }
            let hp = if boss {
                181 + 14 * k as u32 + 15 * q.bosses[k].min(6)
            } else {
                58 + 8 * k as u32
            };
            q.party = Some(Team {
                members,
                k,
                boss,
                started: t,
                next: t,
                hp,
                max_hp: hp,
                round: 0,
                last_hit: 0,
            });
        }
        let Some(mut team) = q.party.take() else {
            return;
        };
        let m = team.members;
        let k = team.k;
        let mut moving = false;
        for i in m {
            let a = &mut self.heroes[i].agent;
            a.feelings.settle(t);
            if a.path.is_empty() {
                continue;
            }
            moving = true;
            if a.prepare(t) {
                let next = a.path.pop().unwrap();
                a.pos = next;
                a.energy -= 1;
                a.history.push(next);
                if a.history.len() > 90 {
                    a.history.remove(0);
                }
                if g.map.tiles[next] < 2 {
                    a.tired = if storm { 2 } else { 1 };
                }
            }
        }
        if t - team.started < 3 * DAY && (moving || team.next > t) {
            q.party = Some(team);
            return;
        }
        if !moving && t - team.started < 3 * DAY {
            team.round += 1;
            let power = m
                .iter()
                .map(|&i| {
                    let h = &self.heroes[i];
                    7 + h.brain.gear * 2
                        + u32::from(matches!(h.purpose, 0 | 3)) * 3
                        + u32::from(h.agent.energy > 24) * 2
                })
                .sum::<u32>();
            // Reef shell, storm pulse, ore armor, vine drain and the moon tide.
            let shield = if team.boss && ((k == 0 && team.round % 3 == 1) || k == 2) {
                if k == 2 {
                    5
                } else {
                    10
                }
            } else {
                0
            };
            // A retreat unlocks the telegraph for everyone. This memory resets on victory.
            let intel = if team.boss { q.scouting[k] } else { 0 };
            let damage = (power * [10, 8, 13][q.stance] / 10
                + intel * 7
                + hash(g.map.seed ^ day ^ team.round) % 6)
                .saturating_sub(shield);
            team.last_hit = damage;
            team.hp = team.hp.saturating_sub(damage);
            let heal = m.iter().any(|&i| matches!(self.heroes[i].purpose, 5 | 8));
            if team.hp > 0 {
                let mut hit = if team.boss {
                    if team.hp * 2 < team.max_hp {
                        21
                    } else {
                        15
                    }
                } else {
                    11
                };
                if team.boss {
                    // Repeated boss clears demand more than a high equipment tier.
                    hit += (q.bosses[k].min(5) as i32) * 2;
                    // Guard handles the opening, assault can interrupt the third-round strike.
                    if team.round == 1 && q.stance != 1 {
                        hit += 9;
                    }
                    if team.round == 3 && q.stance != 2 {
                        hit += 10;
                    }
                    hit -= intel as i32 * 5;
                    if k == 1 && team.round % 3 == 0 {
                        hit += 6;
                    }
                    if k == 3 {
                        team.hp = (team.hp + 4).min(team.max_hp);
                    }
                    if k == 4 && team.hp * 2 < team.max_hp {
                        hit += 4;
                    }
                }
                for i in m {
                    let h = &mut self.heroes[i];
                    let harm =
                        (hit + [0, -4, 6][q.stance] - i32::from(heal) * 2 - h.brain.gear as i32)
                            .max(3);
                    h.agent.hp = (h.agent.hp - harm).max(1);
                    h.agent.energy = (h.agent.energy - 3).max(0);
                }
            }
            team.next = t + 45;
            if team.hp > 0
                && team.round < 12
                && m.iter()
                    .all(|&i| self.heroes[i].agent.hp > [16, 24, 9][q.stance])
            {
                q.party = Some(team);
                return;
            }
        }
        let won = team.hp == 0;
        let result = if !won {
            q.retreats += 1;
            if team.boss {
                q.scouting[k] = (q.scouting[k] + 1).min(3);
            }
            0
        } else if team.boss {
            q.bosses[k] += 1;
            q.scouting[k] = 0;
            2
        } else {
            q.cleared[k] += 1;
            1
        };
        if won {
            ports[k].goodwill(if team.boss { 4 } else { 1 });
        }
        for i in m {
            let h = &mut self.heroes[i];
            h.agent.cancel();
            h.agent.tired = 12;
            h.brain.battles += 1;
            h.brain.xp += if won {
                if team.boss {
                    6
                } else {
                    3
                }
            } else {
                1
            };
            h.brain.gear = (h.brain.xp / 4).min(6);
            if won {
                h.service[k] += 2;
                h.agent.bag.relic += u32::from(team.boss);
                for j in m {
                    if i != j {
                        h.bonds[j + 3] = (h.bonds[j + 3] + 3).min(100);
                    }
                }
            } else {
                h.agent.feelings.update(Cause::Injury, t);
            }
        }
        if q.log.len() == 20 {
            q.log.remove(0);
        }
        q.log.push((day, k, result, m, team.round));
        q.ready = day + 2;
    }
}
