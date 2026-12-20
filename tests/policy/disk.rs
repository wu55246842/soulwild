//! Fault injection is restricted to the temporary test process.
use crate::{calling::Calling, sim::Game, storage, voyage::Voyage};
use serde_json::json;
use std::{
    fs,
    io::{self, Write},
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
};
static FAIL: AtomicUsize = AtomicUsize::new(0);
static SLOT: AtomicUsize = AtomicUsize::new(0);

pub fn write(out: &mut fs::File, bytes: &[u8], p: &Path) -> io::Result<()> {
    let phase = FAIL.load(Ordering::SeqCst);
    let n = match p.extension().and_then(|x| x.to_str()) {
        Some("bak2") => 2,
        Some("bak1") => 1,
        Some("json") => 3,
        _ => panic!("unexpected output"),
    };
    if n != SLOT.load(Ordering::SeqCst) {
        return out.write_all(bytes);
    }
    let len = match phase {
        1 => 0,
        2 => bytes.len() / 2,
        3 => bytes.len() - 1,
        4 => bytes.len(),
        _ => unreachable!(),
    };
    out.write_all(&bytes[..len])?;
    Err(io::Error::from_raw_os_error(112))
}
pub fn run() {
    let mut rows = vec![];
    for slot in 1..=3 {
        for phase in 1..=4 {
            let p = std::path::PathBuf::from(format!("isolated-{slot}-{phase}.json"));
            let mut g = Game::new(741);
            g.schema = storage::LATEST;
            let mut v = Voyage::new("limited-disk".into(), true, 1);
            v.callings = Some([0, 1, 2].map(Calling::new));
            v.harbors = Some(Default::default());
            v.alerts = Some(vec![]);
            v.rescues = Some(vec![]);
            v.journal = Some(Default::default());
            v.guild = Some(Default::default());
            v.pledges = Some(Default::default());
            g.voyage = Some(v);
            for tick in [40, 60, 80] {
                while g.tick < tick {
                    g.step()
                }
                storage::save(&p, &g, true).unwrap();
            }
            let inventory = || {
                [p.clone(), storage::backup(&p, 1), storage::backup(&p, 2)]
                    .map(|f| storage::read(&f).unwrap().tick)
            };
            let before = inventory();
            assert_eq!(before, [80, 60, 40]);
            let original = fs::read(&p).unwrap();
            while g.tick < 95 {
                g.step()
            }
            let mut v = g.voyage.take().unwrap();
            assert!(v.correspond(&mut g, 4, 1));
            let cost = crate::pledges::FEE[4];
            g.voyage = Some(v);
            SLOT.store(slot, Ordering::SeqCst);
            FAIL.store(phase, Ordering::SeqCst);
            let err = storage::save(&p, &g, true).unwrap_err();
            assert_eq!(err.raw_os_error(), Some(112));
            let failed = inventory();
            for _ in 0..2 {
                assert_eq!(
                    storage::save(&p, &g, true).unwrap_err().raw_os_error(),
                    Some(112)
                );
                assert_eq!(failed, inventory());
            }
            assert_eq!(original, fs::read(&p).unwrap());
            let recovered = storage::recover(&p).unwrap();
            assert_eq!(recovered.tick, 80);
            assert!(recovered.voyage.unwrap().letters[4].choice.is_none());
            SLOT.store(0, Ordering::SeqCst);
            storage::save(&p, &g, true).unwrap();
            let mut loaded = storage::read(&p).unwrap();
            let mut v = loaded.voyage.take().unwrap();
            assert_eq!(v.ledger.gold, g.voyage.as_ref().unwrap().ledger.gold);
            let paid = v.ledger.gold;
            assert!(!v.correspond(&mut loaded, 4, 1));
            assert_eq!(v.ledger.gold, paid);
            let after = inventory();
            assert_eq!(after[0], 95);
            assert_eq!(after[1], 80);
            assert_eq!(after[2], 60);
            assert!(!fs::read_dir(".").unwrap().any(|f| f
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".pending")));
            rows.push(json!({"slot":slot,"phase":phase,"error":112,"before":before,"failed":failed,"retry":after,"fee":cost,"gold":paid,"primaryIdentical":true,"replayRejected":true}));
        }
    }
    println!("{}", json!(rows))
}
