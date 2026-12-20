use serde::{Deserialize, Serialize};
use std::{cmp::Reverse, collections::BinaryHeap};
pub const W: usize = 112;
pub const H: usize = 80;
pub const N: usize = W * H;
pub fn distance(a: usize, b: usize) -> usize {
    (a % W).abs_diff(b % W) + (a / W).abs_diff(b / W)
}
pub fn hash(mut n: u32) -> u32 {
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    n ^ (n >> 16)
}
fn noise(x: f64, y: f64, seed: u32) -> f64 {
    let sample = |a, b| hash(seed ^ (a + 193 * b)) as f64 / u32::MAX as f64;
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * t * t * (3. - 2. * t);
    let (i, j) = (x as u32, y as u32);
    lerp(
        lerp(sample(i, j), sample(i + 1, j), x.fract()),
        lerp(sample(i, j + 1), sample(i + 1, j + 1), x.fract()),
        y.fract(),
    )
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Site {
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub island: u8,
    pub pos: usize,
    pub kind: String,
    pub name: String,
    pub ready: u64,
    pub level: u32,
}
impl Site {
    pub fn english(&self) -> Option<&'static str> {
        let names = match self.kind.as_str() {
            "village" => ["Reedwind", "Pine Bay", "Cloud Cape", "Oakmarket", "Amber"],
            "tower" => [
                "Homeward Light",
                "Mistpine Light",
                "Aurora Light",
                "Tidesong Light",
                "Morningstar Light",
            ],
            "ruin" => [
                "Stone Bell",
                "Lost Garden",
                "Wind Temple",
                "Bone Arch",
                "Glass Altar",
            ],
            _ => return None,
        };
        names.get(self.island.checked_sub(1)? as usize).copied()
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Map {
    pub seed: u32,
    pub tiles: Vec<u8>,
    pub sites: Vec<Site>,
}

impl Map {
    pub fn named_goal(&self, prompt: &str) -> Option<&Site> {
        let lower = prompt.to_ascii_lowercase();
        for part in lower.split(['，', '。', ',', '；', ';', '.', '!', '！', '\n']) {
            if [
                "不要", "别去", "避开", "远离", "不去", "禁止", "never ", "don't ", "do not ",
                "avoid ", "skip ",
            ]
            .iter()
            .any(|word| part.contains(word))
            {
                continue;
            }
            let mut first = None;
            for site in &self.sites {
                let Some(name) = site.english() else { continue };
                let english = name.to_ascii_lowercase();
                let at = part.find(&site.name).or_else(|| {
                    part.match_indices(&english).find_map(|(n, _)| {
                        let boundary = |c: char| !c.is_ascii_alphanumeric();
                        (part[..n].chars().next_back().map_or(true, boundary)
                            && part[n + english.len()..]
                                .chars()
                                .next()
                                .map_or(true, boundary))
                        .then_some(n)
                    })
                });
                if let Some(n) = at {
                    if first.map_or(true, |(k, _)| n < k) {
                        first = Some((n, site))
                    }
                }
            }
            if let Some((_, site)) = first {
                return Some(site);
            }
        }
        None
    }
    pub fn generate(seed: u32) -> Self {
        let islands = [
            (55., 39., 23., 21.),
            (22., 23., 17., 15.),
            (90., 20., 16., 14.),
            (24., 60., 19., 13.),
            (83., 61., 19., 14.),
        ];
        let mut tiles = vec![0; N];
        for (p, t) in tiles.iter_mut().enumerate() {
            let (x, y) = ((p % W) as f64, (p / W) as f64);
            // Keep a navigable channel where two noisy coastlines would otherwise meet.
            let mut distances = islands.map(|(a, b, _, _)| (x - a).hypot(y - b));
            distances.sort_by(f64::total_cmp);
            if distances[1] - distances[0] < 1.6 {
                *t = 0;
                continue;
            }
            let d = islands
                .iter()
                .map(|&(a, b, w, h)| ((x - a) / w).powi(2) + ((y - b) / h).powi(2))
                .fold(100., f64::min);
            let height = 1. - d
                + 0.84 * (noise(x / 7., y / 7., seed) - 0.5)
                + 0.3 * (noise(x / 3., y / 3., seed ^ 81) - 0.5);
            let grove = noise(x / 6., y / 6., seed ^ 137);
            *t = if height < -0.22 {
                0
            } else if height < 0. {
                1
            } else if height < 0.12 {
                2
            } else if height > 0.67 && grove < 0.28 {
                5
            } else if grove > 0.54 {
                4
            } else {
                3
            };
        }
        let mut sites = vec![];
        let mut place = |x: usize, y: usize, kind: &str, name: &str| {
            let p = x + y * W;
            if tiles[p] < 2 {
                tiles[p] = 3;
            }
            sites.push(Site {
                id: p as u32 + 1,
                island: (sites.len() / 3 + 1) as u8,
                pos: p,
                kind: kind.into(),
                name: name.into(),
                ready: 0,
                level: 0,
            });
        };
        for (i, &(a, b, _, _)) in islands.iter().enumerate() {
            let (x, y) = (a as usize, b as usize);
            place(
                x,
                y,
                "village",
                ["苇风镇", "松针湾", "云岬港", "橡木集", "琥珀村"][i],
            );
            place(
                x + 6,
                y - 5,
                "tower",
                ["归帆灯塔", "雾杉灯塔", "极光灯塔", "潮歌灯塔", "晨星灯塔"][i],
            );
            place(
                x - 6,
                y + 4,
                "ruin",
                ["石钟遗迹", "失落花园", "风蚀神殿", "白骨拱门", "琉璃祭坛"][i],
            );
        }
        for (i, kind) in ["food", "wood", "ore", "wolf", "fish", "herb"]
            .iter()
            .enumerate()
        {
            for j in 0..if i == 3 { 12 } else { 24 } {
                let start = hash(seed ^ (i * 257 + j) as u32) as usize % N;
                let candidate = (0..N).map(|k| (start + k * 37) % N).find(|&p| {
                    let t = tiles[p];
                    let suitable = match i {
                        1 => t == 4,
                        2 => t == 5 || t == 3,
                        4 => t == 2,
                        _ => t >= 3,
                    };
                    suitable && sites.iter().all(|s| distance(s.pos, p) > 3)
                });
                if let Some(pos) = candidate {
                    let island = sites
                        .iter()
                        .filter(|s| s.kind == "village")
                        .min_by_key(|s| distance(pos, s.pos))
                        .unwrap()
                        .island;
                    sites.push(Site {
                        id: pos as u32 + 1,
                        island,
                        pos,
                        kind: kind.to_string(),
                        name: ["浆果丛", "杉林", "铜矿脉", "荒原狼", "浅滩鱼群", "月光草"][i]
                            .into(),
                        ready: 0,
                        level: 0,
                    });
                }
            }
        }
        Self { seed, tiles, sites }
    }
    pub fn landmark(&self, island: u8, kind: &str) -> &Site {
        self.sites
            .iter()
            .find(|s| s.island == island && s.kind == kind)
            .expect("validated landmark")
    }
    // Crossing open water uses a slower folding boat. Paths are stored in reverse pop order.
    pub fn path(&self, start: usize, goal: usize) -> Vec<usize> {
        let mut dist = vec![usize::MAX; N];
        let mut prev = vec![start; N];
        let mut q = BinaryHeap::new();
        dist[start] = 0;
        q.push(Reverse((0, 0, start)));
        while let Some(Reverse((_, cost, p))) = q.pop() {
            if p == goal {
                break;
            }
            if cost != dist[p] {
                continue;
            }
            for n in [p.wrapping_sub(1), p + 1, p.wrapping_sub(W), p + W] {
                if n >= N || distance(p, n) != 1 {
                    continue;
                }
                let new = cost + if self.tiles[n] < 2 { 2 } else { 1 };
                if new < dist[n] {
                    prev[n] = p;
                    dist[n] = new;
                    q.push(Reverse((new + distance(n, goal), new, n)));
                }
            }
        }
        let mut route = vec![];
        let mut p = goal;
        while p != start {
            route.push(p);
            p = prev[p];
        }
        route
    }
}
