//! Keep connected family trees together while allowing new arrivals indefinitely.
//! Array offsets are local to the current census. Display numbers never change.
use super::*;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Memorial {
    pub(super) count: u32,
    pub(super) born: u32,
    pub(super) inherited: u32,
    pub(super) returned: u32,
    pub(super) moves: u64,
    pub(super) care: u32,
    home: [u32; 5],
    third: bool,
    graduate: bool,
    named: bool,
    last: u32,
    ids: Vec<u32>,
    // Display id, home, profession, age, last day, estate, named beneficiary.
    recent: Vec<(u32, usize, usize, u32, u32, u32, Option<u32>)>,
}

impl Memorial {
    pub(super) fn empty(&self) -> bool {
        self.count == 0
    }
    pub(super) fn number(&self, i: usize) -> u32 {
        self.ids.get(i).copied().unwrap_or(i as u32)
    }
    pub(super) fn retired(&self, id: u32) -> bool {
        self.count > 0
            && id < self.count + self.ids.len() as u32
            && self.ids.binary_search(&id).is_err()
    }
    pub(super) fn index(&self, id: u32) -> Option<usize> {
        if self.empty() {
            Some(id as usize)
        } else {
            self.ids.binary_search(&id).ok()
        }
    }
    pub(super) fn issue(&mut self, i: usize) -> usize {
        let id = i + self.count as usize;
        if self.count != 0 {
            self.ids.push(id as u32);
        }
        id
    }
    pub(super) fn valid(&self, n: usize, day: u32, schema: u32) -> bool {
        if self.count == 0 {
            return self.ids.is_empty()
                && self.recent.is_empty()
                && self.home == [0; 5]
                && self.last == 0
                && self.born == 0
                && self.inherited == 0
                && self.returned == 0
                && self.moves == 0
                && self.care == 0
                && !self.third
                && !self.graduate
                && !self.named;
        }
        if schema < 25
            || self.count > 200_000_000
            || self.born > self.count
            || self.home.iter().map(|&x| u64::from(x)).sum::<u64>() != u64::from(self.count)
            || self.last > day
            || self.last == 0
            || self.moves > 500_000_000
            || self.ids.len() != n
            || !self.ids.windows(2).all(|w| w[0] < w[1])
            || self.ids.iter().any(|&i| i >= self.count + n as u32)
            || self.recent.len() != self.count.min(32) as usize
        {
            return false;
        }
        let mut seen = std::collections::HashSet::new();
        self.recent.iter().all(|&(id, k, job, age, d, _, heir)| {
            id < self.count + n as u32
                && k < 5
                && job < 4
                && age >= 82
                && age <= 20_000_000
                && d > 0
                && d <= self.last
                && self.ids.binary_search(&id).is_err()
                && seen.insert(id)
                && heir.map_or(true, |v| {
                    v != id && v < self.count + n as u32 && self.ids.binary_search(&v).is_err()
                })
        })
    }
}

