//! Calendar derived entirely from the simulation clock. No wall clock or save state.
use crate::world::hash;
use serde::Serialize;

pub const DAYS: u64 = 2;
pub const DAY: u64 = 360;
pub const SPAN: u64 = DAY * DAYS;
const WINDOW: u64 = 90;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Season {
    pub index: u8,
    pub berries: u32,
    pub fish: u32,
    pub herbs: u32,
    // Local production in Reedwind, before consumption and harbor landings.
    pub grain: u32,
    pub storm_percent: u32,
}

pub const YEAR: [Season; 4] = [
    Season {
        index: 0,
        berries: 4,
        fish: 3,
        herbs: 2,
        grain: 5,
        storm_percent: 20,
    },
    Season {
        index: 1,
        berries: 3,
        fish: 4,
        herbs: 2,
        grain: 5,
        storm_percent: 40,
    },
    Season {
        index: 2,
        berries: 6,
        fish: 3,
        herbs: 3,
        grain: 7,
        storm_percent: 10,
    },
    Season {
        index: 3,
        berries: 2,
        fish: 2,
        herbs: 1,
        grain: 3,
        storm_percent: 30,
    },
];

pub fn at(t: u64) -> Season {
    YEAR[((t / SPAN) % 4) as usize]
}

// Keep the old spring windows. Forecast and actual crossings share the same roll.
pub fn storm(seed: u32, t: u64) -> bool {
    let roll = hash(seed ^ (t / WINDOW) as u32) % 10;
    (roll % 5 * 2 + roll / 5) * 10 < at(t).storm_percent
}

pub fn almanac(seed: u32, t: u64, scripted: bool) -> serde_json::Value {
    let next = t + WINDOW - t % WINDOW;
    serde_json::json!({
        "index":at(t).index, "year":1+t/(4*SPAN), "day":1+(t%SPAN)/DAY, "days":DAYS,
        "change":t+SPAN-t%SPAN, "cycle":YEAR, "scripted":scripted,
        "outlook":(0..4).map(|i| {
            let tick=next+i*WINDOW;
            serde_json::json!({"tick":tick,"index":at(tick).index,"storm":storm(seed,tick)})
        }).collect::<Vec<_>>()
    })
}

#[cfg(test)]
#[path = "../tests/internal/climate.rs"]
mod tests;
