//! Port correspondence runs on the unbroken island calendar, even over a new season.
use super::*;
use crate::voyage::Cargo;

// Payment to local crews, cargo kind and quantity, delayed effect for each option.
// Cargo is consumed by the project. Production is delivered to the local warehouse.
const CASES: [[u32; 5]; 16] = [
    [4, 2, 2, 6, 5],   // sick bay
    [5, 1, 2, 0, 4],   // nets
    [3, 0, 3, 2, 6],   // marsh herb pickers
    [6, 3, 1, 1, 7],   // storm salvage
    [4, 1, 2, 3, 8],   // pit props
    [3, 2, 1, 9, 5],   // exhausted scouts
    [5, 0, 2, 10, 7],  // border talks
    [4, 1, 3, 7, 9],   // fog signals
    [3, 3, 1, 4, 1],   // shipwright apprentice
    [5, 2, 2, 5, 8],   // spring water
    [6, 0, 4, 8, 3],   // rescue training
    [4, 3, 2, 2, 0],   // hothouse
    [4, 0, 2, 11, 9],  // inn
    [5, 1, 2, 11, 4],  // night school
    [3, 2, 1, 10, 11], // shared dictionary
    [6, 3, 1, 7, 6],   // ferry
];
// grain, lumber, herbs, ore, goodwill, health, treatment, scouting,
// healing, rest, diplomatic standing, skills.
const AMOUNT: [u32; 12] = [8, 5, 4, 3, 4, 8, 4, 1, 24, 28, 2, 2];
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Letter {
    serial: u32,
    n: usize,
    k: usize,
    posted: u32,
    // 0 local crew, 1 supply, 2 decline. Expiry never charges or interrupts play.
    reply: Option<(u8, u32)>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Receipt {
    letter: Letter,
    fallback: bool,
    day: u32,
    // None for lapse or refusal. The actual effect may be goodwill if the need passed.
    effect: Option<(usize, u32)>,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub(super) struct Mail {
    serial: u32,
    pending: Option<Letter>,
    recent: Vec<Receipt>,
    paid: u32,
    supplied: u32,
    declined: u32,
    expired: u32,
}
impl Letter {
    fn valid(&self, d: u32) -> bool {
        self.serial > 0
            && self.n < CASES.len()
            && self.k < 5
            && self.posted >= 2
            && self.posted <= d
            && self.posted % 6 == 2
            && self.reply.map_or(true, |(a, r)| {
                a <= 2 && r >= self.posted && r < self.posted + 4 && r <= d
            })
    }
    fn due(&self) -> u32 {
        self.reply
            .map_or(self.posted + 4, |(a, r)| r + if a == 2 { 0 } else { 2 })
    }
}
impl Mail {
    pub(super) fn paid_count(&self)->u64{u64::from(self.paid)+u64::from(self.supplied)}
    pub(super) fn empty(&self) -> bool {
        self.serial == 0
    }
    pub(super) fn valid(&self, d: u32, schema: u32) -> bool {
        if d > 10_000_000 || (schema < 30 && !self.empty()) {
            return false;
        }
        let finished = [self.paid, self.supplied, self.declined, self.expired];
        let done = finished.iter().map(|&x| u64::from(x)).sum::<u64>();
        if self.serial > (d + 4) / 6
            || done + u64::from(self.pending.is_some()) != u64::from(self.serial)
            || self.recent.len() as u64 != done.min(12)
        {
            return false;
        }
        let mut seen = [0u32; 4];
        let mut last = 0;
        for (i, r) in self.recent.iter().enumerate() {
            let l = &r.letter;
            if !l.valid(d)
                || l.posted <= last
                || l.serial != done as u32 - self.recent.len() as u32 + i as u32 + 1
                || r.day != l.due()
                || r.day > d
            {
                return false;
            }
            let a = l.reply.map_or(3, |x| x.0 as usize);
            seen[a] += 1;
            if a < 2 {
                let Some((e, q)) = r.effect else { return false };
                if (12..=18).contains(&e) {
                    if schema<32 || !r.fallback || q!=1 || e!=7+CASES[l.n][a+3] as usize {return false}
                } else if e >= AMOUNT.len()
                    || q > AMOUNT[e]
                    || r.fallback != (e != CASES[l.n][a + 3] as usize)
                    || (r.fallback && !(e == 4 && q <= 1))
                    || (e != 4 && q == 0)
                {
                    return false;
                }
            } else if r.effect.is_some() || r.fallback {
                return false;
            }
            last = r.day;
        }
        seen.iter().zip(finished).all(|(&n, t)| n <= t)
            && self.pending.as_ref().map_or(true, |l| {
                l.valid(d) && l.serial == self.serial && l.posted > last && l.due() > d
            })
    }
    fn close(&mut self, day: u32, effect: Option<(usize, u32)>) {
        let letter = self.pending.take().unwrap();
        match letter.reply.map(|x| x.0) {
            Some(0) => self.paid += 1,
            Some(1) => self.supplied += 1,
            Some(2) => self.declined += 1,
            _ => self.expired += 1,
        }
        if self.recent.len() == 12 {
            self.recent.remove(0);
        }
        let fallback = effect.is_some_and(|(e, _)| {
            e != CASES[letter.n][3 + letter.reply.unwrap().0 as usize] as usize
        });
        self.recent.push(Receipt {
            fallback,
            letter,
            day,
            effect,
        });
    }
}
impl Society {
    pub(super) fn valid_receipts(&self)->bool{
        let mut seen=[[0;7];5];
        for r in &self.mail.recent{
            if let Some((e,_))=r.effect{
                if (12..=18).contains(&e){
                    let k=r.letter.k;
                    seen[k][e-12]+=1;
                    if seen[k][e-12]>self.received_gifts(k,e+4){return false}
                }
            }
        }
        true
    }
    pub(in crate::living::village) fn dispatch_offer(
        &self,
        ports: &[Port; 5],
        towns: &[Town; 5],
        c: &Villages,
    ) -> Option<serde_json::Value> {
        let l = self.mail.pending.as_ref()?;
        let [gold, good, qty, a, b] = CASES[l.n];
        let k = l.k;
        let current = [a, b].map(|e| self.capacity(e as usize, k, c, &towns[k], &ports[k]));
        Some(
            serde_json::json!({"gold":gold,"good":good,"qty":qty,"current":current,"effects":[[a,AMOUNT[a as usize]],[b,AMOUNT[b as usize]]],
            "open":ports[l.k].route && !self.era.blockaded(l.k),"room":ports[l.k].cash<1_000_000-gold}),
        )
    }
    pub(super) fn answer(
        &mut self,
        serial: u32,
        choice: u8,
        ports: &mut [Port; 5],
        cash: &mut Cargo,
    ) -> bool {
        let Some(l) = self.mail.pending.as_mut() else {
            return false;
        };
        let d = self.era.day;
        if serial != l.serial || choice > 2 || l.reply.is_some() || d >= l.posted + 4 {
            return false;
        }
        let p = &mut ports[l.k];
        let [gold, good, qty, _, _] = CASES[l.n];
        match choice {
            0 => {
                if cash.gold < gold || p.cash >= 1_000_000 - gold {
                    return false;
                }
                cash.gold -= gold;
                p.cash += gold;
            }
            1 => {
                let supply = match good {
                    0 => &mut cash.food,
                    1 => &mut cash.wood,
                    2 => &mut cash.herb,
                    _ => &mut cash.ore,
                };
                if *supply < qty || !p.route || self.era.blockaded(l.k) {
                    return false;
                }
                *supply -= qty;
            }
            _ => {}
        }
        l.reply = Some((choice, d));
        if choice == 2 {
            self.mail.close(d, None)
        }
        true
    }
    fn relevant(&self, n: usize, k: usize, p: &Port, t: &Town, impact: u8) -> bool {
        match n {
            0 => p.patients > 0,
            1 => p.stock[0] < 22 + t.residents / 4,
            2 => impact == 2 || p.stock[2] < 15 + t.residents / 5,
            3 => !p.route || impact == 1,
            4 => p.stock[3] < 12,
            5 => self
                .heroes
                .iter()
                .any(|h| h.home == k && h.agent.energy < 70),
            6 => self.era.blockaded(k),
            7 => self.era.quest.scouting[k] == 0,
            8 => p.stock[1] < 16,
            9 => t.health < 80,
            10 => self.era.quest.cleared[k] > 0,
            11 => t.residents >= 24,
            12 => self.heroes.iter().any(|h| h.home == k),
            13 => self.offices[k].town,
            14 => self
                .era
                .relations
                .iter()
                .any(|r| r.zone == k && r.standing < 2),
            _ => p.route && p.cash < 20,
        }
    }
    pub(super) fn mail_dawn(
        &mut self,
        seed: u32,
        c: &mut Villages,
        towns: &mut [Town; 5],
        ports: &mut [Port; 5],
        aftermath: [u8; 5],
    ) {
        let d = self.era.day;
        if let Some(l) = &self.mail.pending {
            if d < l.due() {
                return;
            }
            let (n, k, reply) = (l.n, l.k, l.reply);
            let effect = reply.map(|(a, _)| {
                let e = CASES[n][3 + a as usize] as usize;
                self.project(e, k, c, &mut towns[k], &mut ports[k])
            });
            self.mail.close(d, effect);
        }
        if d % 6 != 2
            || self
                .mail
                .recent
                .last()
                .is_some_and(|r| r.letter.posted >= d)
        {
            return;
        }
        let salt = hash(seed ^ d.wrapping_mul(137));
        // Filter by local need. Prioritize short-lived emergencies and rotate away from recent topics.
        let Some((n, k)) = (0..CASES.len())
            .flat_map(|n| (0..5).map(move |k| (n, k)))
            .filter(|&(n, k)| self.relevant(n, k, &ports[k], &towns[k], aftermath[k]))
            .min_by_key(|&(n, k)| {
                let age = self
                    .mail
                    .recent
                    .iter()
                    .rev()
                    .take(9)
                    .position(|r| r.letter.n == n)
                    .unwrap_or(9);
                let crisis = match n {
                    0 => ports[k].patients >= 3,
                    2 => aftermath[k] == 2 || ports[k].stock[2] < 5,
                    3 | 6 => true,
                    _ => false,
                };
                let urgent = crisis && age >= 6;
                // Choose a theme first. Otherwise a common issue gets up to five tickets.
                (
                    !urgent,
                    9 - age,
                    hash(salt ^ n as u32),
                    hash(salt.rotate_left(11) ^ k as u32),
                )
            })
        else {
            return;
        };
        self.mail.serial += 1;
        self.mail.pending = Some(Letter {
            serial: self.mail.serial,
            n,
            k,
            posted: d,
            reply: None,
        });
    }
    // This is a snapshot, not a reservation. The two-day project uses the actual recipients at settlement.
    pub(super) fn capacity(&self, e: usize, k: usize, c: &Villages, t: &Town, p: &Port) -> u32 {
        let room = match e {
            0..=3 => 999_999u32.saturating_sub(p.stock[e]),
            4 => (100 - p.trust).max(0) as u32,
            5 => (100 - t.health).max(0) as u32,
            6 => p.patients,
            7 => 3u32.saturating_sub(self.era.quest.scouting[k]),
            8 | 9 => self
                .heroes
                .iter()
                .enumerate()
                .filter(|(i, h)| h.home == k && !self.era.quest.on_team(*i))
                .map(|(_, h)| {
                    (100 - if e == 8 { h.agent.hp } else { h.agent.energy }).max(0) as u32
                })
                .max()
                .unwrap_or(0),
            10 => self
                .era
                .relations
                .iter()
                .filter(|r| r.zone == k)
                .map(|r| (8 - r.standing) as u32)
                .max()
                .unwrap_or(0),
            _ => c
                .residents
                .iter()
                .filter(|r| r.home == k && !r.dead && r.child.is_none() && r.age < 64)
                .map(|r| 10u32.saturating_sub(r.experience))
                .max()
                .unwrap_or(0),
        };
        AMOUNT[e].min(room)
    }
    pub(super) fn project(
        &mut self,
        e: usize,
        k: usize,
        c: &mut Villages,
        t: &mut Town,
        p: &mut Port,
    ) -> (usize, u32) {
        let amount = self.capacity(e, k, c, t, p);
        let gain = match e {
            0..=3 => {
                let n = amount.min(999_999u32.saturating_sub(p.stock[e]));
                p.stock[e] += n;
                t.quote(p);
                n
            }
            4 => 0,
            5 => {
                let n = amount.min((100 - t.health).max(0) as u32);
                t.health += n as i32;
                n
            }
            6 => {
                let n = p.treat(amount);
                t.quote(p);
                n
            }
            7 => {
                let q = &mut self.era.quest.scouting[k];
                let n = amount.min(3u32.saturating_sub(*q));
                *q += n;
                n
            }
            8 | 9 => {
                let q = &self.era.quest;
                self.heroes
                    .iter_mut()
                    .enumerate()
                    .filter(|(i, h)| h.home == k && !q.on_team(*i))
                    .map(|(_, h)| {
                        if e == 8 {
                            &mut h.agent.hp
                        } else {
                            &mut h.agent.energy
                        }
                    })
                    .min_by_key(|x| **x)
                    .map_or(0, |x| {
                        let n = amount.min((100 - *x).max(0) as u32);
                        *x += n as i32;
                        n
                    })
            }
            10 => self
                .era
                .relations
                .iter_mut()
                .filter(|r| r.zone == k)
                .min_by_key(|r| r.standing)
                .map_or(0, |r| {
                    let n = amount.min((8 - r.standing) as u32);
                    r.standing += n as i32;
                    r.allied = r.standing >= 4;
                    n
                }),
            _ => c
                .residents
                .iter_mut()
                .filter(|r| {
                    r.home == k && !r.dead && r.child.is_none() && r.age < 64 && r.experience < 10
                })
                .min_by_key(|r| r.experience)
                .map_or(0, |r| {
                    let n = amount.min(10 - r.experience);
                    r.experience += n;
                    n
                }),
        };
        if gain > 0 {
            return (e, gain);
        }
        if self.store_gift(k,e){return (12+e-5,1)}
        let before = p.trust;
        p.goodwill(if e == 4 { amount as i32 } else { 1 });
        (4, p.trust.abs_diff(before))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::world;
    use super::*;
    #[test]
    fn disaster_and_checkup_precede_normal_topics_and_funded_help_meets_the_queue() {
        for (hazard, n) in [(0, 0), (1, 3), (2, 2)] {
            let mut g = world(741);
            let v = g.voyage.as_mut().unwrap();
            let l = v.living.as_mut().unwrap();
            let c = l.villages.as_mut().unwrap();
            let mut s = c.society.take().unwrap();
            for p in &mut v.ports {
                p.patients = 0;
                p.stock[2] = 60;
                p.route = true;
            }
            let mut damage = [0; 5];
            damage[3] = hazard;
            s.era.day = 2;
            if hazard == 0 {
                l.towns[3].residents = 120;
                l.towns[3].output = [2; 4];
                s.checkups(&l.towns, &mut v.ports);
                assert_eq!(v.ports[3].patients, 4);
            }
            s.mail_dawn(741, c, &mut l.towns, &mut v.ports, damage);
            let ltr = s.mail.pending.as_ref().unwrap();
            assert_eq!((ltr.k, ltr.n), (3, n));
            if hazard == 0 {
                let mut cash = Cargo {
                    gold: 4,
                    ..Default::default()
                };
                assert!(s.answer(1, 0, &mut v.ports, &mut cash));
                s.era.day = 4;
                s.mail_dawn(741, c, &mut l.towns, &mut v.ports, damage);
                assert_eq!(v.ports[3].patients, 0);
                assert_eq!(s.mail.recent[0].effect, Some((6, 4)));
            }
        }
    }
    #[test]
    fn reserves_intercept_redundant_treatment_without_double_counting(){
        let mut g=world(741);
        let v=g.voyage.as_mut().unwrap();
        let l=v.living.as_mut().unwrap();
        let c=l.villages.as_mut().unwrap();
        let mut s=c.society.take().unwrap();
        assert!(s.reserve_order(0,17,0,0,&mut v.ports[0]));
        s.era.day=2;
        s.mail.serial=1;
        s.mail.pending=Some(Letter{n:0,k:0,posted:2,serial:1,reply:None});
        let mut cash=Cargo{gold:4,..Default::default()};
        assert!(s.answer(1,0,&mut v.ports,&mut cash));
        s.era.day=3;
        v.ports[0].stock[2]=0;
        s.reserves(c,&mut l.towns,&mut v.ports,&mut l.habitats,3*DAY);
        s.era.day=4;
        v.ports[0].patients=0;
        let before=v.ports[0].trust;
        for _ in 0..2{s.mail_dawn(741,c,&mut l.towns,&mut v.ports,[0;5]);}
        assert_eq!(s.mail.recent[0].effect,Some((13,1)));
        assert_eq!(before,v.ports[0].trust);
        assert_eq!((cash.gold,s.received_gifts(0,17)),(0,1));
        s.reserves(c,&mut l.towns,&mut v.ports,&mut l.habitats,4*DAY);
        assert!(s.valid_reserves(32)&&s.mail.valid(4,32)&&s.valid_receipts());
        assert!(!s.mail.valid(4,31));
        s.era.day=5;
        v.ports[0].patients=5;
        s.reserves(c,&mut l.towns,&mut v.ports,&mut l.habitats,5*DAY);
        assert_eq!(v.ports[0].patients,1);
        assert!(s.valid_reserves(32)&&s.valid_receipts());
        s.stores.clear();assert!(!s.valid_receipts());
    }
    #[test]
    fn all_projects_use_real_funds_and_resolve_once() {
        for (n, [gold, good, qty, a, b]) in CASES.into_iter().enumerate() {
            for choice in 0..2 {
                let mut g = world(741);
                let v = g.voyage.as_mut().unwrap();
                let l = v.living.as_mut().unwrap();
                let c = l.villages.as_mut().unwrap();
                let mut s = c.society.take().unwrap();
                s.era.day = 2;
                s.era.relations[0].zone = 0;
                s.era.relations[0].standing = 3;
                s.mail.serial = 1;
                s.mail.pending = Some(Letter {
                    n,
                    serial: 1,
                    k: 0,
                    posted: 2,
                    reply: None,
                });
                let p = &mut v.ports[0];
                p.route = true;
                p.trust = 0;
                p.patients = 8;
                l.towns[0].health = 40;
                let cash = p.cash;
                s.heroes[0].home = 0;
                s.heroes[0].agent.hp = 40;
                s.heroes[0].agent.energy = 40;
                let mut wallet = Cargo::default();
                assert!(!s.answer(1, choice, &mut v.ports, &mut wallet));
                assert_eq!(s.mail.pending.as_ref().unwrap().reply, None);
                let preview = s.dispatch_offer(&v.ports, &l.towns, c).unwrap();
                assert_eq!(
                    preview["current"],
                    json!([AMOUNT[a as usize], AMOUNT[b as usize]])
                );
                wallet.gold = gold;
                match good {
                    0 => wallet.food = qty,
                    1 => wallet.wood = qty,
                    2 => wallet.herb = qty,
                    _ => wallet.ore = qty,
                }
                assert!(!s.answer(0, choice, &mut v.ports, &mut wallet));
                assert!(!s.answer(1, 3, &mut v.ports, &mut wallet));
                assert!(s.answer(1, choice, &mut v.ports, &mut wallet));
                assert!(!s.answer(1, choice, &mut v.ports, &mut wallet));
                assert_eq!(wallet.gold + v.ports[0].cash, cash + gold);
                assert_eq!(wallet.gold, if choice == 0 { 0 } else { gold });
                assert_eq!(
                    wallet.wood + wallet.herb + wallet.ore + wallet.food,
                    if choice == 1 { 0 } else { qty }
                );
                assert!(s.mail.valid(2, 30) && !s.mail.valid(2, 29));
                s.era.day = 3;
                s.mail_dawn(741, c, &mut l.towns, &mut v.ports, [0; 5]);
                assert!(s.mail.pending.is_some());
                s.era.day = 4;
                s.mail_dawn(741, c, &mut l.towns, &mut v.ports, [0; 5]);
                s.mail_dawn(741, c, &mut l.towns, &mut v.ports, [0; 5]);
                let e = if choice == 0 { a } else { b } as usize;
                assert_eq!(s.mail.recent.len(), 1);
                assert_eq!(
                    s.mail.recent[0].effect,
                    Some((e, AMOUNT[e])),
                    "case {n} path {choice}"
                );
                assert!(s.mail.valid(4, 30));
                s.mail.recent[0].effect = Some((e, AMOUNT[e] + 1));
                assert!(!s.mail.valid(4, 30));
            }
        }
    }
    #[test]
    fn blocked_supply_expiry_refusal_and_fallback() {
        let mut g = world(19);
        let v = g.voyage.as_mut().unwrap();
        let l = v.living.as_mut().unwrap();
        let c = l.villages.as_mut().unwrap();
        let mut s = c.society.take().unwrap();
        let mut wallet = Cargo {
            gold: 12,
            herb: 2,
            ..Default::default()
        };
        for (index, choice) in [3, 2, 0].into_iter().enumerate() {
            let serial = index as u32 + 1;
            let posted = 2 + index as u32 * 6;
            s.era.day = posted;
            s.mail.serial = serial;
            s.mail.pending = Some(Letter {
                n: 0,
                serial,
                k: 0,
                posted,
                reply: None,
            });
            v.ports[0].route = false;
            assert!(!s.answer(serial, 1, &mut v.ports, &mut wallet));
            v.ports[0].route = true;
            s.era.relations[0].war = 2;
            s.era.relations[0].zone = 0;
            assert!(!s.answer(serial, 1, &mut v.ports, &mut wallet));
            if choice < 3 {
                assert!(s.answer(serial, choice, &mut v.ports, &mut wallet))
            }
            v.ports[0].patients = 0;
            for d in posted + 1..=posted + 5 {
                s.era.day = d;
                s.mail_dawn(19, c, &mut l.towns, &mut v.ports, [0; 5]);
                assert!(s.mail.valid(d, 30));
            }
        }
        assert_eq!((wallet.gold, wallet.herb), (8, 2));
        assert_eq!((s.mail.expired, s.mail.declined, s.mail.paid), (1, 1, 1));
        assert_eq!(s.mail.recent[2].effect, Some((4, 1)));
    }
}
