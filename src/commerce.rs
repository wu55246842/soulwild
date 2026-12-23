use super::*;
use crate::voyage::Port;

const FLOOR: [u32; 4] = [9, 5, 5, 4];
const NEED: [u32; 4] = [22, 13, 12, 10];

impl Town {
    fn day(&mut self, p: &mut Port, k: usize, t: u64, work: Option<[u32; 4]>) {
        // Farms, sawmills, apothecaries and mines use regional specialities.
        let specialty = [0, 2, 3, 1, (t / 360) as usize % 4][k];
        let hands = u32::from(self.residents >= 14) + u32::from(self.health >= 65);
        // A struggling port can divert two local rations to a botanical nursery.
        self.nursery = self.health <= 35 && p.stock[0] >= 6 && p.stock[2] < 4;
        if self.nursery {
            p.stock[0] -= 2;
            p.spent[0] += 2;
        }
        for n in 0..4 {
            let mut made = if specialty == n {
                3 + hands
            } else {
                u32::from((n + k) % 2 == 0)
            };
            if n == 0 && crate::climate::at(t).index == 3 {
                made = made.saturating_sub(1);
            }
            if self.nursery && n == 2 {
                made += 3;
            }
            made += work.map_or(0, |extra| extra[n]);
            made = made.min(70_u32.saturating_sub(p.stock[n]));
            self.output[n] = made;
            p.stock[n] += made;
            let want = if n == 0 {
                1 + self.residents / 8
            } else if n==2 && work.is_some() {
                // Distribute one extra herb per 36 residents.
                // Keep a treatment reserve and never consume supplies that do not exist.
                u32::from(self.residents>=12)+(self.residents/36).min(p.stock[n].saturating_sub(6))
            } else {
                u32::from(self.residents >= 12)
            };
            let used = want.min(p.stock[n]);
            self.consumed[n] = used;
            p.stock[n] -= used;
            p.spent[n] += u64::from(used);
        }
        let food = self.consumed[0] < 1 + self.residents / 8;
        if self.nursery {
            self.consumed[0] += 2;
            if p.patients > 0 && p.stock[2] > 0 {
                p.treat(1);
                p.stock[2] -= 1;
                p.spent[2] += 1;
                self.consumed[2] += 1;
            }
        }
        let shortage = food || p.patients >= 5 || !p.route || (p.stock[2] == 0 && p.patients > 1);
        if food {
            self.hungry = self.hungry.saturating_add(1);
        }
        if !shortage {
            self.thriving = self.thriving.saturating_add(1);
        }
        self.health = (self.health
            + if food {
                -9
            } else if shortage {
                -4
            } else {
                5
            })
        .clamp(0, 100);
        if work.is_none() && self.health >= 65 {
            self.residents = (self.residents + 1).min(24);
        }
        if work.is_none() && self.health <= 35 {
            self.residents = self.residents.saturating_sub(1).max(6);
        }
        self.quote(p);
    }
    pub(super) fn quote(&mut self, p: &mut Port) {
        p.reprice();
        for n in 0..4 {
            let shortage = u32::from(p.stock[n] < NEED[n] / 2);
            let crowd = u32::from(self.residents >= 16 && p.stock[n] < NEED[n]);
            let sick = u32::from(n == 2 && p.patients >= 3);
            self.bids[n] = (p.quote[n] + shortage + crowd + sick).min(16);
        }
    }
}
impl Living {
    fn open(&mut self, v: &mut Voyage, g: &mut Game, i: usize) {
        let life = &mut self.people[i];
        let trade_allowed = Mind::allowed_goals(&g.agents[i].persona).contains(&"赚钱");
        let pocket = &mut g.agents[i].bag.gold;
        if let Some(k) = life.stall {
            if *pocket < 3 || !trade_allowed {
                life.closures += 1;
                life.stall = None;
                self.record(g.tick, i, 2, None, k, 0);
            } else {
                *pocket -= 1;
                life.rent += 1;
                life.spent += 1;
                v.ports[k].cash += 1;
            }
            return;
        }
        if *pocket < 12 || !trade_allowed {
            return;
        }
        let k = self
            .pacts
            .iter()
            .rev()
            .find(|p| p.owner == i)
            .map(|p| p.port)
            .unwrap_or_else(|| v.callings.as_ref().unwrap()[i].home());
        g.agents[i].bag.gold -= 6;
        v.ports[k].cash += 6;
        life.spent += 6;
        life.rent += 6;
        life.stall = Some(k);
        life.openings += 1;
        self.record(g.tick, i, 1, None, k, -6);
    }
    fn partner(&self, v: &Voyage, g: &Game, i: usize, pact: Option<usize>) -> Option<usize> {
        let agreement = pact.map(|n| &self.pacts[n]);
        (0..3)
            .filter(|&j| {
                if i == j
                    || v.busy(j)
                    || self.occupied(j)
                    || g.agents[j].hp < 40
                    || g.agents[j].energy < 20
                    || g.agents[j].feelings.remaining > 0
                {
                    return false;
                }
                if !Mind::allowed_goals(&g.agents[j].persona).contains(&"赚钱") {
                    return false;
                }
                if let Some(p) = agreement {
                    if p.partner == j && !p.shared {
                        return false;
                    }
                }
                v.people[j].trust[i] >= -3 && v.people[i].trust[j] >= -3
            })
            .max_by_key(|&j| {
                i32::from(v.people[j].trust[i])
                    + if agreement.is_some_and(|p| p.shared && p.partner == j) {
                        25
                    } else {
                        0
                    }
            })
    }
    fn occupied(&self, i: usize) -> bool {
        self.convoys
            .iter()
            .any(|c| c.owner == i || c.helper == Some(i))
    }
    fn dispatch(&mut self, v: &mut Voyage, g: &mut Game, i: usize) {
        let a = &g.agents[i];
        if self.occupied(i) {
            self.people[i].reason = 1;
            return;
        }
        if v.busy(i) || a.hp < 40 || a.energy < 15 || a.feelings.remaining > 0 {
            self.people[i].reason = 2;
            return;
        }
        if !Mind::allowed_goals(&a.persona).contains(&"赚钱") {
            self.people[i].reason = 3;
            return;
        }
        if a.mind.nature == "谨慎" && g.storm() {
            self.people[i].reason = 4;
            return;
        }
        let life = &self.people[i];
        let cash = a
            .bag
            .gold
            .saturating_sub(if a.mind.nature == "谨慎" { 5 } else { 2 });
        if cash < 3 {
            self.people[i].reason = 5;
            return;
        }
        let pact = self.pacts.iter().rposition(|p| p.owner == i);
        let partner = self.partner(v, g, i, pact);
        let rival = self
            .pacts
            .iter()
            .rev()
            .find(|p| !p.shared && p.partner == i && p.deliveries > 0);
        let mut best = None;
        let mut deliberation = reflection::Deliberation::default();
        let regional = self.villages.as_ref().is_some_and(|c| c.autonomous());
        for from in 0..5 {
            let src = &v.ports[from];
            if !src.route || src.cash > 990000 {
                continue;
            }
            for to in 0..5 {
                if from == to || !v.ports[to].route {
                    continue;
                }
                let dest = &v.ports[to];
                let agreement = pact.map(|id| &self.pacts[id]).filter(|p| p.port == to);
                let shop = life.stall == Some(to);
                let coop = agreement.is_some_and(|p| p.shared);
                let exclusive = agreement.is_some_and(|p| !p.shared);
                let helper = if shop || coop { partner } else { None };
                let wage = if helper.is_some() { 2 } else { 0 };
                let cap = 2 + u32::from(shop) + u32::from(helper.is_some()) + u32::from(exclusive);
                for n in 0..4 {
                    let buy = src.quote[n];
                    let limit = if n == 2 && src.patients > 2 {
                        10
                    } else {
                        FLOOR[n]
                    };
                    let mut bid = self.towns[to].bids[n] + u32::from(shop);
                    let mut need = NEED[n].saturating_sub(dest.stock[n]);
                    if regional {
                        let inbound: u32 = self
                            .convoys
                            .iter()
                            .filter(|c| c.to == to && c.good == n)
                            .map(|c| c.qty)
                            .sum();
                        let stock = dest.stock[n] + inbound;
                        let buffer = [12, 7, 6, 5][n] + self.towns[to].residents / 4;
                        let target = NEED[n] + buffer;
                        need = target
                            .saturating_sub(stock)
                            .min(src.stock[n].saturating_sub(stock) / 2);
                        if stock >= NEED[n] && src.stock[n] < target + 4 {
                            continue;
                        }
                        bid =
                            (bid + u32::from(stock < target && src.stock[n] >= target + 4)).min(17);
                    }
                    let qty = src.stock[n]
                        .saturating_sub(limit)
                        .min(need)
                        .min(cap)
                        .min(cash.saturating_sub(wage) / buy)
                        .min(dest.cash / bid);
                    if qty == 0 {
                        continue;
                    }
                    let profit = (bid as i32 - buy as i32) * qty as i32 - wage as i32;
                    let mercy = n == 2
                        && dest.patients > 0
                        && (coop || a.mind.nature == "仁慈")
                        && Mind::allowed_goals(&a.persona).contains(&"助人");
                    if profit < 1 && !(mercy && profit >= -2) {
                        continue;
                    }
                    let aim = matches!(
                        (life.goal, n),
                        (Goal::Build, 1 | 3) | (Goal::Heal, 2) | (Goal::Supply | Goal::Fish, 0)
                    );
                    let score = profit * 3
                        + self.villages.as_ref().map_or(0, |c| c.contacts(i, to))
                        + if mercy { 18 } else { 0 }
                        + if aim { 5 } else { 0 }
                        + if agreement.is_some() { 26 } else { 0 }
                        + if rival.is_some_and(|p| p.port == to) {
                            20
                        } else {
                            0
                        }
                        + if shop { 6 } else { 0 }
                        + if helper.is_some() { 3 } else { 0 }
                        - if v.passage(to, g.tick) { 4 } else { 0 };
                    let candidate = self.journals[i].assess(
                        reflection::Lane { from, to, good: n }, profit, score,
                        &a.mind.nature, g.tick, &v.people[i].trust,
                    );
                    if deliberation.consider(candidate) {
                        best = Some((
                            from,
                            to,
                            n,
                            qty,
                            helper,
                            wage,
                            agreement.and(pact),
                            if regional { bid * qty } else { 0 },
                        ));
                    }
                }
            }
        }
        let Some((from, to, good, qty, helper, fee, pledge, reserved)) = best else {
            self.people[i].reason = 6;
            return;
        };
        if let Some(r) = self
            .pacts
            .iter_mut()
            .rev()
            .find(|p| !p.shared && p.partner == i && p.deliveries > 0 && p.port == to)
        {
            r.contests += 1;
            let other = r.owner;
            self.record(g.tick, i, 11, Some(other), to, qty as i32);
        }
        deliberation.commit(&mut self.journals[i], g.tick);
        let paid = v.ports[from].quote[good] * qty;
        v.ports[from].stock[good] -= qty;
        v.ports[from].cash += paid;
        self.towns[from].quote(&mut v.ports[from]);
        g.agents[i].bag.gold -= paid + fee;
        let life = &mut self.people[i];
        life.reason = 1;
        life.purchases += u64::from(paid);
        life.spent += u64::from(paid + fee);
        life.paid += u64::from(fee);
        if let Some(j) = helper {
            g.agents[j].bag.gold += fee;
            self.people[j].wages += u64::from(fee);
            self.people[j].earned += u64::from(fee);
            self.record(g.tick, j, 3, Some(i), from, fee as i32);
        }
        let pos = g.map.landmark(from as u8 + 1, "village").pos;
        let path = g.map.path(pos, g.map.landmark(to as u8 + 1, "village").pos);
        v.ports[to].cash -= reserved;
        self.convoys.push(Convoy {
            reserved,
            owner: i,
            helper,
            from,
            to,
            good,
            qty,
            paid,
            fee,
            pos,
            path,
            start: g.tick,
            wait: 0,
            delay: 0,
            storms: 0,
            pledge,
        });
        self.record(g.tick, i, 4, helper, to, -((paid + fee) as i32));
    }
    fn land(&mut self, v: &mut Voyage, g: &mut Game, c: Convoy) {
        let i = c.owner;
        let k = c.to;
        let n = c.good;
        let port = &mut v.ports[k];
        let l = &mut self.people[i];
        self.towns[k].quote(port);
        let income = if c.reserved > 0 {
            c.reserved
        } else {
            port.cash
                .min((self.towns[k].bids[n] + u32::from(l.stall == Some(k))) * c.qty)
        };
        if c.reserved == 0 {
            port.cash -= income;
        }
        port.stock[n] += c.qty;
        let mut dividend = 0;
        if let Some(p) = c.pledge.map(|id| &mut self.pacts[id]) {
            p.deliveries += 1;
            if p.shared {
                let j = p.partner;
                if n == 2
                    && port.patients > 0
                    && Mind::allowed_goals(&g.agents[i].persona).contains(&"助人")
                {
                    port.stock[n] -= 1;
                    port.spent[n] += 1;
                    port.treat(1);
                }
                port.goodwill(1);
                dividend = income.min(1);
                g.agents[j].bag.gold += dividend;
                self.people[j].earned += u64::from(dividend);
            } else {
                dividend = income.min(2);
                v.ledger.gold += dividend;
            }
            p.returned += dividend;
        }
        self.towns[k].quote(port);
        let net = income - dividend;
        g.agents[i].bag.gold += net;
        let l = &mut self.people[i];
        l.sales += u64::from(net);
        l.earned += u64::from(net);
        l.trips += 1;
        l.last = net as i32 - (c.paid + c.fee) as i32;
        l.delayed += c.delay;
        l.storm_trips += u32::from(c.storms > 0);
        l.losses += u32::from(l.last < 0);
        l.reason = 0;
        if l.goal == Goal::Trade && l.last > 0 {
            l.progress = (l.progress + 1).min(2);
        }
        let margin = l.last;
        self.journals[i].settle(
            reflection::Lane { from: c.from, to: k, good: n }, margin, c.storms > 0,
        );
        if let Some(j) = c.helper {
            if v.people[j].trust[i] < 60
                && !self
                    .pacts
                    .iter()
                    .rev()
                    .find(|p| p.owner == i)
                    .is_some_and(|p| p.partner == j && !p.shared)
            {
                v.people[j].trust[i] += 1;
            }
        }
        if let Some(villages) = &mut self.villages {
            villages.delivery(i, k, n, g.tick);
            villages.receipt(k, n, c.qty, c.paid + c.fee, net);
        }
        self.record(g.tick, i, 5, c.helper, k, margin);
    }
    pub(super) fn kin(&mut self, v: &mut Voyage, g: &mut Game) {
        // One pair can settle together only by sustained work and mutual trust.
        let mut family = self.pacts.iter().any(|p| p.household.is_some());
        for n in 0..self.pacts.len() {
            let pact = &self.pacts[n];
            if !pact.shared {
                continue;
            }
            let (i, j, k) = (pact.owner, pact.partner, pact.port);
            let consent = |a: usize, b: usize| {
                let persona = &g.agents[a].persona;
                let text = format!("{} {}", persona.soul, persona.prompt).to_lowercase();
                v.people[a].trust[b] >= 5
                    && Mind::allowed_goals(persona).contains(&"助人")
                    && !["独居", "不结为家人", "live alone", "no family"]
                        .iter()
                        .any(|part| text.contains(part))
            };
            if !consent(i, j) || !consent(j, i) {
                continue;
            }
            if !family && pact.deliveries >= 3 && g.tick >= pact.tick + 720 {
                self.pacts[n].household = Some(g.tick);
                self.record(g.tick, i, 9, Some(j), k, 0);
                family = true;
            }
            if self.pacts[n].household.is_none() {
                continue;
            }
            for (giver, recipient) in [(i, j), (j, i)] {
                if g.agents[giver].bag.gold >= 10 && g.agents[recipient].bag.gold < 4 {
                    g.agents[giver].bag.gold -= 2;
                    g.agents[recipient].bag.gold += 2;
                    self.people[giver].spent += 2;
                    self.people[recipient].earned += 2;
                    self.pacts[n].aid += 2;
                    self.record(g.tick, giver, 10, Some(recipient), k, 2);
                }
            }
        }
    }
    pub(super) fn sail(&mut self, v: &mut Voyage, g: &mut Game) {
        for index in (0..self.convoys.len()).rev() {
            let c = &mut self.convoys[index];
            if c.wait > 0 {
                c.wait -= 1;
                c.delay += 1;
                continue;
            }
            if let Some(next) = c.path.pop() {
                c.pos = next;
                if g.map.tiles[next] < 2 {
                    c.storms += u32::from(g.storm());
                    c.wait = 1 + u8::from(g.storm()) * 2 + u8::from(v.passage(c.to, g.tick));
                    if v.ports[c.to].route && self.network.light(c.to,g.tick){c.wait-=1;}
                }
            }
            if c.path.is_empty() {
                let c = self.convoys.remove(index);
                self.land(v, g, c);
            }
        }
    }
}
impl Voyage {
    pub fn economy_step(&mut self, g: &mut Game) {
        let Some(mut l) = self.living.take() else {
            return;
        };
        let t = g.tick;
        l.sail(self, g);
        if g.schema>=52 {l.wild_watch(self,g)}
        if t % 360 == 0 {
            l.habitat_dawn(t, g.map.seed, self.weather().unwrap_or_else(||g.storm()));
            for (k, p) in self.ports.iter_mut().enumerate() {
                let work = l.villages.as_mut().map(|villages| villages.work(k, p, t));
                l.towns[k].day(p, k, t, work);
            }
            if let Some(villages) = &mut l.villages {
                let aftermath=std::array::from_fn(|k|l.habitats[k].aftermath(t));
                villages.dawn(&mut l.towns, self, t, g.map.seed, aftermath, &mut l.habitats);
            }
            if g.schema>=46 && l.villages.as_ref().is_some_and(|c|c.autonomous()){
                l.echoes.dawn(self,t);
                if g.schema>=47{l.station_dawn(self,t)}
            }
            l.wild_dawn(self,t);
            l.kin(self, g);
            l.correspond(self, t);
            for i in 0..3 {
                l.open(self, g, i);
            }
        }
        if t % 60 == 0 {
            for (k, p) in self.ports.iter_mut().enumerate() {
                l.towns[k].quote(p);
            }
            for i in 0..3 {
                l.reflect(self, g, i);
            }
            let i = (t / 60 % 3) as usize;
            l.dispatch(self, g, i);
        }
        self.living = Some(l);
    }
}

#[cfg(test)]
#[test]
fn urban_herb_distribution_preserves_five_after_basic_consumption(){
    let mut v=Voyage::new("reserve".into(),false,1);
    let p=&mut v.ports[3];
    let mut t=Town{residents:120,health:95,..Default::default()};
    for (stock,used) in [(0,0),(4,1),(6,1),(7,2),(9,4),(30,4)]{
        p.stock[2]=stock;
        let spent=p.spent[2];
        t.day(p,3,360,Some([0;4]));
        assert_eq!(t.output[2],0);
        assert_eq!(t.consumed[2],used);
        assert_eq!(p.stock[2],stock-used);
        assert_eq!(p.spent[2]-spent,u64::from(used));
    }
}
