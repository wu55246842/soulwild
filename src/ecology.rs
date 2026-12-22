//! Local wild stocks drive the time until a harvested patch can be used again.
//! Harvest amounts still follow the almanac. No inventory is minted overnight.
use super::*;
use crate::{
    climate::{at, DAY},
    world::hash,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Habitat {
    // Berries, timber, herbs, coastal fish and wolves. Percent of carrying capacity.
    stock: [u8; 5],
    takes: [u32; 5],
    #[serde(default)]
    disturbance: Option<Disturbance>,
    protected_until: u64,
    pub(super) refuges: u32,
    events: u32,
    spared: u32,
    deer: u8,
    otters: u8,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Disturbance {
    kind: usize,
    day: u64,
    loss: u8,
}
impl Default for Habitat {
    fn default() -> Self {
        Self {
            stock: [84, 87, 80, 78, 60],
            takes: [0; 5],
            disturbance: None,
            protected_until: 0,
            refuges: 0,
            events: 0,
            spared: 0,
            deer: 7,
            otters: 5,
        }
    }
}
const IMPACT: [[u8; 5]; 4] = [
    [14, 5, 18, 0, 0],  // flash flood
    [12, 24, 12, 0, 8], // wildfire
    [0, 4, 0, 26, 0],   // red tide
    [15, 8, 16, 8, 5],  // frost
];
impl Habitat {
    pub(super) fn valid(&self, t: u64) -> bool {
        self.stock.iter().all(|&n| n <= 100)
            && self.deer <= 16
            && self.otters <= 12
            && self.protected_until <= t + DAY * 2
            && u64::from(self.events) <= t / DAY
            && self.spared <= self.events
            && self.disturbance.map_or(self.events == 0, |e| {
                e.kind < 4
                    && e.day > 0
                    && e.day <= t / DAY
                    && self.events > 0
                    && e.loss <= IMPACT[e.kind].iter().sum::<u8>()
            })
    }
    // 1 = flood debris, 2 = herb damage, 0 = no qualifying incident.
    pub(super) fn aftermath(&self,t:u64)->u8{
        match self.disturbance.filter(|d| d.loss>0 && (t/DAY).saturating_sub(d.day)<6){
            Some(d) if d.kind==0=>1,
            Some(d) if matches!(d.kind,1|3)=>2,
            _=>0,
        }
    }
    pub(super) fn replant(&mut self,n:usize)->u32{
        let gain=[12,18,20,10,6][n].min(100-self.stock[n]);
        self.stock[n]+=gain;
        u32::from(gain)
    }
    pub(super) fn restore(&mut self,kind:usize,t:u64)->u32{
        if kind==5 {
            if self.stock.iter().all(|&v|v>=60) || self.protected_until>t {return 0}
            self.protected_until=t+DAY;
            return 1;
        }
        let index=[0,1,2,3,4][kind];
        let value=&mut self.stock[index];
        if *value >= [80,75,70,85,55][kind] {return 0}
        let gain=[12,18,20,10,6][kind];
        *value+=gain;
        u32::from(gain)
    }
    fn protect(&mut self, t: u64) -> bool {
        if self.protected_until > t {
            return false;
        }
        self.protected_until = t + 2 * DAY;
        self.refuges = self.refuges.saturating_add(1);
        true
    }
    fn hit(&mut self, kind: usize, t: u64) {
        let safe = self.protected_until >= t;
        let mut loss = 0;
        for (n, &impact) in IMPACT[kind].iter().enumerate() {
            let amount = self.stock[n].min(if safe { impact / 3 } else { impact });
            self.stock[n] -= amount;
            loss += amount;
        }
        self.disturbance = Some(Disturbance {
            kind,
            day: t / DAY,
            loss,
        });
        self.events = self.events.saturating_add(1);
        self.spared = self.spared.saturating_add(u32::from(safe));
    }
    fn grow(&mut self, t: u64) {
        let season = at(t).index as usize;
        let boost = if self.protected_until >= t { 10 } else { 0 };
        // Deer browse berry patches. Wolves limit browsing and recover with prey.
        let growth: [u8; 5] = [
            [14, 10, 16, 6][season],
            [9, 10, 7, 4][season],
            [15, 12, 13, 6][season],
            [12, 17, 10, 7][season],
            3 + self.deer / 3,
        ];
        for (n, s) in self.stock.iter_mut().enumerate() {
            let grazing = match n {
                0 => self.deer / 4,
                3 => self.otters / 3,
                _ => 0,
            };
            *s = (*s + growth[n] + boost).saturating_sub(grazing).min(100);
        }
        let adjust = |count: u8, target: u8| {
            if count < target {
                count + 1
            } else if count > target {
                count - 1
            } else {
                count
            }
        };
        self.deer = adjust(
            self.deer,
            (2 + self.stock[0] / 7).saturating_sub(self.stock[4] / 16),
        );
        self.otters = adjust(self.otters, self.stock[3] / 9);
    }
    pub(crate) fn harvest(biomes: &mut [Self; 5], s: &mut Site, t: u64) {
        let n = match s.kind.as_str() {
            "food" => 0,
            "wood" => 1,
            "herb" => 2,
            "fish" => 3,
            "wolf" => 4,
            _ => return,
        };
        let h = &mut biomes[usize::from(s.island - 1)];
        let safe = h.protected_until > t;
        let pressure = [3, 4, 3, 4, 9][n];
        let stock = &mut h.stock[n];
        *stock = stock.saturating_sub(if safe { pressure / 2 } else { pressure });
        h.takes[n] = h.takes[n].saturating_add(1);
        let delay = if *stock < 15 {
            180
        } else if *stock < 40 {
            65
        } else {
            0
        };
        s.ready += delay + if safe { 90 } else { 0 };
    }
}
pub(super) fn forecast(seed:u32,t:u64,storm:bool)->Option<(usize,usize)>{
    let roll=hash(seed ^ (t/DAY) as u32 ^ 0x51ca_b7ad);
    if roll%100 >= if storm {44} else {24} {return None}
    let kind=match at(t).index{0=>0,1 if !storm=>1,3=>3,_=>2};
    Some(((roll/100%5)as usize,kind))
}
impl Habitat {
    pub(super) fn today(&self,t:u64)->Option<(usize,bool)>{
        self.disturbance.filter(|d|d.day==t/DAY).map(|d|(d.kind,self.protected_until>=t))
    }
}
impl Living {
    pub(super) fn habitat_dawn(&mut self, t: u64, seed: u32, storm: bool) {
        for h in &mut self.habitats {
            h.grow(t);
        }
        // At most one affected island per dawn. Same save, same storm and same seed replay identically.
        if let Some((k,kind))=forecast(seed,t,storm){self.habitats[k].hit(kind,t);}
    }
}
impl Voyage {
    pub(crate) fn wild_harvest(&mut self, s: &mut Site, t: u64) {
        if let Some(l) = self.living.as_mut() {
            Habitat::harvest(&mut l.habitats, s, t);
        }
    }
    pub(super) fn sanctuary(&mut self, k: usize, t: u64) -> bool {
        let Some(l) = self.living.as_mut() else {
            return false;
        };
        if k >= 5 || self.ledger.gold < 3 || !l.habitats[k].protect(t) {
            return false;
        }
        self.ledger.gold -= 3;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{calling::Calling, storage};
    fn world() -> Game {
        let mut g = Game::new(741);
        g.schema = storage::LATEST;
        g.speed = 0;
        let mut v = Voyage::new("wild".into(), true, 1);
        v.callings = Some([0, 1, 2].map(Calling::new));
        v.harbors = Some(Default::default());
        v.start_living(&g);
        v.start_villages(&g);
        v.start_society(&g);
        g.voyage = Some(v);
        g
    }
    #[test]
    fn all_disturbances_and_recovery() {
        for kind in 0..4 {
            let mut normal = Habitat::default();
            let mut protected = normal.clone();
            assert!(protected.protect(0));
            normal.hit(kind, DAY);
            assert_eq!(normal.aftermath(6*DAY),[1,2,0,2][kind]);
            assert_eq!(normal.aftermath(7*DAY),0);
            protected.hit(kind, DAY);
            assert!(normal.disturbance.unwrap().loss > protected.disturbance.unwrap().loss);
            assert_eq!(protected.spared, 1);
            normal.stock = [0; 5];
            for d in 2..50 {
                normal.grow(d * DAY);
                assert!(normal.valid(d * DAY));
            }
            assert!(normal.stock.iter().all(|&x| x > 60));
            assert!(normal.deer > 0 && normal.otters > 0);
        }
    }
    #[test]
    fn refuge_is_atomic_and_expires() {
        let mut g = world();
        let mut v = g.voyage.take().unwrap();
        v.ledger.gold = 3;
        let buy =
            |v: &mut Voyage, g: &mut Game, tick| v.enterprise(g, Order::Protect { port: 0, tick });
        assert!(!buy(&mut v, &mut g, 1));
        assert!(buy(&mut v, &mut g, 0));
        v.ledger.gold = 3;
        assert!(!buy(&mut v, &mut g, 0));
        assert_eq!(v.ledger.gold, 3);
        let mut s = g
            .map
            .sites
            .iter()
            .find(|s| s.kind == "fish")
            .unwrap()
            .clone();
        s.island = 1;
        s.ready = 100;
        v.wild_harvest(&mut s, 1);
        assert_eq!(s.ready, 190);
        for _ in 0..30 {
            v.wild_harvest(&mut s, 721);
        }
        assert!(s.ready > 190);
        g.tick = 720;
        assert!(buy(&mut v, &mut g, 720));
        g.tick = 1440;
        assert!(!buy(&mut v, &mut g, 1440));
    }
    #[test]
    fn wild_world_replays() {
        let mut g = world();
        for _ in 0..3600 {
            g.step();
        }
        let mut other = storage::decode(&serde_json::to_vec(&g).unwrap()).unwrap();
        for _ in 0..720 {
            g.step();
            other.step();
        }
        let habitats = |g: &Game| {
            serde_json::json!(g.voyage.as_ref().unwrap().living.as_ref().unwrap().habitats)
        };
        assert_eq!(habitats(&g), habitats(&other));
        let areas = &g.voyage.as_ref().unwrap().living.as_ref().unwrap().habitats;
        let takes = areas.iter().flat_map(|h| h.takes).sum::<u32>();
        let events = areas.iter().map(|h| h.events).sum::<u32>();
        println!("12 days: {takes} wild actions, {events} disturbances");
        assert!(takes > 0 && events > 0);
        let mut bad = serde_json::json!(g);
        bad["voyage"]["living"]["habitats"][0]["stock"][3] = 101.into();
        assert!(storage::decode(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
}