impl Society {
    pub(in crate::living::village) fn archived(&self) -> (u64, u64) {
        (self.memorial.moves, u64::from(self.memorial.count))
    }
    pub(super) fn family_awards(&self) -> [bool; 3] {
        [
            self.memorial.third
                || self.citizens.iter().any(|p| {
                    p.parents
                        .is_some_and(|r| r.iter().any(|&i| self.citizens[i].parents.is_some()))
                }),
            self.memorial.graduate || self.citizens.iter().any(|p| p.book.graduated()),
            self.memorial.named
                || self.citizens.iter().any(|p| {
                    p.legacy
                        .is_some_and(|(j, n, _)| j.is_some() && j == p.book.nominated && n > 0)
                }),
        ]
    }
    pub(in crate::living::village) fn archive_families(&mut self, c: &mut Villages) {
        let day = self.era.day;
        let len = self.citizens.len();
        if len < 1800 || (day % 30 != 0 && len < municipal::HISTORY - 20) {
            return;
        }
        let mut keep = vec![false; len];
        let mut edges = vec![Vec::new(); len];
        let mut queue = Vec::new();
        for (i, a) in self.citizens.iter().enumerate() {
            if a.legacy
                .map_or(true, |(_, _, d)| day.saturating_sub(d) < 30)
            {
                queue.push(i)
            }
            if let Some(parents) = a.parents {
                for j in parents {
                    edges[i].push(j);
                    edges[j].push(i)
                }
            }
            if let Some(j) = a.partner {
                edges[i].push(j)
            }
            edges[i].extend(a.milestones.iter().map(|&(_, _, j)| j));
        }
        for e in &c.stories {
            if let Some(i) = e.person {
                queue.push(i)
            }
            if matches!(e.kind, 3 | 12) {
                queue.push(e.detail)
            }
        }
        for e in &self.history {
            if (3..=9).contains(&e.kind) {
                queue.push(e.a);
                queue.push(e.b);
                if e.kind == 7 {
                    queue.push(e.value as usize)
                }
            }
        }
        while let Some(i) = queue.pop() {
            if !keep[i] {
                keep[i] = true;
                queue.extend(edges[i].iter().copied());
            }
        }
        if keep.iter().all(|&b| b) {
            return;
        }
        let mut map = vec![usize::MAX; len];
        let mut size = 0;
        for (i, &save) in keep.iter().enumerate() {
            if save {
                map[i] = size;
                size += 1
            }
        }
        let [third, graduate, named] = self.family_awards();
        let m = &mut self.memorial;
        m.third = third;
        m.graduate = graduate;
        m.named = named;
        let ids = if m.ids.is_empty() {
            (0..len as u32).collect()
        } else {
            std::mem::take(&mut m.ids)
        };
        let mut cards = std::mem::take(&mut m.recent);
        for i in 0..len {
            let r = &mut c.residents[i];
            let a = &mut self.citizens[i];
            if !keep[i] {
                let (j, gold, d) = a.legacy.expect("only retired records");
                m.count += 1;
                m.born += u32::from(a.parents.is_some());
                m.moves += u64::from(r.moves);
                m.home[r.home] += 1;
                m.care = m.care.saturating_add(a.care);
                if j.is_some() {
                    m.inherited += gold
                } else {
                    m.returned += gold
                }
                cards.push((ids[i], r.home, r.job, r.age, d, gold, j.map(|n| ids[n])));
                continue;
            }
            m.ids.push(ids[i]);
            let remap = |n: usize| map[n];
            r.friend = r.friend.map(remap);
            a.partner = a.partner.map(remap);
            a.parents = a.parents.map(|p| p.map(remap));
            // A teacher's name stays on the diploma without retaining the teacher's whole family.
            if let Some(j) = a.book.tutor {
                if keep[j] {
                    a.book.tutor = Some(remap(j));
                } else {
                    a.book.former_tutor = Some(ids[j]);
                    a.book.tutor = None;
                }
            }
            a.book.nominated = a.book.nominated.map(remap);
            if let Some((j, _, _)) = &mut a.legacy {
                *j = j.map(remap)
            }
            for (_, _, j) in &mut a.milestones {
                *j = map[*j]
            }
        }
        m.last = day;
        cards.sort_unstable_by_key(|x| (x.4, x.0));
        m.recent = cards.split_off(cards.len().saturating_sub(32));
        for t in &mut self.ties {
            t.a = map[t.a];
            t.b = map[t.b]
        }
        for e in &mut c.stories {
            e.person = e.person.map(|j| map[j]);
            if matches!(e.kind, 3 | 12) {
                e.detail = map[e.detail]
            }
        }
        for e in &mut self.history {
            if (3..=9).contains(&e.kind) {
                e.a = map[e.a];
                e.b = map[e.b];
                if e.kind == 7 {
                    e.value = map[e.value as usize] as u32
                }
            }
        }
        let mut mask = keep.iter();
        c.residents.retain(|_| *mask.next().unwrap());
        let mut mask = keep.iter();
        self.citizens.retain(|_| *mask.next().unwrap());
    }
}
