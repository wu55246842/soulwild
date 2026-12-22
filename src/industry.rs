use super::*;

// At each port, raw inputs become a regional specialty. Port k+1 buys
// that specialty and adds its own raw input to make a finished product.
const RAW: [usize; 5] = [0, 2, 3, 1, 0];
const FINISH: [usize; 5] = [0, 2, 3, 1, 2];
const RESERVE: [u32; 4] = [8, 3, 4, 2];

impl Society {
    pub(super) fn govern(
        &mut self,
        c: &mut Villages,
        towns: &mut [Town; 5],
        ports: &mut [Port; 5],
        t: u64,
    ) {
        for k in 0..5 {
            let p = &mut ports[k];
            let town = &mut towns[k];
            let built = c.districts[k].built.iter().sum::<usize>();
            let upgrade =
                !self.offices[k].town && built >= 3 && town.residents >= 13 && town.health >= 55;
            if upgrade {
                self.offices[k].town = true;
                p.goodwill(5);
                self.note(t, 10, k, 0, 0, town.residents);
            }
            // Political groups field named candidates. Voting weighs the
            // resident's needs, ties, party and services actually provided.
            let o = &mut self.offices[k];
            if o.mandate.is_some_and(|(_, until)| until <= t) {
                o.mandate = None;
                o.policy = o.leader;
            }
            if !o.town {
                continue;
            }
            if upgrade || t >= o.ballot + 7 * DAY {
                let mut votes = [0u32; 3];
                let candidates: [Option<usize>; 3] = std::array::from_fn(|party| {
                    self.heroes
                        .iter()
                        .enumerate()
                        .filter(|(_, h)| h.party == party)
                        .max_by_key(|(_, h)| h.service[k] + u32::from(h.home == k) * 4)
                        .map(|(i, _)| i)
                });
                for (i, r) in c
                    .residents
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| !r.dead && r.home == k && r.child.is_none())
                {
                    let mut scores = [0i32; 3];
                    let voter = &self.citizens[i];
                    scores[voter.party] += 5;
                    if let Some(j) = r.friend.filter(|_| r.rapport >= 3) {
                        scores[self.citizens[j].party] += 2;
                    }
                    if let Some(j) = voter.partner.filter(|&j| !c.residents[j].dead) {
                        scores[self.citizens[j].party] += 1;
                    }
                    if p.patients > 1 || p.stock[2] < 5 {
                        scores[0] += 7;
                    }
                    if o.imported == 0 || p.cash < 30 {
                        scores[1] += 3;
                    }
                    if town.residents >= c.districts[k].beds() - 1 || voter.married {
                        scores[2] += 4;
                    }
                    for (group, hero) in candidates.iter().enumerate() {
                        if let Some(j) = hero {
                            scores[group] += (self.heroes[*j].service[k] / 6).min(3) as i32;
                        } else {
                            scores[group] -= 100;
                        }
                    }
                    let party = (0..3)
                        .max_by_key(|&j| (scores[j], j == voter.party))
                        .unwrap();
                    votes[party] += 1;
                }
                let winner = (0..3).max_by_key(|&j| (votes[j], j == o.leader)).unwrap();
                o.leader = winner;
                o.votes = votes;
                o.governor = candidates[winner];
                o.ballot = t;
                self.parties[winner] += 1;
                if o.mandate.is_none() {
                    o.policy = winner;
                }
                self.note(t, 11, k, winner, self.offices[k].policy, votes[winner]);
            }
            let o = &mut self.offices[k];
            if o.treasury >= 3 {
                let mut spent = false;
                match o.policy {
                    0 if p.patients > 0 && p.stock[2] > 0 => {
                        p.stock[2] -= 1;
                        p.spent[2] += 1;
                        p.treat(2);
                        spent = true;
                    }
                    0 if town.health < 100 => {
                        town.health = (town.health + 5).min(100);
                        spent = true;
                    }
                    1 => {
                        // Port retains a trading reserve to buy imports.
                        spent = true;
                    }
                    2 if c.districts[k].site.is_none() && c.districts[k].built[0] < 3 => {
                        spent = c.start(k, p, t, 0, false);
                    }
                    2 if p.stock[0] >= 8 && town.health < 100 => {
                        p.stock[0] -= 1;
                        p.spent[0] += 1;
                        town.health = (town.health + 4).min(100);
                        spent = true;
                    }
                    _ => {}
                }
                if spent {
                    o.treasury -= 3;
                    o.spent += 3;
                    p.cash += 3;
                }
            }
        }
    }
    pub(super) fn produce(
        &mut self,
        c: &Villages,
        towns: &mut [Town; 5],
        ports: &mut [Port; 5],
        t: u64,
    ) {
        for k in 0..5 {
            let p = &mut ports[k];
            let o = &mut self.offices[k];
            let raw = RAW[k];
            if c.workers(k, raw) > 0 && o.intermediate < 8 && p.stock[raw] >= RESERVE[raw] + 2 {
                p.stock[raw] -= 2;
                p.spent[raw] += 2;
                o.made += 1;
                o.intermediate += 1;
            }
            let local = FINISH[k];
            if o.imported > 0
                && p.stock[local] > RESERVE[local]
                && c.workers(k, local) > 0
                && o.goods < 6
            {
                o.imported -= 1;
                p.stock[local] -= 1;
                p.spent[local] += 1;
                o.processed += 1;
                o.goods += 1;
                self.note(t, 2, k, 0, (k + 4) % 5, 1);
            } else {
                o.stalled += 1;
            }
            let o = &mut self.offices[k];
            if o.goods > 0 {
                let town = &mut towns[k];
                let use_now = match k {
                    0 => {
                        p.stock[0] += 4;
                        true
                    } // Preserved rations
                    1 => {
                        if p.patients > 0 {
                            p.treat(2);
                        } else {
                            town.health = (town.health + 2).min(100);
                        }
                        true
                    }
                    2 => {
                        p.stock[3] += 2;
                        true
                    } // Reusable tools
                    3 => {
                        p.stock[1] += 2;
                        true
                    } // Reinforced beams
                    _ => {
                        p.stock[2] += 2;
                        true
                    } // Travel medicine
                };
                if use_now {
                    o.goods -= 1;
                    o.used += 1;
                }
            }
        }
        for k in 0..5 {
            let h = (k + 1) % 5;
            let o = &self.offices[k];
            if o.intermediate == 0
                || !ports[k].route
                || !ports[h].route
                || self.offices[h].imported >= 4
                || self.fleet.iter().any(|a| a.from == k)
            {
                continue;
            }
            let ask = 3 + u32::from(o.intermediate <= 2);
            let ceiling = 10
                + u32::from(self.offices[h].imported == 0) * 2
                + u32::from(self.offices[h].town && self.offices[h].policy == 1) * 2;
            // Competitive tenders. Losing bidders retain their money, and
            // cannot win by promising stock or cash they do not have.
            let mut offers = vec![];
            for j in 0..3 {
                let b = &self.companies[j];
                if !self.mutual.bidding(j) || b.funds < ask {
                    continue;
                }
                let load = self.fleet.iter().filter(|f| f.firm == j).count();
                let specialty = [0, 2, 1][j] == RAW[k] || (j == 2 && RAW[k] == 3);
                let offer = ceiling
                    - u32::from(specialty)
                    - (hash((t / DAY) as u32 ^ (k * 137 + j * 83) as u32) % 3);
                if offer > ports[h].cash {
                    continue;
                }
                let score = offer as i32 * 4 - 3 * i32::from(self.era.control[h] == Some(j))
                    + load as i32 * 6
                    - i32::from(b.reputation[h]) / 3;
                offers.push((score, offer, j));
            }
            offers.sort_unstable();
            let Some(&(_, bid, winner)) = offers.first() else {
                continue;
            };
            for &(_, _, j) in &offers[1..] {
                self.companies[j].losses += 1;
            }
            let firm = &mut self.companies[winner];
            firm.funds -= ask;
            firm.purchases += ask;
            firm.wins += 1;
            ports[k].cash += ask;
            self.escrow += bid;
            ports[h].cash -= bid; // Reserve the bid before another merchant visits.
            self.offices[k].intermediate -= 1;
            self.offices[k].exported += 1;
            self.bills.load(k,self.era.day,&mut ports[k]);
            self.fleet.push(Freight {
                from: k,
                firm: winner,
                start: t,
                eta: t + 120 + 24 * k as u64 + if self.era.blockaded(k) { 72 } else { 0 },
                ask,
                bid,
            });
            self.note(t, 0, k, winner, h, bid);
        }
    }
    pub(super) fn arrive(&mut self, ports: &mut [Port; 5], t: u64, storm: bool) {
        for i in (0..self.fleet.len()).rev() {
            if self.fleet[i].eta > t {
                continue;
            }
            let h = (self.fleet[i].from + 1) % 5;
            if storm || !ports[h].route {
                self.fleet[i].eta += 30;
                continue;
            }
            let f = self.fleet.remove(i);
            self.bills.unload(f.from,self.era.day,&mut ports[h]);
            let office = &mut self.offices[h];
            let sales = f.bid;
            self.escrow -= sales;
            let tax = sales * office.rate() / 100;
            // The destination deposited the entire payment on dispatch.
            office.treasury += tax;
            office.taxes += tax;
            office.imported += 1;
            office.received += 1;
            let b = &mut self.companies[f.firm];
            b.funds += sales - tax;
            b.taxes += tax;
            b.sales += sales;
            b.reputation[h] = (b.reputation[h] + 1).min(9);
            self.delivered += 1;
            self.note(t, 1, h, f.firm, f.from, sales);
        }
    }
    pub(super) fn valid_trade(&self, t: u64) -> bool {
        if self.fleet.len() > 5 || self.parties.iter().any(|&n| n > 100_000_000) {
            return false;
        }
        let mut seen = [false; 5];
        for f in &self.fleet {
            if f.from >= 5
                || seen[f.from]
                || f.firm >= 3
                || f.start > t
                || f.eta <= t
                || f.eta > t + 300
                || !(3..=4).contains(&f.ask)
                || !(7..=14).contains(&f.bid)
            {
                return false;
            }
            seen[f.from] = true;
        }
        if self.escrow != self.fleet.iter().map(|f| f.bid).sum::<u32>() {
            return false;
        }
        let mut taxes = 0u64;
        let mut total = 0u64;
        let mut elections = 0u64;
        for (k, o) in self.offices.iter().enumerate() {
            if o.leader >= 3
                || o.policy >= 3
                || o.ballot > t
                || o.town != o.governor.is_some()
                || o.governor
                    .is_some_and(|i| !self.heroes.get(i).is_some_and(|h| h.party == o.leader))
                || o.votes.iter().any(|&n| n > 120)
                || (o.town && o.votes.iter().sum::<u32>() == 0)
                || o.mandate.is_some_and(|(p, end)| {
                    !o.town || p != o.policy || end > t + 5 * DAY || end.saturating_add(DAY) <= t
                })
                || o.intermediate > 8
                || o.votes.iter().sum::<u32>() > 120
                || o.grants % 3 != 0
                || o.spent % 3 != 0
                || (o.mandate.is_none() && o.policy != o.leader)
                || o.imported > 4
                || o.goods > 6
                || [
                    o.treasury,
                    o.spent,
                    o.grants,
                    o.taxes,
                    o.made,
                    o.exported,
                    o.received,
                    o.processed,
                    o.used,
                    o.stalled,
                    o.closed_days,
                    o.repairs,
                ]
                .iter()
                .any(|&n| n > 500_000_000)
                || o.treasury + o.spent != o.taxes + o.grants
                || o.made != o.exported + o.intermediate
                || o.received != o.imported + o.processed
                || o.goods + o.used != o.processed
                || o.exported
                    != self.offices[(k + 1) % 5]
                        .received
                        .saturating_add(u32::from(seen[k]))
            {
                return false;
            }
            taxes += u64::from(o.taxes);
            total += u64::from(o.received);
            elections += u64::from(o.town);
        }
        if total != u64::from(self.delivered)
            || self.parties.iter().map(|&v| u64::from(v)).sum::<u64>() < elections
        {
            return false;
        }
        let mut wins = 0u64;
        for b in &self.companies {
            if [b.sales, b.taxes, b.losses, b.wins, b.funds, b.purchases]
                .iter()
                .any(|&n| n > 500_000_000)
                || b.reputation.iter().any(|&x| x > 9)
            {
                return false;
            }
            wins += u64::from(b.wins);
        }
        self.mutual.valid(&self.companies, self.era.day)
            && wins == total + self.fleet.len() as u64
            && taxes
                == self
                    .companies
                    .iter()
                    .map(|b| u64::from(b.taxes))
                    .sum::<u64>()
    }
}
