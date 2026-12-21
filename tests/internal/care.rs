use super::*;
use crate::{
    calling::Calling,
    sim::{Mind, Persona},
    storage,
};
fn restore(g: &Game) -> Game {
    storage::decode(&serde_json::to_vec(g).unwrap()).unwrap()
}
fn to_triage() -> Game {
    let mut g = Game::new(741);
    g.schema = storage::LATEST;
    let a = &mut g.agents[0];
    a.persona = Persona {
        name: "Ava".into(),
        soul: "kind healer, never hunt".into(),
        prompt: "help villagers".into(),
    };
    a.mind = Mind::fallback(&a.persona);
    let mut v = Voyage::new("consult".into(), true, 0);
    v.journal = Some(Default::default());
    v.rescues = Some(vec![]);
    v.callings = Some([1, 1, 2].map(Calling::new));
    v.harbors = Some(Default::default());
    v.alerts = Some(vec![]);
    v.guild = Some(Default::default());
    v.pledges = Some(crate::pledges::Pledges {
        delegate: true,
        ..Default::default()
    });
    g.voyage = Some(v);
    for _ in 0..6000 {
        g.step();
        if g.voyage
            .as_ref()
            .unwrap()
            .distress()
            .is_some_and(|r| r.event == 22 && r.stage == Stage::Triage)
        {
            let v = g.voyage.as_mut().unwrap();
            v.auto = false;
            g.speed = 0;
            return restore(&g);
        }
    }
    panic!("no triage")
}
#[test]
fn personal_decision_and_budget() {
    let mut g = to_triage();
    let mut v = g.voyage.take().unwrap();
    let r = v.distress().unwrap();
    let i = r.scout;
    let h = r.helper.unwrap();
    assert_eq!(i, 0);
    assert!(!r.late);
    let mut c = v.consultation(&g, r, 1).unwrap();
    c.clinic = true;
    c.hp = 79;
    c.energy = 40;
    c.escort_energy = 20;
    c.stock = 3;
    c.queue = 0;
    c.party = 2;
    assert_eq!(c.plan(r), (1, "recover"));
    c.queue = 2;
    assert_eq!(c.plan(r), (0, "reserve"));
    c.hp = 44;
    assert_eq!(c.plan(r), (1, "urgent"));
    c.stock = 0;
    assert_eq!(c.plan(r), (0, "unstocked"));
    c.party = 0;
    assert_eq!(c.plan(r), (1, "empty"));
    c.party = 1;
    c.stock = 3;
    c.hp = 80;
    c.queue = 0;
    assert_eq!(c.plan(r), (1, "last"));
    c.party = 2;
    assert_eq!(c.plan(r), (0, "mobile"));
    c.energy = 39;
    assert_eq!(c.plan(r), (1, "rest"));
    c.escort_energy = 19;
    assert_eq!(c.plan(r), (0, "fatigue"));
    let before = serde_json::to_vec(&v).unwrap();
    let info = v.rescue_info(&g).unwrap();
    assert_eq!(serde_json::to_vec(&v).unwrap(), before);
    let cost = v.ledger.herb;
    assert!(v.assist(&mut g, 22, Stage::Triage, 0));
    assert!(!v.assist(&mut g, 22, Stage::Triage, 0));
    assert_eq!(cost, v.ledger.herb + 1);
    assert_eq!(
        info["consultation"],
        serde_json::to_value(&v.rescues.as_ref().unwrap()[2].consultation).unwrap()
    );
    for who in 0..3 {
        let last = v.recall(who);
        let has = v
            .rescues
            .as_ref()
            .unwrap()
            .iter()
            .filter(|r| r.involved(who) && r.consultation.is_some())
            .count();
        assert_eq!(last.matches("会诊时").count(), has);
    }
    let r = &v.rescues.as_ref().unwrap()[2];
    assert_eq!(
        r.clinical_vote(&v, i),
        (g.agents[i].energy >= 40).then_some(("mobile_care", 2, 3))
    );
    assert!(r.clinical_vote(&v, 3 - i - h).is_none());
    g.voyage = Some(v);
    let mut data = serde_json::to_value(restore(&g)).unwrap();
    for (k, bad) in [
        ("queue", serde_json::json!(1000)),
        ("doctor", serde_json::json!(4)),
        ("party", serde_json::json!(0)),
        ("tick", serde_json::json!(0)),
        ("advice", serde_json::json!("empty")),
    ] {
        let mut damaged = data.clone();
        damaged["voyage"]["rescues"][2]["consultation"][k] = bad;
        assert!(
            storage::decode(&serde_json::to_vec(&damaged).unwrap()).is_err(),
            "{k}"
        );
    }
    data["voyage"]["rescues"][2]
        .as_object_mut()
        .unwrap()
        .remove("consultation");
    let legacy = storage::decode(&serde_json::to_vec(&data).unwrap()).unwrap();
    let v = legacy.voyage.as_ref().unwrap();
    assert!(v.rescues.as_ref().unwrap()[2].clinical_vote(v, i).is_none());
}
#[test]
fn actual_clinic_supply_at_arrival_controls_recovery() {
    let base = to_triage();
    for stocked in [true, false] {
        let mut g = restore(&base);
        let mut v = g.voyage.take().unwrap();
        let before = v.ledger.herb;
        assert!(v.assist(&mut g, 22, Stage::Triage, 1));
        let port = v.distress().unwrap().port.unwrap();
        let quote = serde_json::to_vec(&v.distress().unwrap().consultation).unwrap();
        assert_eq!(before, v.ledger.herb);
        g.voyage = Some(v);
        while let Some(r) = g.voyage.as_ref().unwrap().distress() {
            assert!(g.tick < base.tick + 800);
            assert_eq!(serde_json::to_vec(&r.consultation).unwrap(), quote);
            let p = &mut g.voyage.as_mut().unwrap().ports[port];
            p.clinic = stocked;
            p.stock[2] = if stocked { 5 } else { 0 };
            g.step();
            if g.tick % 7 == 0 {
                g = restore(&g)
            }
        }
        let h = restore(&g);
        let v = h.voyage.as_ref().unwrap();
        let r = &v.rescues.as_ref().unwrap()[2];
        assert_eq!(r.herbs, u32::from(stocked));
        assert_eq!(
            r.clinical_vote(v, 0),
            if stocked {
                None
            } else {
                Some(("ward_gap", 0, 5))
            }
        );
    }
}
