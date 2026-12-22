//! The expedition shares the travel map, food, recovery and personal equipment.
// Teams use a separate encounter so the three story slots and ruins stay playable.
use super::*;
#[path="armory.rs"]
mod armory;
#[path="satchel.rs"]
mod satchel;
#[path="signals.rs"]
mod signals;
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
    #[serde(default)]
    rescued: bool,
    #[serde(default,skip_serializing_if="Option::is_none")]
    spent:Option<usize>,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub(super) struct Quest {
    #[serde(default)]
    academy: Academy,
    #[serde(default,skip_serializing_if="armory::Armory::empty")]
    armory:armory::Armory,
    #[serde(default,skip_serializing_if="satchel::Satchel::empty")]
    satchel:satchel::Satchel,
    #[serde(default,skip_serializing_if="signals::Signals::empty")]
    signals:signals::Signals,
    pub(super) party: Option<Team>,
    pub(super) stance: usize,
    pub(super) cleared: [u32; 5],
    pub(super) bosses: [u32; 5],
    retreats: u32,
    #[serde(default)]
    pub(super) scouting: [u32; 5],
    ready: u32,
    log: Vec<(u32, usize, usize, [usize; 3], u32)>,
}
impl Quest {
    pub(super) fn school_awards(&self)->[bool;2]{[self.academy.saves>0,self.academy.kits.iter().any(|k|k.grade==3)]}
    pub(super) fn on_team(&self, i: usize) -> bool {
        self.party.as_ref().is_some_and(|p| p.members.contains(&i))
    }
    pub(super) fn valid(&self, heroes: &[Adventurer], day: u32, g: &Game) -> bool {
        let team = |m: [usize; 3]| {
            m.iter().all(|&i| i < heroes.len()) && m[0] != m[1] && m[1] != m[2] && m[0] != m[2]
        };
        self.academy.valid(heroes)
            && self.signals.valid(self,day,g)
            && self.satchel.valid(self,day,g.schema)
            && self.armory.valid(self,heroes.len(),g.schema)
            && (!self.academy.rest || self.party.is_none())
            && self.stance < 3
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
                    && (!p.rescued || (self.academy.saves > 0 && p.round > 0))
                    && p.last_hit < if p.spent.is_some() {242} else {218}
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
    pub(super) fn expedition(
        &mut self,
        g: &mut Game,
        ports: &mut [Port; 5],
        storm: bool,
        difficulty: u8,
    ) {
        let t = g.tick;
        let day = self.era.day;
        let q = &mut self.era.quest;
        if q.academy.rest {
            return;
        }
        if q.party.is_none() && day >= 4 && day >= q.ready && t % 60 == 0 && !storm {
            // Old inherited games may have no rest timer after a boss tell.
            // Retain its receipt and respect the existing two-day interval.
            if !q.signals.ready_on(day) {
                return;
            }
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
                        + i32::from(q.academy.kits[j].role > 0) * 5
                        + i32::from(
                            q.academy.kits[j].role != 0
                                && q.academy.kits[j].role != q.academy.kits[captain].role,
                        ) * 3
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
            if boss && g.schema>=45{q.signals.announce(k,q.bosses[k],g.map.seed);}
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
                rescued: false,
                spent:None,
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
        // An old save can also be mid-approach to the second boss. Let the
        // existing team reach the site, then wait before consuming the tell.
        if t - team.started < 3 * DAY
            && (moving || team.next > t || q.signals.pending_too_soon(day))
        {
            q.party = Some(team);
            return;
        }
        if !moving && t - team.started < 3 * DAY {
            team.round += 1;
            let response=q.signals.exchange(&team,q.stance);
            let mut skill = q.academy.effects(m, &self.heroes, team.round);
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
            let shield: u32 = if team.boss && ((k == 0 && team.round % 3 == 1) || k == 2) {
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
            let extra=q.armory.apply(&team,&self.heroes,q.stance,intel,storm);
            // Special armor reduces the hit but is not a shield. Shell salt and
            // shield gear trigger only on actual shell/colossus shield rounds.
            let defense=shield+response.armor;
            skill.attack+=extra.attack+response.strike;
            skill.pierce+=extra.pierce;
            skill.guard+=extra.guard;
            skill.heal+=extra.heal;
            let damage = (power * [10, 8, 13][q.stance] / 10
                + skill.attack
                + intel * 7
                + hash(g.map.seed ^ day ^ team.round) % 6)
                .saturating_sub(defense.saturating_sub(skill.pierce));
            let (extra,block,dose)=q.satchel.resolve(&mut team,&mut self.heroes,day,q.stance,intel,storm,shield,damage);
            let damage=damage+extra;
            let mut prevented=0;
            let actual=damage.min(team.hp);
            let (mut harm_total,mut drain,mut healed)=(0,0,0);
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
                hit += [-3, 0, 3][difficulty as usize] - skill.guard + response.impact;
                healed=response.recover.min(team.max_hp-team.hp);
                team.hp+=healed;
                for i in m {
                    let h = &mut self.heroes[i];
                    let harm =
                        (hit + [0, -4, 6][q.stance] - i32::from(heal) * 2 - h.brain.gear as i32)
                            .max(3);
                    let after=(harm-block).max(3);
                    let risk=(h.agent.hp-1).max(0);
                    prevented+=(harm.min(risk)-after.min(risk)) as u32;
                    h.agent.hp = (h.agent.hp - after).max(1);
                    harm_total+=after.min(risk) as u32;
                    h.agent.energy = (h.agent.energy - 3).max(0);
                    let fatigue=h.agent.energy.min(response.fatigue);
                    drain+=fatigue as u32;
                    h.agent.energy-=fatigue;
                }
                if skill.heal > 0 {
                    let patient = *m.iter().min_by_key(|&&i| self.heroes[i].agent.hp).unwrap();
                    let a = &mut self.heroes[patient].agent;
                    a.hp = (a.hp + skill.heal).min(100);
                }
            }
            q.satchel.finish(&mut team,dose,prevented);
            q.signals.finish(&team,q.stance,day,actual,harm_total,drain,healed);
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
        q.signals.clear();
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

// 0 keeps the original, untrained kit. Quality is permanent and separate from
// the equipment rank earned through combat. A legacy campaign starts untrained.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Kit {
    role: u8,
    grade: u8,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Academy {
    rest: bool,
    kits: [Kit; 9],
    saves: u32,
    recalled: u32,
}
#[derive(Default)]
struct Skills {
    attack: u32,
    pierce: u32,
    guard: i32,
    heal: i32,
}
impl Academy {
    fn valid(&self, heroes: &[Adventurer]) -> bool {
        self.saves <= 10_000_000
            && self.recalled <= 10_000_000
            && self.kits.iter().enumerate().all(|(i, k)| {
                if k.role == 0 {
                    return k.grade == 0;
                }
                k.role <= 4
                    && k.grade <= 3
                    && heroes
                        .get(i)
                        .is_some_and(|h| h.brain.xp >= [0, 0, 6, 15][k.grade as usize])
            })
    }
    fn effects(&self, m: [usize; 3], heroes: &[Adventurer], round: u32) -> Skills {
        let mut skill = Skills::default();
        let mut roles = 0u8;
        for i in m {
            let k = &self.kits[i];
            let level = heroes[i].brain.gear / 3 + u32::from(k.grade);
            if k.role > 0 {
                roles |= 1 << k.role;
            }
            match k.role {
                1 => {
                    skill.attack += if round % 3 == 0 {
                        6 + level * 2
                    } else {
                        1 + level
                    }
                }
                2 => {
                    skill.guard += if round == 1 {
                        4 + level as i32
                    } else {
                        1 + level as i32 / 2
                    }
                }
                3 => skill.heal += 4 + level as i32 * 2,
                4 => {
                    skill.pierce += 5 + level;
                    skill.attack += 2 + level / 2;
                }
                _ => {}
            }
        }
        if roles.count_ones() == 3 {
            skill.attack += 3;
            skill.guard += 1;
        }
        skill
    }
}
impl Society {
    pub(super) fn manage_raid(
        &mut self,
        t: u64,
        order: Order,
        cash: &mut crate::voyage::Cargo,
    ) -> bool {
        let q = &mut self.era.quest;
        let a = &mut q.academy;
        match order {
            Order::RaidPlan { tick, active }
                if t == tick && q.party.is_none() && a.rest == active =>
            {
                a.rest = !active;
            }
            Order::Train { tick, hero, role }
                if t == tick
                    && q.party.is_none()
                    && hero < self.heroes.len()
                    && (1..=4).contains(&role)
                    && a.kits[hero].role != role
                    && cash.gold >= 3 =>
            {
                cash.gold -= 3;
                a.kits[hero].role = role;
            }
            Order::Temper { tick, hero, grade }
                if t == tick
                    && q.party.is_none()
                    && hero < self.heroes.len()
                    && grade < 3
                    && a.kits[hero].role > 0
                    && a.kits[hero].grade == grade
                    && cash.ore > u32::from(grade)
                    && self.heroes[hero].brain.xp >= [0, 6, 15][grade as usize] =>
            {
                cash.ore -= u32::from(grade) + 1;
                a.kits[hero].grade += 1;
            }
            Order::AidTeam {
                tick,
                started,
                round,
                retreat,
            } if tick == t => {
                let Some(p) = q.party.as_ref() else {
                    return false;
                };
                if p.started != started || p.round != round {
                    return false;
                }
                let m = p.members;
                if retreat {
                    // Recall consumes time and food already committed. Never award
                    // XP, scouting intel, loot or a win for an abandoned attempt.
                    for i in m {
                        let h = &mut self.heroes[i];
                        h.agent.cancel();
                        h.agent.tired = 12;
                    }
                    if q.log.len() == 20 {
                        q.log.remove(0);
                    }
                    q.log.push((self.era.day, p.k, 3, m, round));
                    q.ready = self.era.day + 2;
                    a.recalled += 1;
                    q.signals.clear();
                    q.party = None;
                } else {
                    if p.rescued
                        || round == 0
                        || cash.herb < 2
                        || !m.iter().any(|&i| self.heroes[i].agent.hp <= 70)
                    {
                        return false;
                    }
                    for i in m {
                        let h = &mut self.heroes[i].agent;
                        h.hp = (h.hp + 25).min(100);
                    }
                    cash.herb -= 2;
                    q.party.as_mut().unwrap().rescued = true;
                    a.saves += 1;
                }
            }
            _ => return false,
        }
        true
    }
}
