//! Save validation and fault recovery. Never replace a good backup with a broken primary.
use crate::{sim::Game, world::*};
use serde_json::json;
pub const LATEST: u32 = 51;
use std::{
    collections::HashSet,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Invalid or incompatible world")
}
pub fn decode(bytes: &[u8]) -> io::Result<Game> {
    if bytes.len() > 8_000_000 {
        return Err(invalid());
    }
    let mut g: Game = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    let m = &mut g.map;
    if g.schema > LATEST
        || g.tick > u64::MAX - 1_000_000
        || ![0, 1, 3, 8].contains(&g.speed)
        || g.agents.len() != 3
        || m.tiles.len() != N
        || m.tiles.iter().any(|&v| v > 5)
        || m.sites.len() < 15
        || m.sites.len() > N
    {
        return Err(invalid());
    }
    if g.schema == 0 {
        for (i, a) in g.agents.iter_mut().enumerate() {
            a.id = i as u32 + 1;
        }
        for i in 0..m.sites.len() {
            let p = m.sites[i].pos;
            if p >= N {
                return Err(invalid());
            }
            let n = if i < 15 {
                i / 3
            } else {
                (0..5)
                    .min_by_key(|n| distance(m.sites[n * 3].pos, p))
                    .unwrap()
            };
            m.sites[i].id = p as u32 + 1;
            m.sites[i].island = n as u8 + 1;
        }
        g.schema = 1;
    }
    // Only materialize the three navigation records on this second pass.
    // serde skips the rest of the document without building a second census.
    #[derive(serde::Deserialize)]
    struct Routes{
        #[serde(default, deserialize_with="present")]
        route_refs:Option<serde_json::Value>,
    }
    fn present<'de,D:serde::Deserializer<'de>>(d:D)->Result<Option<serde_json::Value>,D::Error>{
        serde::Deserialize::deserialize(d).map(Some)
    }
    if let Some(refs) = serde_json::from_slice::<Routes>(bytes).map_err(|_|invalid())?.route_refs {
        let refs = refs
            .as_array()
            .filter(|x| x.len() == 3)
            .ok_or_else(invalid)?;
        for a in &mut g.agents {
            let item = refs.iter().find(|r| r["id"] == a.id).ok_or_else(invalid)?;
            let resolve =
                |v: &serde_json::Value| m.sites.iter().position(|s| *v == s.id).ok_or_else(invalid);
            a.dest = if item["dest"].is_null() {
                None
            } else {
                Some(resolve(&item["dest"])?)
            };
            a.visited = item["visited"]
                .as_array()
                .ok_or_else(invalid)?
                .iter()
                .map(resolve)
                .collect::<io::Result<Vec<_>>>()?;
        }
    }
    let mut ids = HashSet::new();
    if m.sites.iter().any(|s| {
        s.pos >= N
            || s.id != s.pos as u32 + 1
            || !ids.insert(s.id)
            || !(1..=5).contains(&s.island)
            || ![
                "village", "ruin", "tower", "ore", "wood", "fish", "food", "wolf", "herb",
            ]
            .contains(&s.kind.as_str())
            || s.level > 100_000_000
            || s.kind == "village" && s.ready > g.tick
    }) {
        return Err(invalid());
    }
    for n in 1..=5 {
        for k in ["village", "tower", "ruin"] {
            if m.sites
                .iter()
                .filter(|s| s.island == n && s.kind == k)
                .count()
                != 1
            {
                return Err(invalid());
            }
        }
    }
    g.agents.sort_by_key(|a| a.id);
    for (i, a) in g.agents.iter().enumerate() {
        if a.id != i as u32 + 1
            || !a.feelings.valid(g.tick)
            || !a.persona.valid()
            || a.pos >= N
            || a.path.len() > N
            || a.dest.iter().chain(&a.visited).any(|&v| v >= m.sites.len())
            || a.history.iter().chain(&a.path).any(|&p| p >= N)
            || !(1..=100).contains(&a.hp)
            || !(0..=100).contains(&a.energy)
            || a.log.len() > 40
            || a.history.len() > 90
            || a.revision > u64::MAX - 10000
            || a.decisions > u64::MAX - 10000
            || [
                a.bag.food,
                a.bag.wood,
                a.bag.ore,
                a.bag.herb,
                a.bag.relic,
                a.bag.hunts,
                a.bag.renown,
                a.bag.gold,
            ]
            .iter()
            .any(|&x| x > 100_000_000)
        {
            return Err(invalid());
        }
        let mut last = a.pos;
        for &p in a.path.iter().rev() {
            if distance(last, p) != 1 {
                return Err(invalid());
            }
            last = p
        }
        if a.dest.is_some_and(|id| last != m.sites[id].pos)
            || (a.dest.is_none() && !a.path.is_empty())
        {
            return Err(invalid());
        }
    }
    if g.schema==21 {
        if let Some(v)=&mut g.voyage {v.migrate_era(g.map.seed);}
    }
    if g.voyage.as_ref().is_some_and(|v| !v.valid(&g)) {
        return Err(invalid());
    }
    if g.voyage.is_some() {
        g.schema = LATEST;
    }
    Ok(g)
}
pub fn read(path: &Path) -> io::Result<Game> {
    decode(&fs::read(path)?)
}
pub fn stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}
pub fn preserve(path: &Path) -> io::Result<()> {
    archive(path, path)
}
fn archive(path: &Path, base: &Path) -> io::Result<()> {
    let mut src = fs::File::open(path)?;
    let mut out = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(base.with_extension(format!("preserved-{}", stamp())))?;
    io::copy(&mut src, &mut out)?;
    out.sync_all()
}
pub fn newer(path: &Path) -> bool {
    fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|v| v["schema"].as_u64())
        .is_some_and(|n| n > u64::from(LATEST))
}
pub fn recover(path: &Path) -> io::Result<Game> {
    if let Ok(g) = read(path) {
        return Ok(g);
    }
    let original = fs::read(path)?;
    if serde_json::from_slice::<serde_json::Value>(&original)
        .ok()
        .and_then(|v| v["schema"].as_u64())
        .is_some_and(|n| n > u64::from(LATEST))
    {
        return Err(invalid());
    }
    for level in 1..=2 {
        if let Ok(g) = read(&backup(path, level)) {
            preserve(path)?;
            return Ok(g);
        }
    }
    Err(invalid())
}
pub fn slot(base: &Path, id: u8) -> PathBuf {
    if id == 0 {
        base.to_owned()
    } else {
        base.with_extension(format!("slot{id}.json"))
    }
}
pub fn backup(p: &Path, level: u8) -> PathBuf {
    p.with_extension(format!("bak{level}"))
}
fn pending(p: &Path) -> PathBuf {
    p.with_file_name(format!(
        "{}.pending",
        p.file_name().unwrap().to_string_lossy()
    ))
}
fn regular(p: &Path) -> io::Result<bool> {
    let meta = match fs::symlink_metadata(p) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        m => m?,
    };
    #[cfg(windows)]
    if std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x400 != 0 {
        return Err(invalid());
    }
    if !meta.is_file() {
        return Err(invalid());
    }
    Ok(true)
}
// The token only detects stale selections. Revalidate both files under the state lock.
pub fn candidate(p: &Path) -> io::Result<(Game, String)> {
    use std::hash::{Hash, Hasher};
    let tmp = pending(p);
    if !regular(&tmp)? || fs::metadata(&tmp)?.len() > 8_000_000 {
        return Err(invalid());
    }
    let bytes = fs::read(tmp)?;
    let g = decode(&bytes)?;
    let v = g.voyage.as_ref().ok_or_else(invalid)?;
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hash);
    for path in [p.to_owned(), backup(p, 1), backup(p, 2)] {
        if !regular(&path)? {
            continue;
        }
        path.hash(&mut hash);
        let primary = fs::read(&path)?;
        primary.hash(&mut hash);
        if primary == bytes || newer(&path) {
            return Err(invalid());
        }
        if let Ok(old) = decode(&primary) {
            if old.tick > g.tick
                || old.map.seed != g.map.seed
                || old.voyage.as_ref().map(|a| &a.id) != Some(&v.id)
            {
                return Err(invalid());
            }
            break;
        }
    }
    Ok((g, format!("{:016x}", hash.finish())))
}
pub(crate) fn atomic(p: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = pending(p);
    if regular(&tmp)? {
        // Keep even a partial write. A failed archive must leave the original in place.
        archive(&tmp, p)?;
        fs::remove_file(&tmp)?;
    }
    let mut out = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    out.write_all(bytes)?;
    out.sync_all()?;
    drop(out);
    replace_with_retry(|| fs::rename(&tmp, p))
}
fn replace_with_retry(mut replace: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    for delay in [5, 10, 20, 40, 80, 160] {
        match replace() {
            Err(e) if matches!(e.raw_os_error(), Some(5 | 32 | 33)) => {
                std::thread::sleep(std::time::Duration::from_millis(delay));
            }
            r => return r,
        }
    }
    replace()
}
fn encode(g: &Game) -> io::Result<Vec<u8>> {
    #[derive(serde::Serialize)]
    struct Document<'a>{
        #[serde(flatten)]
        game:&'a Game,
        route_refs:Vec<serde_json::Value>,
    }
    let mut upgraded;
    let game=if g.voyage.is_some() && g.schema<LATEST {
        upgraded=g.clone();
        upgraded.schema=LATEST;
        &upgraded
    }else{g};
    let id = |i| g.map.sites.get(i).map(|s: &Site| s.id).ok_or_else(invalid);
    let refs=g.agents.iter().map(|a|Ok(json!({"id":a.id,"dest":a.dest.map(id).transpose()?,"visited":a.visited.iter().copied().map(id).collect::<io::Result<Vec<_>>>()?}))).collect::<io::Result<Vec<_>>>()?;
    Ok(serde_json::to_vec(&Document{game,route_refs:refs})?)
}
pub fn save(path: &Path, g: &Game, rotate: bool) -> io::Result<()> {
    save_with(path, g, rotate, atomic)
}
// Rotating three generations rereads every file. Reuse a successful full decode
// only for identical bytes. Files are still read on every rotation. New saves,
// recovery and direct loads always pass through the full validator.
#[derive(Default)]
struct Verified {
    recent: std::collections::VecDeque<Vec<u8>>,
}
impl Verified {
    fn contains(&self, data: &[u8]) -> bool {
        self.recent.iter().any(|v| v == data)
    }
    fn remember(&mut self, bytes: Vec<u8>) {
        if bytes.capacity() > 2 * 1024 * 1024 || self.contains(&bytes) {
            return;
        }
        if self.recent.len() >= 3 {
            self.recent.pop_front();
        }
        self.recent.push_back(bytes);
    }
}
static VERIFIED: std::sync::Mutex<Verified> = std::sync::Mutex::new(Verified {
    recent: std::collections::VecDeque::new(),
});
fn previous_valid(data: &[u8]) -> bool {
    if VERIFIED.lock().is_ok_and(|v| v.contains(data)) {
        return true;
    }
    decode(data).is_ok()
}
fn write_verified(
    path: &Path, bytes: Vec<u8>, commit: &mut impl FnMut(&Path, &[u8]) -> io::Result<()>,
) -> io::Result<()> {
    commit(path, &bytes)?;
    if let Ok(mut recent) = VERIFIED.lock() {
        recent.remember(bytes);
    }
    Ok(())
}
fn save_with(
    path: &Path, g: &Game, rotate: bool,
    mut commit: impl FnMut(&Path, &[u8]) -> io::Result<()>,
) -> io::Result<()> {
    let bytes = encode(g)?;
    decode(&bytes)?;
    if rotate && regular(path)? {
        let old = fs::read(path)?;
        let valid_old=previous_valid(&old);
        if !valid_old && newer(path) {
            return Err(invalid());
        }
        if valid_old && old != bytes {
            let prev = backup(path, 1);
            if regular(&prev)? {
                let v = fs::read(&prev)?;
                // If the prior attempt stopped just before committing the primary,
                // bak1 already contains the current primary. Rotating it again
                // would destroy the last distinct fallback in bak2.
                if old == v {
                    return write_verified(path, bytes, &mut commit);
                }
                if previous_valid(&v) {
                    let last = backup(path, 2);
                    // Preserve incompatible backups before reusing their slots.
                    // Abort on I/O errors so unreadable history isn't silently overwritten.
                    if regular(&last)? {
                        let raw = fs::read(&last)?;
                        if !previous_valid(&raw) {
                            preserve(&last)?;
                        }
                    }
                    commit(&last, &v)?;
                } else {
                    preserve(&prev)?;
                }
            }
            commit(&prev, &old)?;
        }
    }
    write_verified(path, bytes, &mut commit)
}
pub fn summary(base: &Path) -> serde_json::Value {
    json!((0..=3).map(|id|{
        let p=slot(base,id);
        let details=|f:&Path| read(f).ok().map(|g|json!({"tick":g.tick,"seed":g.map.seed,"event":g.voyage.map(|v|v.event)}));
        let interrupted=regular(&pending(&p)).unwrap_or(true);
        let offer=if id>0 && interrupted {candidate(&p).ok().map(|(g,token)|json!({"tick":g.tick,"token":token}))}else{None};
        json!({"slot":id,"exists":p.exists(),"newer":newer(&p),"world":details(&p),"backups":[details(&backup(&p,1)),details(&backup(&p,2))],"interrupted":interrupted,"pending":offer})
    }).collect::<Vec<_>>())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validation_cache_is_exact_bounded_and_never_hides_changed_backups() {
        let mut cache = Verified::default();
        for n in 0..4 {
            cache.remember(vec![n; 32]);
            cache.remember(vec![n; 32]);
        }
        assert_eq!(cache.recent.len(), 3);
        assert!(!cache.contains(&[0; 32]));
        assert!(!cache.contains(&[3; 31]));
        let mut damaged = vec![3; 32];
        damaged[20] = 2;
        assert!(!cache.contains(&damaged));
        cache.remember(Vec::with_capacity(2 * 1024 * 1024 + 1));
        assert!(!cache.contains(&[]));
        assert!(cache.contains(&[1; 32]));
        let dir = std::env::temp_dir().join(format!("sw-exact-{}", stamp()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("test.json");
        let mut g = Game::new(741);
        for _ in 0..3 {
            save(&path, &g, true).unwrap();
            g.step();
        }
        let last = backup(&path, 2);
        let mut bytes = fs::read(&last).unwrap();
        assert!(previous_valid(&bytes));
        bytes[0] = b'!';
        fs::write(&last, &bytes).unwrap();
        assert!(!previous_valid(&bytes));
        save(&path, &g, true).unwrap();
        assert_eq!(read(&path).unwrap().tick, 3);
        assert_eq!(read(&backup(&path, 1)).unwrap().tick, 2);
        assert_eq!(read(&last).unwrap().tick, 1);
        assert!(fs::read_dir(&dir).unwrap().flatten().any(|p| fs::read(p.path()).unwrap()==bytes));
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn interrupted_same_tick_and_foreign_or_partial_writes() {
        let dir = std::env::temp_dir().join(format!("soulwild-interrupt-{}", stamp()));
        fs::create_dir(&dir).unwrap();
        let p = dir.join("world.slot1.json");
        let tmp = pending(&p);
        let mut g = Game::new(741);
        g.voyage = Some(crate::voyage::Voyage::new("alpha".into(), false, 1));
        g.speed = 0;
        save(&p, &g, true).unwrap();
        fs::copy(&p, &tmp).unwrap();
        assert!(candidate(&p).is_err());
        g.speed = 1;
        fs::write(&tmp, encode(&g).unwrap()).unwrap();
        let token = candidate(&p).unwrap().1;
        g.speed = 3;
        fs::write(&tmp, encode(&g).unwrap()).unwrap();
        assert_ne!(candidate(&p).unwrap().1, token);
        g.voyage.as_mut().unwrap().id = "beta".into();
        fs::write(&tmp, encode(&g).unwrap()).unwrap();
        assert!(candidate(&p).is_err());
        fs::write(&tmp, b"incomplete").unwrap();
        assert!(candidate(&p).is_err());
        atomic(&p, b"new").unwrap();
        assert!(fs::read_dir(&dir)
            .unwrap()
            .any(|f| fs::read(f.unwrap().path()).unwrap() == b"incomplete"));
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn older_campaign_upgrades_and_newer_primary_is_protected() {
        let mut g = Game::new(741);
        g.voyage = Some(crate::voyage::Voyage::new("legacy".into(), false, 1));
        let mut data = serde_json::to_value(&g).unwrap();
        data["voyage"].as_object_mut().unwrap().remove("journal");
        let migrated = decode(&serde_json::to_vec(&data).unwrap()).unwrap();
        assert_eq!(migrated.schema, LATEST);
        assert!(migrated.voyage.unwrap().journal.is_none());
        data["schema"] = json!(LATEST + 1);
        let future = serde_json::to_vec(&data).unwrap();
        let path = std::env::temp_dir().join(format!("soulwild-future-{}.json", stamp()));
        fs::write(&path, &future).unwrap();
        assert!(save(&path, &g, true).is_err());
        assert!(recover(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), future);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn incompatible_backups_are_archived_before_reuse() {
        for level in [1, 2] {
            let dir = std::env::temp_dir().join(format!("sw-newer-{}", stamp()));
            fs::create_dir(&dir).unwrap();
            let p = dir.join("slot.json");
            let mut g = Game::new(741);
            for _ in 0..3 {
                save(&p, &g, true).unwrap();
                g.step();
            }
            let mut future = serde_json::to_value(&g).unwrap();
            future["schema"] = json!(LATEST+1);
            let raw = serde_json::to_vec(&future).unwrap();
            let slot = backup(&p, level);
            fs::write(&slot, &raw).unwrap();
            save(&p, &g, true).unwrap();
            assert_eq!(read(&p).unwrap().tick, 3);
            assert_eq!(read(&backup(&p, 1)).unwrap().tick, 2);
            let preserved = fs::read_dir(&dir).unwrap().map(|f| f.unwrap().path())
                .filter(|p| p.extension().unwrap().to_string_lossy().starts_with("preserved-"))
                .filter(|p| fs::read(p).unwrap() == raw).count();
            assert_eq!(preserved, 1);
            fs::remove_dir_all(dir).unwrap();
        }
    }
    #[test]
    fn full_disk_during_each_rotation_stage_can_retry() {
        for stage in 0..3 {
            let dir = std::env::temp_dir().join(format!("sw-capacity-{}", stamp()));
            fs::create_dir(&dir).unwrap();
            let p = dir.join("slot.json");
            let mut g = crate::server::full_campaign(741, 1);
            for _ in 0..3 {
                save(&p, &g, true).unwrap();
                g.step();
            }
            let before = fs::read(&p).unwrap();
            let mut index = 0;
            let mut fragment = vec![];
            let err = save_with(&p, &g, true, |target, bytes| {
                index += 1;
                if index != stage+1 {
                    return atomic(target, bytes);
                }
                fragment = bytes[..bytes.len()/2].to_vec();
                let mut f = fs::OpenOptions::new().write(true).create_new(true).open(pending(target))?;
                f.write_all(&fragment)?;
                f.sync_all()?;
                Err(io::Error::from_raw_os_error(112))
            }).unwrap_err();
            assert_eq!(err.raw_os_error(), Some(112));
            assert_eq!(index, stage+1);
            assert_eq!(fs::read(&p).unwrap(), before);
            assert!(candidate(&p).is_err());
            for level in 1..=2 {
                read(&backup(&p, level)).unwrap();
            }
            save(&p, &g, true).unwrap();
            assert_eq!(read(&p).unwrap().tick, 3);
            assert_eq!(read(&backup(&p, 1)).unwrap().tick, 2);
            assert_eq!(read(&backup(&p, 2)).unwrap().tick, 1);
            assert!(fs::read_dir(&dir).unwrap().any(|f| fs::read(f.unwrap().path()).unwrap() == fragment));
            fs::remove_dir_all(dir).unwrap();
        }
    }
    #[test]
    fn brief_file_contention_retries_but_full_disk_does_not() {
        let mut attempts = 0;
        replace_with_retry(|| {
            attempts += 1;
            if attempts <= 2 {
                Err(io::Error::from_raw_os_error(32))
            } else {
                Ok(())
            }
        })
        .unwrap();
        assert_eq!(attempts, 3);
        let mut attempts = 0;
        let err = replace_with_retry(|| {
            attempts += 1;
            Err(io::Error::from_raw_os_error(112))
        })
        .unwrap_err();
        assert_eq!(err.raw_os_error(), Some(112));
        assert_eq!(attempts, 1);
    }
    #[test]
    fn migration_ids_reorder_and_reject_invalid() {
        let g = Game::new(741);
        let mut v = serde_json::to_value(g).unwrap();
        v.as_object_mut().unwrap().remove("schema");
        for a in v["agents"].as_array_mut().unwrap() {
            a.as_object_mut().unwrap().remove("id");
        }
        for s in v["map"]["sites"].as_array_mut().unwrap() {
            let o = s.as_object_mut().unwrap();
            o.remove("id");
            o.remove("island");
        }
        let mut restored = decode(&serde_json::to_vec(&v).unwrap()).unwrap();
        let tower = restored.map.landmark(3, "tower").id;
        restored.map.sites.reverse();
        restored.agents.reverse();
        let sorted = decode(&serde_json::to_vec(&restored).unwrap()).unwrap();
        assert_eq!(sorted.agents[0].id, 1);
        assert_eq!(sorted.map.landmark(3, "tower").id, tower);
        v["agents"][2]["pos"] = json!(N);
        assert!(decode(&serde_json::to_vec(&v).unwrap()).is_err());
        v["schema"] = json!(99);
        assert!(decode(&serde_json::to_vec(&v).unwrap()).is_err());
    }
    #[test]
    fn stable_destinations_and_write_interruption() {
        let mut g = Game::new(741);
        for _ in 0..37 {
            g.step();
        }
        let mut payload: serde_json::Value = serde_json::from_slice(&encode(&g).unwrap()).unwrap();
        payload["map"]["sites"].as_array_mut().unwrap().reverse();
        let recovered = decode(&serde_json::to_vec(&payload).unwrap()).unwrap();
        for (a, b) in g.agents.iter().zip(&recovered.agents) {
            assert_eq!(
                a.dest.map(|x| g.map.sites[x].id),
                b.dest.map(|x| recovered.map.sites[x].id)
            );
            assert_eq!(
                a.visited
                    .iter()
                    .map(|x| g.map.sites[*x].id)
                    .collect::<Vec<_>>(),
                b.visited
                    .iter()
                    .map(|x| recovered.map.sites[*x].id)
                    .collect::<Vec<_>>()
            );
        }
        let dir = std::env::temp_dir().join(format!("soulwild-fail-{}", stamp()));
        fs::create_dir(&dir).unwrap();
        let p = dir.join("file.json");
        save(&p, &g, false).unwrap();
        fs::create_dir(dir.join("file.json.pending")).unwrap();
        g.step();
        assert!(save(&p, &g, true).is_err());
        assert_eq!(read(&p).unwrap().tick, 37);
        fs::remove_dir(dir.join("file.json.pending")).unwrap();
        fs::remove_file(backup(&p, 1)).unwrap();
        fs::remove_file(p).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn retry_after_interrupted_primary_keeps_two_distinct_backups() {
        let dir = std::env::temp_dir().join(format!("sw-retry-{}-{}", std::process::id(), stamp()));
        fs::create_dir(&dir).unwrap();
        let p = dir.join("test.json");
        let mut g = Game::new(741);
        for _ in 0..3 {
            save(&p, &g, true).unwrap();
            g.step();
        }
        let pending = dir.join("test.json.pending");
        fs::create_dir(&pending).unwrap();
        for _ in 0..3 {
            assert!(save(&p, &g, true).is_err());
            assert_eq!(read(&p).unwrap().tick, 2);
            assert_eq!(read(&backup(&p, 1)).unwrap().tick, 2);
            assert_eq!(read(&backup(&p, 2)).unwrap().tick, 1);
        }
        fs::remove_dir(&pending).unwrap();
        save(&p, &g, true).unwrap();
        assert_eq!(read(&p).unwrap().tick, 3);
        assert_eq!(read(&backup(&p, 1)).unwrap().tick, 2);
        assert_eq!(read(&backup(&p, 2)).unwrap().tick, 1);
        for f in [p.clone(), backup(&p, 1), backup(&p, 2)] {
            fs::remove_file(f).unwrap();
        }
        fs::remove_dir(&dir).unwrap();
    }
    #[test]
    fn roll_and_recover() {
        let p = std::env::temp_dir().join(format!(
            "soulwild-storage-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut g = Game::new(741);
        for _ in 0..3 {
            save(&p, &g, true).unwrap();
            g.step();
        }
        assert_eq!(read(&backup(&p, 2)).unwrap().tick, 0);
        fs::write(&p, b"{").unwrap();
        assert!(read(&p).is_err());
        let prev = read(&backup(&p, 1)).unwrap();
        save(&p, &prev, true).unwrap();
        assert_eq!(read(&p).unwrap().tick, 1);
        assert_eq!(read(&backup(&p, 2)).unwrap().tick, 0);
        for f in [p.clone(), backup(&p, 1), backup(&p, 2)] {
            fs::remove_file(f).unwrap();
        }
    }
}
