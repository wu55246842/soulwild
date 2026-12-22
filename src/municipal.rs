//! Island policy only. Story, personal expeditions, saving and time controls
//! remain accessible even while observing the autonomous community.
use super::*;
pub(super) const HISTORY: usize = 3200;
impl Villages {
    pub(in crate::living) fn permits(&self, order: &Order) -> bool {
        self.mode == 2
            || matches!(order, Order::Govern { .. })
            || (self.mode == 1
                && matches!(
                    order,
                    Order::Counsel { .. } | Order::Suggest { .. } | Order::Protect { .. }
                        | Order::Invite { .. }
                        | Order::School { .. }
                        | Order::Mediate { .. }
                        | Order::Wish { .. }
                        | Order::RaidPlan { .. }
                        | Order::Strategy { .. }
                        | Order::Counter { .. }
                        | Order::AidTeam { .. }
                        | Order::Back { .. }
                        | Order::Summit { .. }
                ))
    }
    pub(in crate::living) fn growing(&self) -> bool {
        self.districts.iter().any(|d| d.wards > 0)
    }
    pub(super) fn labor_counts(&self) -> [[usize; 4]; 5] {
        let mut counts = [[0; 4]; 5];
        for r in &self.residents {
            if !r.dead && r.child.is_none() && r.age < 64 {
                counts[r.home][r.job] += 1;
            }
        }
        counts
    }
    pub(super) fn settle_wards(&mut self, towns: &mut [Town; 5], ports: &mut [Port; 5], t: u64) {
        if !self.expansion {
            return;
        }
        let archived = self.society.as_ref().map_or(0, |s| s.archived().1 as u32);
        let mut counts = self.labor_counts();
        let mut alive = self.living_count();
        // One construction crew and at most two households per port per dawn.
        for k in 0..5 {
            let p = &mut ports[k];
            let town = &mut towns[k];
            let d = &mut self.districts[k];
            if !p.route || town.health < 60 || d.built[0] < 3 || d.built[1] == 0 {
                continue;
            }
            if d.wards < 8
                && d.site.is_none()
                && town.residents + 5 >= d.beds()
                && p.stock[1] >= 7
                && p.stock[3] >= 4
                && p.stock[0] >= 16
            {
                p.stock[1] -= 4;
                p.spent[1] += 4;
                p.stock[3] -= 2;
                p.spent[3] += 2;
                d.wards += 1;
            }
            if d.wards == 0 {
                continue;
            }
            for _ in 0..2 {
                if self.residents.len() >= HISTORY
                    || alive >= 580
                    || town.residents >= d.beds()
                    || p.stock[0] < 16
                {
                    break;
                }
                let job = if counts[k][0] * 3 < counts[k].iter().sum::<usize>() {
                    0
                } else {
                    (0..4).min_by_key(|&j| (counts[k][j], p.stock[j])).unwrap()
                };
                let i = self.residents.len();
                // Arrivals include established workers. Stagger retirement and
                // succession across generations instead of aging a whole ward together.
                let mut newcomer = Resident::new(k, job, t);
                newcomer.age += hash((i as u32 + archived).wrapping_mul(613) ^ (k as u32) ^ t as u32) % 24;
                self.residents.push(newcomer);
                p.stock[0] -= 2;
                p.spent[0] += 2;
                town.consumed[0] += 2;
                town.residents += 1;
                d.newcomers += 1;
                alive += 1;
                counts[k][job] += 1;
                if self.stories.len() == 48 {
                    self.stories.remove(0);
                }
                self.stories.push(Story {
                    tick: t,
                    kind: 5,
                    port: k,
                    detail: job,
                    person: Some(i),
                });
            }
        }
    }
}
