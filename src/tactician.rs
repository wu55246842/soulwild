//! Offline, bounded three-turn lookahead. Advice never mutates the world.
use super::*;

impl Board {
    fn outlook(&self) -> i32 {
        let stamina = i32::from(self.life);
        let strength = i32::from(self.foe);
        let pearls = i32::from(self.pearls);
        match self.end() {
            Some(End::Lost) => -10000 - strength,
            Some(End::Won) => 10000 + self.turns_left as i32 * 20 + stamina + pearls,
            _ => {
                let energy = [0, 10, 35][self.charge as usize];
                let link = if self.bell && self.used == [true, true] && !self.linked {
                    16
                } else {
                    0
                };
                energy + link + stamina * 3 + pearls - strength * 10
            }
        }
    }
    fn forecast(&self, depth: u8) -> (i32, Option<u8>) {
        if depth == 0 || self.end().is_some() {
            return (self.outlook(), None);
        }
        let mut best = (i32::MIN, None);
        for m in [2, 4, 7, 3, 8, 5, 6, 9] {
            let mut next = self.clone();
            if !next.advance(m) {
                continue;
            }
            let value = next.forecast(depth - 1).0;
            if value > best.0 {
                best = (value, Some(m));
            }
        }
        best
    }
    pub(super) fn advice(&self) -> Option<u8> {
        if self.depth < 3 || self.end().is_some() {
            return None;
        }
        self.forecast(3).1
    }
}
