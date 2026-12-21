//! Deterministic log replay. Each turn has one fixed tide, including after reload.
use super::*;
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub(super) struct Board {
    pub foe: u8,
    pub max_foe: u8,
    pub charge: u8,
    pub threat: u8,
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
    pub phase: u32,
}
impl Board {
    pub fn new(seed: u32, site: usize, level: u8, roles: [usize; 2]) -> Self {
        let max_foe = 7 + site as u8 * 3 + level * 2;
        let limit = 12 - level as usize;
        let mut b = Self {
            foe: max_foe,
            max_foe,
            charge: 0,
            threat: 0,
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
            phase: hash(seed ^ ((site + 7) as u32)),
        };
        b.update();
        b
    }
    fn update(&mut self) {
        // Each construct has a different pulse. Later phases hit harder.
        let cycles = [[0, 2, 1, 3], [1, 3, 0, 3], [3, 0, 2, 4]];
        let idx = (self.turn + self.phase as usize % 4) % 4;
        self.threat = cycles[self.site][idx]
            + u8::from(
                self.site == 2 && self.foe <= self.max_foe / 2 && cycles[self.site][idx] > 0,
            );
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
    fn fight(&mut self, m: u8) -> bool {
        let (strike, guard) = match m {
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
            self.life = self.life.saturating_sub(self.threat.saturating_sub(guard));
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
                self.life = self.life.saturating_sub(self.tide);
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
        (0..=4).filter_map(|m|{
            let mut b=self.clone();
            b.advance(m).then(||json!({"id":m,"life":b.life,"pearls":b.pearls,"foe":b.foe,"charge":b.charge,"end":b.end()}))
        }).collect()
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
