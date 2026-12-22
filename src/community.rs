use super::*;
use std::collections::HashSet;

// A resident has at most six ties. Index them once per dawn, retaining
// insertion order in Society::ties and never serializing this scratch space.
#[derive(Default,Clone)]
struct Neighbors {
    links: [usize;6],
    used: usize,
}
impl Neighbors {
    fn push(&mut self, i:usize) {
        self.links[self.used]=i;
        self.used+=1;
    }
}

impl Society {
    pub(super) fn enroll(&mut self, c: &Villages, seed: u32) {
        while self.citizens.len() < c.residents.len() {
            let i = self.citizens.len();
            let number=self.memorial.issue(i) as u32;
            let n = hash(seed ^ (number+1).wrapping_mul(719));
            self.citizens.push(Citizen {
                book: Default::default(),
                purse: 0,
                received: 0,
                legacy: None,
                milestones: vec![],
                party: (n % 3) as usize,
                willing: n % 5 != 0,
                parenting: n % 4 != 0,
                partner: None,
                married: false,
                days: 0,
                parents: None,
                dependents: 0,
                care: 0,
            });
        }
    }
    pub(in crate::living::village) fn settled(&self, i: usize) -> bool {
        self.citizens
            .get(i)
            .is_some_and(|a| a.married || a.partner.is_some())
    }
    pub(super) fn related(&self, a: usize, b: usize) -> bool {
        if a!=b && self.citizens[a].parents.is_none() && self.citizens[b].parents.is_none(){return false}
        // Parent indices precede the child. Reject any common ancestor.
        let ancestry = |i: usize| {
            let mut seen = vec![false; self.citizens.len()];
            seen[i] = true;
            for j in (0..=i).rev() {
                if !seen[j] {
                    continue;
                }
                if let Some([x, y]) = self.citizens[j].parents {
                    seen[x] = true;
                    seen[y] = true;
                }
            }
            seen
        };
        ancestry(a)
            .into_iter()
            .zip(ancestry(b))
            .any(|(x, y)| x && y)
    }
    fn meet(&mut self, a: usize, b: usize, k: usize, t: u64, conflict: bool, neighbors:&mut [Neighbors]) {
        let (a, b) = (a.min(b), a.max(b));
        let idx = if let Some(i) = neighbors[a].links[..neighbors[a].used].iter().copied().find(|&i|self.ties[i].a==a && self.ties[i].b==b) {
            i
        } else {
            if neighbors[a].used>=6||neighbors[b].used>=6 {return}
            neighbors[a].push(self.ties.len());
            neighbors[b].push(self.ties.len());
            self.ties.push(Tie {
                a,
                b,
                trust: [0, 0],
                meetings: 0,
                last: 0,
                peace: 0,
            });
            self.ties.len() - 1
        };
        let link = &mut self.ties[idx];
        if link.last == t {
            return;
        }
        link.last = t;
        link.meetings += 1;
        let old = link.trust;
        let fight = conflict && link.peace <= t && self.citizens[a].partner != Some(b);
        for j in 0..2 {
            let delta = if fight {
                -4 - j as i16
            } else if j == 1 && link.meetings % 3 == 0 {
                1
            } else {
                2
            };
            link.trust[j] = (link.trust[j] + delta).clamp(-20, 20);
        }
        let n = link.trust[0].min(link.trust[1]);
        let past = old[0].min(old[1]);
        if n <= -4 && past > -4 {
            self.debates += 1;
            self.note(t, 4, k, a, b, 0);
        } else if n >= 5 && past < 5 {
            self.note(t, 3, k, a, b, 0);
        }
    }
    pub(super) fn community(
        &mut self,
        c: &mut Villages,
        towns: &mut [Town; 5],
        ports: &mut [Port; 5],
        t: u64,
        seed: u32,
    ) {
        let day = t / DAY;
        self.teach(&mut c.residents);
        for (i, r) in c.residents.iter_mut().enumerate() {
            if let Some(age) = r.child {
                if age + 1 >= 18 {
                    r.child = None;
                    self.milestone(i, 4, i);
                    self.note(t, 8, r.home, i, i, 0);
                } else {
                    r.child = Some(age + 1);
                }
            }
        }
        let mut neighbors=vec![Neighbors::default();self.citizens.len()];
        for (i,tie) in self.ties.iter().enumerate(){
            neighbors[tie.a].push(i);
            neighbors[tie.b].push(i);
        }
        for k in 0..5 {
            let local: Vec<_> = c
                .residents
                .iter()
                .enumerate()
                .filter(|(_, r)| !r.dead && r.home == k && r.child.is_none())
                .map(|(i, _)| i)
                .collect();
            for (index, &a) in local.iter().enumerate() {
                if local.len() < 2 {
                    continue;
                }
                let b =
                    local[(index + 1 + (day as usize / 5) % 3 % (local.len() - 1)) % local.len()];
                let different = self.citizens[a].party != self.citizens[b].party;
                // Competing for the same post or disagreeing over scarce supplies.
                let conflict = different
                    && (c.residents[a].job == c.residents[b].job
                        || ports[k].stock[0] < 9
                        || (self.memorial.number(a) + self.memorial.number(b) + k as u32) % 7 == 0);
                self.meet(a, b, k, t, conflict,&mut neighbors);
            }
        }
        // Courtship needs reciprocity and repeated meetings, independently
        // chosen consent, adulthood, freedom from kinship and a shared home.
        for i in 0..self.ties.len() {
            let tie = &self.ties[i];
            let (a, b) = (tie.a, tie.b);
            let k = c.residents[a].home;
            if c.residents[a].dead
                || c.residents[b].dead
                || tie.last != t
                || tie.trust.iter().any(|&n| n < 8)
                || tie.meetings < 5
                || [a, b].iter().any(|&j| {
                    !self.citizens[j].willing
                        || self.citizens[j].partner.is_some()
                        || c.residents[j].child.is_some()
                })
                || self.related(a, b)
            {
                continue;
            }
            self.citizens[a].partner = Some(b);
            self.citizens[b].partner = Some(a);
            self.milestone(a, 1, b);
            self.milestone(b, 1, a);
            self.note(t, 5, k, a, b, 0);
        }
        let mut arrivals = [false; 5];
        for a in 0..self.citizens.len() {
            let Some(b) = self.citizens[a].partner else {
                continue;
            };
            if a > b {
                continue;
            }
            let k = c.residents[a].home;
            if c.residents[a].dead || c.residents[b].dead || c.residents[b].home != k {
                continue;
            }
            let p = &mut ports[k];
            if p.stock[0] < 4 {
                continue;
            }
            let days = self.citizens[a].days.saturating_add(1);
            self.citizens[a].days = days;
            self.citizens[b].days = days;
            if !self.citizens[a].married && days >= 4 && towns[k].health >= 40 {
                p.stock[0] -= 1;
                p.spent[0] += 1;
                self.citizens[a].married = true;
                self.citizens[b].married = true;
                self.milestone(a, 2, b);
                self.milestone(b, 2, a);
                self.note(t, 6, k, a, b, 0);
            }
            if !self.citizens[a].married {
                continue;
            }
            if self.citizens[a].dependents > 0 && p.patients > 0 && p.stock[2] > 3 && day % 3 == 0 {
                p.treat(1);
                p.stock[2] -= 1;
                p.spent[2] += 1;
                self.citizens[a].care += 1;
                self.citizens[b].care += 1;
            }
            if days < 9
                || arrivals[k]
                || self.citizens[a].dependents != 0
                || !self.citizens[a].parenting
                || !self.citizens[b].parenting
                || !self.citizens[a].willing
                || !self.citizens[b].willing
                || towns[k].residents >= c.districts[k].beds()
                || c.residents.len() >= municipal::HISTORY
                || c.living_count() >= if c.growing() {600} else {100}
                || c.residents[a].age >= 64
                || c.residents[b].age >= 64
                || towns[k].health < 55
                || p.stock[0] < 14
            {
                continue;
            }
            p.stock[0] -= 3;
            p.spent[0] += 3;
            towns[k].residents += 1;
            arrivals[k] = true;
            self.citizens[a].dependents += 1;
            self.citizens[b].dependents += 1;
            let child = c.residents.len();
            let mut newborn =
                Resident::new(k, c.residents[if (child + self.memorial.count as usize) % 2 == 0 { a } else { b }].job, t);
            newborn.child = Some(0);
            newborn.age = 0;
            c.residents.push(newborn);
            self.enroll(c, seed);
            self.citizens[child].parents = Some([a, b]);
            self.births += 1;
            self.milestone(a, 3, child);
            self.milestone(b, 3, child);
            self.milestone(child, 0, a);
            self.note(t, 7, k, a, b, child as u32);
        }
    }
    pub(super) fn valid_people(&self, c: &Villages, t: u64) -> bool {
        let n = c.residents.len();
        if self.citizens.len() != n
            || self.ties.len() > 3 * n
            || self.births > 200_000_000
            || self.debates > 100_000_000
            || self.mediations > 100_000_000
        {
            return false;
        }
        let mut families = vec![0u32; n];
        let mut births = 0;
        for (i, a) in self.citizens.iter().enumerate() {
            let r = &c.residents[i];
            if a.party >= 3
                || a.care > 100_000_000
                || r.child.is_some_and(|age| {
                    age >= 18
                        || a.parents.is_none()
                        || r.experience != 0
                        || r.moves != 0
                        || a.partner.is_some()
                        || r.clients != [0; 3]
                })
            {
                return false;
            }
            if let Some([x, y]) = a.parents {
                if x >= y
                    || y >= i
                    || !self.citizens[x].married
                    || self.citizens[x].partner != Some(y)
                    || !self.citizens[x].parenting
                    || !self.citizens[y].parenting
                    || (r.child.is_some() && c.residents[x].home != r.home)
                {
                    return false;
                }
                families[x] += 1;
                families[y] += 1;
                births += 1;
            }
        }
        if births + self.memorial.born != self.births {
            return false;
        }
        for (i, a) in self.citizens.iter().enumerate() {
            if families[i] != a.dependents || a.dependents > 1 {
                return false;
            }
            if let Some(j) = a.partner {
                if j >= n
                    || i == j
                    || !a.willing
                    || self.citizens[j].partner != Some(i)
                    || a.married != self.citizens[j].married
                    || a.days != self.citizens[j].days
                    || (a.married && a.days < 4)
                    || c.residents[i].home != c.residents[j].home
                    || (i<j && self.related(i, j))
                    || (!c.residents[i].dead
                        && !c.residents[j].dead
                        && !self
                            .ties
                            .iter()
                            .any(|p| p.a == i.min(j) && p.b == i.max(j) && p.meetings >= 5))
                {
                    return false;
                }
            } else if a.married || a.days != 0 {
                return false;
            }
        }
        let mut seen = HashSet::new();
        let mut links = vec![0usize; n];
        for p in &self.ties {
            if p.a >= p.b
                || p.b >= n
                || c.residents[p.a].dead
                || c.residents[p.b].dead
                || c.residents[p.a].child.is_some()
                || c.residents[p.b].child.is_some()
                || p.trust.iter().any(|n| n.unsigned_abs() > 20)
                || p.meetings == 0
                || p.meetings > 100_000_000
                || p.last > t
                || p.peace > t + 7 * DAY
                || !seen.insert((p.a, p.b))
            {
                return false;
            }
            links[p.a] += 1;
            links[p.b] += 1;
        }
        links.into_iter().all(|n| n <= 6)
    }
}
