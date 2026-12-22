//! Deterministic log replay. Each turn has one fixed tide, including after reload.
use super::*;
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub(super) struct Board {
    pub bell: bool,
    pub hazard: bool,
    pub linked: bool,
    pub invoked: bool,
    pub offered: bool,
    pub tool: Option<Tool>,
    pub rare: bool,
    pub triggered: bool,
    pub foe: u8,
    pub max_foe: u8,
    pub charge: u8,
    pub threat: u8,
    pub exposed: bool,
    pub limit: usize,
    pub turns_left: usize,
    pub turn: usize,
    pub depth: usize,
    pub life: u8,
    pub tide: u8,
    pub pearls: u8,
    pub site: usize,
    pub level: u8,
    pub roles: [usize; 2],
    pub used: [bool; 2],
    pub phase: u32,
}
impl Board {
    pub fn new(seed: u32, site: usize, level: u8, roles: [usize; 2]) -> Self {
        let max_foe = 7 + site as u8 * 3 + level * 2;
        // The last chamber floods two turns earlier on the hardest voyage.
        let limit = if site == 2 && level == 2 {
            8
        } else {
            12 - level as usize
        };
        let mut b = Self {
            bell: false,
            hazard: false,
            linked: false,
            invoked: false,
            offered: false,
            tool: None,
            rare: false,
            triggered: false,
            foe: max_foe,
            max_foe,
            charge: 0,
            threat: 0,
            exposed: false,
            limit,
            turns_left: limit,
            turn: 0,
            depth: 0,
            life: 10,
            tide: 0,
            pearls: 0,
            site,
            level,
            roles,
            used: [false; 2],
            phase: hash(seed ^ ((site + 7) as u32)),
        };
        b.update();
        b
    }
    pub(super) fn ring(&mut self) {
        self.bell = true;
        self.max_foe += 3;
        self.foe = self.max_foe;
        self.update();
    }
    fn update(&mut self) {
        // Each construct has a different pulse. Later phases hit harder.
        let cycles = [[0, 2, 1, 3], [1, 3, 0, 3], [3, 0, 2, 4]];
        let idx = (self.turn + self.phase as usize % 4) % 4;
        self.threat = cycles[self.site][idx]
            + u8::from(
                self.site == 2 && self.foe <= self.max_foe / 2 && cycles[self.site][idx] > 0,
            );
        self.hazard = self.bell
            && self.depth == 3
            && match self.site {
                0 => self.threat > 0,
                1 => self.threat >= 3,
                _ => (self.turn - 3) % 3 == 2,
            };
        if self.hazard && self.site == 2 {
            self.threat += 2;
        }
        self.exposed = self.level > 0 && self.site > 0 && self.threat == 0 && self.depth == 3;
        self.tide = 1 + ((self.phase.rotate_left(self.turn as u32 * 5) % 3) as u8);
    }
    pub fn end(&self) -> Option<End> {
        if self.life == 0 || self.turns_left == 0 && self.foe > 0 {
            Some(End::Lost)
        } else if self.foe == 0 {
            Some(End::Won)
        } else {
            None
        }
    }
    pub(super) fn link(&self) -> [u8; 5] {
        // damage, guard, healing, charge, pearls. Each traveler contributes once.
        let mut result = [3, 2, 0, 0, 0];
        for role in self.roles {
            let bonus = match role {
                0 => [0, 0, 0, 1, 0],
                1 => [0, 0, 2, 0, 0],
                2 => [0, 2, 0, 0, 0],
                3 => [0, 0, 0, 0, 2],
                4 => [2, 0, 0, 0, 0],
                _ => [1, 1, 0, 0, 0],
            };
            for (n, amount) in result.iter_mut().zip(bonus) {
                *n += amount;
            }
        }
        result
    }
    fn fight(&mut self, m: u8) -> bool {
        let (strike, guard) = match m {
            5 | 6 => {
                let slot = usize::from(m - 5);
                if self.used[slot] {
                    return false;
                }
                let effect = match self.roles[slot] {
                    0 => {
                        self.charge = 2;
                        (2, 2)
                    }
                    1 => {
                        self.life = (self.life + 4).min(10);
                        (0, 2)
                    }
                    2 => {
                        self.charge = (self.charge + 1).min(2);
                        (2, 5)
                    }
                    3 => {
                        self.pearls += 3;
                        (2, 1)
                    }
                    4 => (5, 0),
                    5 => (1 + self.threat, 5),
                    _ => return false,
                };
                self.used[slot] = true;
                effect
            }
            9 if self.bell && !self.offered && self.pearls >= 3 => {
                self.offered = true;
                self.pearls -= 3;
                self.life = (self.life + 3).min(10);
                self.charge = (self.charge + 1).min(2);
                (1, 3)
            }
            8 if self.bell && !self.invoked => {
                let Some(tool) = self.tool else {
                    return false;
                };
                self.invoked = true;
                let bonus = u8::from(self.rare);
                match tool {
                    Tool::Plate => (2 + bonus, 7),
                    Tool::Line => {
                        self.life = (self.life + 2 + bonus).min(10);
                        (2, 2)
                    }
                    Tool::Lantern => {
                        self.charge = 2;
                        (3 + bonus, 1)
                    }
                }
            }
            7 if self.bell && self.used == [true, true] && !self.linked => {
                self.linked = true;
                let [damage, guard, heal, charge, pearls] = self.link();
                self.life = (self.life + heal).min(10);
                self.charge = (self.charge + charge).min(2);
                self.pearls += pearls;
                (damage, guard)
            }
            2 if self.hazard && self.site == 0 => (1, 0),
            2 if self.exposed => (4, 0),
            3 if self.exposed => (0, 0),
            2 => (2, 0),
            3 => {
                self.charge = (self.charge + 1).min(2);
                (1, 4)
            }
            4 if self.charge >= 2 => {
                self.charge = 0;
                (6, 1)
            }
            _ => return false,
        };
        self.foe = self.foe.saturating_sub(strike);
        if self.foe > 0 {
            let mut hit = self.threat.saturating_sub(guard);
            if hit > 0 && self.tool == Some(Tool::Plate) && !self.triggered {
                hit = hit.saturating_sub(2 + u8::from(self.rare));
                self.triggered = true;
            }
            if hit > 0 && self.hazard && self.site == 1 {
                self.charge = 0;
            }
            self.life = self.life.saturating_sub(hit);
        }
        self.turns_left -= 1;
        self.turn += 1;
        self.update();
        true
    }
    pub fn advance(&mut self, m: u8) -> bool {
        if self.end().is_some() {
            return false;
        }
        if self.depth == 3 {
            return self.fight(m);
        }
        match m {
            0 => self.life = (self.life + 1).min(10),
            1 => {
                let mut loss = self.tide;
                if self.tool == Some(Tool::Line) && !self.triggered {
                    loss = loss.saturating_sub(2 + u8::from(self.rare));
                    self.triggered = true;
                }
                self.life = self.life.saturating_sub(loss);
                self.pearls += 2;
            }
            _ => return false,
        }
        self.depth += 1;
        self.turn += 1;
        self.update();
        true
    }
    pub fn options(&self) -> Vec<Value> {
        (0..=9).filter_map(|m|{
            let mut b=self.clone();
            b.advance(m).then(||json!({"id":m,"life":b.life,"pearls":b.pearls,"foe":b.foe,"charge":b.charge,"end":b.end()}))
        }).collect()
    }
}
#[test]
fn both_travelers_can_use_their_own_skill_once() {
    for role in 0..6 {
        let mut b = Board::new(741, 2, 1, [role, role]);
        assert!(!b.advance(5));
        for _ in 0..3 {
            assert!(b.advance(0));
        }
        b.life = 6;
        b.threat = 3;
        b.exposed = false;
        assert!(b.advance(5));
        assert_eq!(
            (b.max_foe - b.foe, b.life, b.charge, b.pearls),
            [
                (2, 5, 2, 0),
                (0, 9, 0, 0),
                (2, 6, 1, 0),
                (2, 4, 0, 3),
                (5, 3, 0, 0),
                (4, 6, 0, 0)
            ][role]
        );
        let before = b.clone();
        assert!(!b.advance(5));
        assert_eq!(b, before);
        assert!(b.advance(6));
    }
}
#[test]
fn cannot_strike_before_arena_or_spend_unearned_charge() {
    let mut b = Board::new(19, 2, 2, [0, 2]);
    assert!(!b.advance(2));
    for _ in 0..3 {
        assert!(b.advance(0));
    }
    assert!(!b.advance(4));
    for m in [3, 3, 4] {
        b.exposed = false;
        assert!(b.advance(m));
    }
    assert_eq!(b.foe, b.max_foe - 8);
    while b.end().is_none() {
        assert!(b.advance(3));
    }
    assert_eq!(b.end(), Some(End::Lost));
    assert!(!b.advance(4));
}
#[test]
fn four_maps_six_roles_and_all_guardians() {
    let mut total = 0;
    let mut rush = [0; 3];
    let mut defensive = [0; 3];
    let mut adaptive = [0; 3];
    fn solve(
        b: Board,
        seen: &mut std::collections::HashSet<(usize, u8, u8, u8, [bool; 2])>,
    ) -> bool {
        if let Some(end) = b.end() {
            return end == End::Won;
        }
        if !seen.insert((b.turn, b.life, b.foe, b.charge, b.used)) {
            return false;
        }
        for m in [4, if b.exposed { 2 } else { 3 }, 5, 6, 2] {
            let mut next = b.clone();
            if next.advance(m) && solve(next, seen) {
                return true;
            }
        }
        false
    }
    for seed in [741, 0, 19, 49283] {
        for level in 0..3 {
            for site in 0..3 {
                for a in 0..6 {
                    for b in a..6 {
                        let mut board = Board::new(seed, site, level, [a, b]);
                        let mut quick = board.clone();
                        for _ in 0..3 {
                            board.advance(0);
                            quick.advance(1);
                        }
                        assert!(
                            solve(board.clone(), &mut Default::default()),
                            "unsolvable seed={seed} level={level} site={site} roles={a},{b}"
                        );
                        let mut smart = board.clone();
                        while smart.end().is_none() {
                            let choice = if smart.exposed {
                                2
                            } else if smart.charge == 2 {
                                4
                            } else {
                                3
                            };
                            assert!(smart.advance(choice));
                        }
                        adaptive[level as usize] += usize::from(smart.end() == Some(End::Won));
                        while quick.end().is_none() {
                            assert!(quick.advance(2));
                        }
                        while board.end().is_none() {
                            assert!(board.advance(if board.charge == 2 { 4 } else { 3 }));
                        }
                        total += 1;
                        rush[level as usize] += usize::from(quick.end() == Some(End::Won));
                        defensive[level as usize] += usize::from(board.end() == Some(End::Won));
                    }
                }
            }
        }
    }
    println!("cave matrix {total} pairs rush {rush:?} guard {defensive:?} adaptive {adaptive:?}");
    assert_eq!(total, 756);
    assert!(rush[0] > rush[2] && defensive[2] > rush[2]);
    assert!(adaptive[2] > defensive[2]);
}
#[test]
fn three_forks_trade_safety_for_pearls() {
    let mut b = Board::new(741, 2, 2, [3, 4]);
    let mut other = b.clone();
    for _ in 0..3 {
        assert!(b.advance(0) && other.advance(1));
    }
    assert_eq!((b.life, b.pearls), (10, 0));
    assert!(other.life < 10 && other.pearls == 6);
    assert!(!b.advance(0));
}
