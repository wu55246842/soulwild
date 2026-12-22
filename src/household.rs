//! A child's classroom record never contributes to labor before adulthood.
use super::*;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct FamilyBook {
    pub(super) tutor: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) former_tutor: Option<u32>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub(super) study:Option<pupils::Study>,
    pub(super) course: Option<usize>,
    lessons: u32,
    pub(super) start: Option<u32>,
    honors: Option<u32>,
    pub(super) nominated: Option<usize>,
}
impl FamilyBook {
    pub(super) fn graduated(&self)->bool{self.honors.is_some()}
    pub(super) fn valid(
        &self,
        i: usize,
        people: &[Citizen],
        residents: &[Resident],
        day: u32,
    ) -> bool {
        let r = &residents[i];
        let p = &people[i];
        if let Some(j) = self.nominated {
            if j >= people.len()
                || i == j
                || r.age < 18
                || !((p.married && p.partner == Some(j))
                    || people[j].parents.is_some_and(|x| x.contains(&i)))
            {
                return false;
            }
        }
        if let Some(n) = self.course {
            if n >= 4 || p.parents.is_none() || self.start.is_none() || self.start.unwrap() > day {
                return false;
            }
        } else if self.start.is_some() || self.honors.is_some() {
            return false;
        }
        if self.lessons > r.age.min(18)
            || self.lessons > day
            || (self.lessons > 0) != (self.tutor.is_some() || self.former_tutor.is_some())
            || (self.former_tutor.is_some() && (self.tutor.is_some() || p.parents.is_none()))
        {
            return false;
        }
        if let Some(j) = self.tutor {
            if j >= people.len() || j == i || residents[j].age < 18 || p.parents.is_none() {
                return false;
            }
        }
        match self.honors {
            Some(bonus) => {
                self.course == Some(r.job)
                    && r.age >= 18
                    && bonus == self.lessons.min(8)
                    && bonus <= r.experience
                    && bonus > 0
            }
            None => self.course.is_none() || r.age < 18 || self.lessons == 0,
        }
    }
}
impl Society {
    pub(super) fn teach(&mut self, residents: &mut [Resident]) {
        // Most experienced available local teacher for each trade. Ties use census order.
        let mut faculty = [[None; 4]; 5];
        for (i, r) in residents.iter().enumerate() {
            if !r.dead && r.child.is_none() && r.age >= 18 && r.experience >= 5 {
                let slot = &mut faculty[r.home][r.job];
                if slot.map_or(true, |j: usize| residents[j].experience < r.experience) {
                    *slot = Some(i);
                }
            }
        }
        for (i, r) in residents.iter_mut().enumerate() {
            if r.child.is_none() || r.age < 6 {
                continue;
            }
            let b = &mut self.citizens[i].book;
            let trade = b.course.unwrap_or(r.job);
            if let Some(j) = faculty[r.home][trade] {
                b.tutor = Some(j);
                b.former_tutor = None;
                b.lessons += 1;
            }
            if r.age == 18 && b.course.is_some() && b.lessons > 0 {
                let bonus = b.lessons.min(8);
                r.job = trade;
                r.experience = bonus;
                b.honors = Some(bonus);
                if b.study.is_some(){self.schoolhouse.graduated+=1;}
            }
        }
    }
    pub(super) fn family_order(
        &mut self,
        order: Order,
        t: u64,
        residents: &[Resident],
        ports: &mut [Port; 5],
        cash: &mut crate::voyage::Cargo,
    ) -> bool {
        match order {
            Order::School {
                tick,
                student,
                trade,
            } if tick == t && student < residents.len() && trade < 4 && cash.gold >= 2 => {
                let r = &residents[student];
                let b = &mut self.citizens[student].book;
                if r.dead
                    || r.child.is_none()
                    || b.course.is_some()
                    || !residents.iter().any(|h| {
                        h.home == r.home
                            && !h.dead
                            && h.child.is_none()
                            && h.job == trade
                            && h.experience >= 5
                    })
                {
                    return false;
                }
                if ports[r.home].cash>=999_998{return false}
                self.schoolhouse.supersede(self.memorial.number(student));
                cash.gold -= 2;
                ports[r.home].cash += 2;
                b.start = Some(self.era.day);
                b.course = Some(trade);
                b.lessons = 0;
                b.tutor = None;
                b.former_tutor = None;
            }
            Order::Will { tick, person, heir } if tick == t && person < residents.len() => {
                let r = &residents[person];
                let p = &self.citizens[person];
                if r.dead || r.child.is_some() || p.book.nominated == heir {
                    return false;
                }
                if let Some(j) = heir {
                    if j >= residents.len()
                        || j == person
                        || residents[j].dead
                        || !((p.married && p.partner == Some(j))
                            || self.citizens[j]
                                .parents
                                .is_some_and(|x| x.contains(&person)))
                    {
                        return false;
                    }
                }
                self.citizens[person].book.nominated = heir;
            }
            _ => return false,
        }
        true
    }
}
