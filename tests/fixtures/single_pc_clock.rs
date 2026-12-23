// Included only in a temporary test copy, inside society::tests.
#[test]
fn virtual_day_rehearsal() {
    use std::path::Path;
    let path = Path::new("check.slot1.json");
    assert!(!path.exists());
    let mut g = crate::server::full_campaign(741, 1);
    g.speed = 0;
    assert!(order(&mut g, Order::Expand { tick: 0, active: true }));
    let mut time_ms = 0u64;
    let mut carry = 0;
    let mut n = 0;
    let mut reloads = 0;
    let mut samples = vec![];
    let mut last = (0, 0, 0);
    let mut active_peak = 0;
    let mut subscribed = false;
    let mut by_speed = [0u64; 9];
    while time_ms < 86_400_000 {
        let speed = if n < 3 { 8 } else { [1, 3, 8, 1][n % 4] };
        let delta = (if n < 3 { 60_000 } else { 300_000 }).min(86_400_000 - time_ms);
        time_ms += delta;
        carry += delta;
        let pulses = carry / 420;
        carry %= 420;
        by_speed[speed as usize] += pulses * u64::from(speed);
        g.speed = speed;
        for _ in 0..pulses {
            for _ in 0..speed {
                g.step();
            }
        }
        assert_eq!(g.tick, by_speed.iter().sum::<u64>());
        g.speed = 0;
        let v = g.voyage.as_mut().unwrap();
        if v.event == 25 && !subscribed {
            assert!(v.subscribe(g.tick, g.tick / DAY, 0, 1));
            subscribed = true;
        }
        let counters = (v.history.len(), v.jobs, data(&g).delivered);
        assert!(counters.0 >= last.0 && counters.1 >= last.1 && counters.2 >= last.2);
        last = counters;
        let active = census(&g).living_count();
        active_peak = active_peak.max(active);
        storage::save(path, &g, true).unwrap();
        if n % 12 == 11 || time_ms == 86_400_000 {
            let loaded = storage::read(path).unwrap();
            assert!(serde_json::to_vec(&g).unwrap() == serde_json::to_vec(&loaded).unwrap());
            let fallback = storage::read(&storage::backup(path, 1)).unwrap();
            let second = storage::read(&storage::backup(path, 2)).unwrap();
            assert!(second.tick < fallback.tick && fallback.tick < g.tick);
            let mut control = g.clone();
            let mut check = loaded.clone();
            for _ in 0..120 {
                control.step();
                check.step();
            }
            assert!(serde_json::to_vec(&control).unwrap() == serde_json::to_vec(&check).unwrap());
            g = loaded;
            reloads += 1;
            samples.push(serde_json::json!({
                "seconds": time_ms/1000, "tick": g.tick, "active": active,
                "delivered": last.2, "jobs": last.1, "bytes": path.metadata().unwrap().len()
            }));
            println!("CHECKPOINT {} {}", time_ms, g.tick);
        }
        n += 1;
    }
    assert!(subscribed && last.0 == 24 && last.2 > 0 && census(&g).living_count() >= 500);
    assert!(g.voyage.as_ref().unwrap().guild.as_ref().unwrap().funding[1] >= 240);
    std::fs::write("clock.json", serde_json::to_vec(&serde_json::json!({
        "simulatedSeconds":time_ms/1000, "intervalMs":420, "saves":n, "reloads":reloads,
        "tick":g.tick, "stepsBySpeed":by_speed, "peakResidents":active_peak, "samples":samples
    })).unwrap()).unwrap();
}
