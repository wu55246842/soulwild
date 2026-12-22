use super::*;
const NAMES: [&str; 9] = [
    "海棠", "青屿", "柏舟", "飞燕", "初阳", "云帆", "明月", "砚秋", "南星",
];
const GOALS: [usize; 9] = [8, 1, 2, 0, 4, 6, 5, 7, 3];
const NATURES: [usize; 9] = [3, 4, 0, 2, 0, 1, 3, 4, 1];
impl Society {
    pub(super) fn recruit(&mut self, g: &Game) {
        let n = 3 * (1 + ((g.tick - self.born) / (DAY * 2)).min(2) as usize);
        while self.heroes.len() < n {
            let i = self.heroes.len();
            let home = (i + 1) % 5;
            let purpose = GOALS[i];
            let mut a = Agent::new(
                Persona {
                    name: NAMES[i].into(),
                    soul: TRAITS[NATURES[i]].into(),
                    prompt: AIMS[purpose].into(),
                },
                g.map.landmark(home as u8 + 1, "village").pos,
            );
            a.id = i as u32 + 4;
            a.bag.gold = 6;
            self.heroes.push(Adventurer {
                advice: None,
                brain: Default::default(),
                agent: a,
                party: i % 3,
                home,
                purpose,
                motive: 0,
                earnings: 0,
                donated: 0,
                aid: 0,
                service: [0; 5],
                bonds: [0; 12],
                diary: vec![],
            });
            self.note(g.tick, 13, home, i, purpose, 0);
        }
    }
    pub(super) fn explore(&mut self, g: &mut Game, ports: &mut [Port; 5], storm: bool, habitats: &mut [crate::living::ecology::Habitat; 5]) {
        let tick = g.tick;
        let len = self.heroes.len();
        for offset in 0..len {
            let i = (tick as usize + offset) % len;
            if self.era.quest.on_team(i) {
                continue;
            }
            let h = &mut self.heroes[i];
            let a = &mut h.agent;
            a.last_action = None;
            let old = a.pos;
            // Only a fresh plan may use a regional suggestion. Agent.priority is transient.
            a.priority = None;
            if (a.dest.is_none() || a.dest.is_some_and(|id| g.map.sites[id].ready > tick))
                && a.tired == 0
            {
                // Memories guide the next destination. The normal safety and
                // rest rules in Agent::plan take precedence over this preference.
                let advice = h.advice.take().filter(|&(k, until)| {
                    tick <= until
                        && a.hp >= 70
                        && a.energy >= 25
                        && !storm
                        && !self.era.blockaded(k)
                });
                let target = (0..5).filter(|&k| ports[k].route).max_by_key(|&k| {
                    let p = &ports[k];
                    let need = match h.purpose {
                        5 | 8 => p.patients * 5 + 10_u32.saturating_sub(p.stock[2]),
                        2 | 6 => 14_u32.saturating_sub(p.stock[1]),
                        7 => 12_u32.saturating_sub(p.stock[3]),
                        4 | 9 => 20_u32.saturating_sub(p.stock[0]),
                        _ => p.cash / 12,
                    };
                    let visits = h.diary.iter().filter(|(_, port, _, _)| *port == k).count() as u32;
                    need + h.brain.preference(k)
                        + 24 * u32::from(advice.is_some_and(|(island, _)| island == k))
                        + u32::from(k == h.home) * 4
                        + 12_u32.saturating_sub(visits * 3)
                });
                h.motive = if a.hp < 60 || a.energy < 25 {
                    1
                } else if target == Some(h.home) {
                    2
                } else {
                    3
                };
                a.priority = target;
                let bag = &a.bag;
                let cargo = [
                    bag.food.saturating_sub(2),
                    bag.wood,
                    bag.herb,
                    bag.ore,
                    bag.relic,
                ];
                // Compare paying buyers when the previous market could not take the load.
                if cargo.iter().sum::<u32>() >= if h.brain.stage == 1 { 4 } else { 6 }
                    && a.hp >= 60
                    && a.energy >= 25
                {
                    let choice = (0..5)
                        .filter(|&k| ports[k].route)
                        .map(|k| {
                            let p = &ports[k];
                            let value = cargo
                                .iter()
                                .enumerate()
                                .map(|(n, q)| {
                                    (*q).min(80_u32.saturating_sub(p.stock[n]))
                                        * (p.quote[n] * 4 / 5).max(1)
                                })
                                .sum::<u32>()
                                .min(p.cash.saturating_sub(12));
                            let site = g
                                .map
                                .sites
                                .iter()
                                .position(|s| s.kind == "village" && s.island == k as u8 + 1)
                                .unwrap();
                            (
                                if value > 0 && h.brain.focus == k {
                                    value + 4
                                } else {
                                    value
                                },
                                std::cmp::Reverse(distance(a.pos, g.map.sites[site].pos)),
                                site,
                            )
                        })
                        .max();
                    if let Some((value, _, id)) = choice {
                        if value > 0 {
                            if h.brain.stage == 1 {
                                h.brain.focus = g.map.sites[id].island as usize - 1;
                            }
                            a.dest = Some(id);
                            a.path = g.map.path(a.pos, g.map.sites[id].pos);
                            a.reason = "前往有收购能力的港口".into();
                            h.motive = 4;
                        } else if !matches!(h.purpose, 5 | 8) {
                            a.tired = 20;
                            h.motive = 5;
                        }
                    }
                }
            }
            if g.map.tiles[old] >= 2 && a.progress_break(tick) {
                continue;
            }
            let hp = a.hp;
            let arrival = a.step(&mut g.map, tick, storm, None);
            if a.pos != old && g.map.tiles[a.pos] < 2 && storm {
                a.feelings.update(Cause::Storm, tick);
            }
            if hp > a.hp {
                a.feelings.update(Cause::Injury, tick);
            }
            a.feelings.settle(tick);
            let (Some((bag, _)), Some(id)) = (arrival, a.last_action) else {
                continue;
            };
            crate::living::ecology::Habitat::harvest(habitats, &mut g.map.sites[id],tick);
            let site = &g.map.sites[id];
            let k = (site.island - 1) as usize;
            let p = &mut ports[k];
            let mut amount = 0;
            let kind = match site.kind.as_str() {
                "village" => {
                    a.feelings.update(Cause::Port, tick);
                    let gifts = (a.bag.renown - bag.renown) / 3;
                    let cured = p.treat(gifts);
                    p.stock[2] += gifts - cured;
                    h.donated += gifts;
                    let mut unsold = [
                        bag.food.saturating_sub(2),
                        bag.wood,
                        bag.herb.saturating_sub(gifts),
                        bag.ore,
                        bag.relic,
                    ];
                    for (j, n) in unsold.iter_mut().enumerate() {
                        let price = (p.quote[j] * 4 / 5).max(1);
                        let sold = (*n)
                            .min(p.cash.saturating_sub(12) / price)
                            .min(80u32.saturating_sub(p.stock[j]));
                        p.stock[j] += sold;
                        *n -= sold;
                        p.cash -= sold * price;
                        amount += sold * price;
                    }
                    a.bag.food = 2 + unsold[0];
                    a.bag.wood = unsold[1];
                    a.bag.herb = unsold[2];
                    a.bag.ore = unsold[3];
                    a.bag.relic = unsold[4];
                    if amount == 0 && gifts == 0 {
                        a.tired = 24;
                    }
                    a.bag.gold = bag.gold + amount;
                    a.log[0].text =
                        format!("{} · 交易收入{}金，赠药{}株", site.name, amount, gifts);
                    a.reason = a.log[0].text.clone();
                    h.service[k] += gifts.min(10) + u32::from(amount > 0);
                    if p.patients > 0
                        && a.bag.gold >= 12
                        && p.stock[2] > 0
                        && (h.party == 0 || a.mind.nature == "仁慈")
                    {
                        a.bag.gold -= 2;
                        p.cash += 2;
                        p.stock[2] -= 1;
                        p.spent[2] += 1;
                        p.treat(1);
                        h.aid += 1;
                        h.service[k] += 2;
                    }
                    for (j, other) in g.agents.iter_mut().enumerate() {
                        if other.pos == a.pos {
                            h.bonds[j] = (h.bonds[j] + 1).min(100);
                            if other.bag.food == 0 && a.bag.food > 1 {
                                a.bag.food -= 1;
                                other.bag.food += 1;
                                other.feelings.update(Cause::Help, tick);
                                h.service[k] += 1;
                            }
                        }
                    }
                    p.reprice();
                    0
                }
                "fish" | "wolf" | "tower" => {
                    amount = a
                        .bag
                        .gold
                        .saturating_sub(bag.gold)
                        .min(p.cash.saturating_sub(12));
                    p.cash -= amount;
                    a.bag.gold = bag.gold + amount;
                    if site.kind != "fish" && amount > 0 {
                        h.service[k] += 2;
                    }
                    a.log[0].text = format!("{} · 实收{}金", site.name, amount);
                    a.reason = a.log[0].text.clone();
                    if site.kind == "fish" {
                        1
                    } else if site.kind == "wolf" {
                        2
                    } else {
                        3
                    }
                }
                "ore" => 4,
                "wood" => 5,
                "herb" => 6,
                "food" => 7,
                _ => 8,
            };
            h.brain.record(self.era.day, k, kind, amount);
            h.earnings += amount;
            if h.diary.len() == 12 {
                h.diary.remove(0);
            }
            h.diary.push((tick, k, kind, amount));
            a.log.truncate(8);
        }
        if tick % 30 == 0 {
            for i in 0..len {
                for j in i + 1..len {
                    let (left, right) = self.heroes.split_at_mut(j);
                    let (a, b) = (&mut left[i], &mut right[0]);
                    if distance(a.agent.pos, b.agent.pos) > 2 {
                        continue;
                    }
                    let rival = a.party != b.party
                        && a.agent.dest.is_some()
                        && a.agent.dest == b.agent.dest;
                    let delta = if rival { -2 } else { 1 };
                    a.bonds[j + 3] = (a.bonds[j + 3] + delta).clamp(-100, 100);
                    b.bonds[i + 3] = (b.bonds[i + 3] + delta).clamp(-100, 100);
                    if !rival
                        && a.brain.last_chat != self.era.day
                        && b.brain.last_chat != self.era.day
                    {
                        a.brain.talk(&mut b.brain, i, j, self.era.day);
                        a.bonds[j + 3] = (a.bonds[j + 3] + 1).min(100);
                        b.bonds[i + 3] = (b.bonds[i + 3] + 1).min(100);
                    }
                    if !rival && a.bonds[j + 3] >= 2 {
                        let (rich, poor) = if a.agent.bag.food > b.agent.bag.food {
                            (a, b)
                        } else {
                            (b, a)
                        };
                        if poor.agent.bag.food == 0 && rich.agent.bag.food >= 2 {
                            rich.agent.bag.food -= 1;
                            poor.agent.bag.food += 1;
                            poor.agent.feelings.update(Cause::Help, tick);
                        }
                    }
                }
            }
        }
    }
    pub(super) fn valid_heroes(&self, g: &Game) -> bool {
        let n = self.heroes.len();
        if ![3, 6, 9].contains(&n)
            || n < 3 * (1 + ((g.tick - self.born) / (2 * DAY)).min(2) as usize)
        {
            return false;
        }
        self.heroes.iter().enumerate().all(|(i, h)| {
            let a = &h.agent;
            let b = &a.bag;
            if a.id != i as u32 + 4
                || a.persona.name != NAMES[i]
                || h.home >= 5
                || h.party != i % 3
                || h.purpose >= 10
                || a.persona.prompt != AIMS[h.purpose]
                || !TRAITS.contains(&a.persona.soul.as_str())
                || h.motive > 5
                || !a.feelings.valid(g.tick)
                || !a.persona.valid()
                || a.pos >= N
                || a.path.len() > N
                || a.history.len() > 90
                || a.log.len() > 40
                || a.log.iter().any(|l| l.tick > g.tick)
                || a.history.iter().any(|&p| p >= N)
                || a.dest
                    .iter()
                    .chain(&a.visited)
                    .any(|&j| j >= g.map.sites.len())
                || !(1..=100).contains(&a.hp)
                || !(0..=100).contains(&a.energy)
                || a.tired > 60
                || a.revision > u64::MAX - 10000
                || a.decisions > u64::MAX - 10000
                || h.diary.len() > 12
                || h.diary
                    .iter()
                    .any(|&(t, k, j, v)| t > g.tick || k >= 5 || j >= 9 || v >= 1_000_000)
                || h.bonds.iter().any(|n| n.unsigned_abs() > 100)
                || h.service
                    .iter()
                    .chain([
                        &h.aid,
                        &h.earnings,
                        &h.donated,
                        &b.food,
                        &b.wood,
                        &b.ore,
                        &b.herb,
                        &b.relic,
                        &b.hunts,
                        &b.renown,
                        &b.gold,
                    ])
                    .any(|&n| n > 100_000_000)
            {
                return false;
            }
            let mut last = a.pos;
            for &pos in a.path.iter().rev() {
                if pos >= N || distance(last, pos) != 1 {
                    return false;
                }
                last = pos;
            }
            a.dest
                .map_or(a.path.is_empty(), |j| g.map.sites[j].pos == last)
        })
    }
}
