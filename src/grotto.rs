//! Optional tide-cave expeditions. The three chart fragments point to distinct
//! ruins on the current world's map, one new destination per chapter.
use crate::{
    sim::Game,
    voyage::Voyage,
    world::{distance, hash},
};
use serde_json::{json, Value};

fn island(seed: u32, site: usize) -> usize {
    let h = hash(seed ^ 0x975aba);
    (h as usize % 5 + site * (1 + ((h >> 12) % 4) as usize)) % 5
}
fn chapter(site: usize) -> u8 {
    1 + 8 * site as u8
}
impl Voyage {
    pub fn grotto_info(&self, g: &Game) -> Option<Value> {
        self.callings.as_ref()?;
        self.harbors.as_ref()?;
        let sites = [0, 1, 2].map(|i| {
            let k = island(g.map.seed, i);
            let pos = g.map.landmark(k as u8 + 1, "ruin").pos;
            let home = g.map.landmark(k as u8 + 1, "village").pos;
            json!({"id":i,"island":k,"pos":pos,"distance":distance(pos,home),
                "chapter":chapter(i),"open":self.event>=chapter(i)})
        });
        Some(json!({"sites":sites}))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chart_uses_three_real_islands() {
        for seed in [0, 741, 19, 49283, u32::MAX] {
            let mut ids = [0, 1, 2].map(|k| island(seed, k));
            ids.sort();
            assert!(ids[0] < ids[1] && ids[1] < ids[2] && ids[2] < 5);
        }
    }
}
