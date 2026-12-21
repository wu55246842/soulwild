use super::{Command, Departure};
use serde_json::{from_value, json, Value};

fn input() -> Value {
    json!({"action":"PreviewCrew","slot":2,"roles":[3,4,5],"seed":741,
    "auto":true,"difficulty":1,"survey_priority":2,"expeditions":true,
    "personas":[
        {"name":"岸","soul":"谨慎","prompt":"赚钱"},
        {"name":"Moon","soul":"Brave, no hunting","prompt":"Hunt then help Pine Bay"},
        {"name":"石","soul":"勇敢","prompt":"赚钱"}
    ]})
}

#[test]
fn draft_and_begin_share_world_and_paths() {
    for seed in [0, 741, u32::MAX] {
        let mut data = input();
        data["seed"] = seed.into();
        let Command::PreviewCrew(preview) = from_value(data.clone()).unwrap() else {
            panic!()
        };
        assert!(preview.valid());
        let result = preview.preview();
        data["action"] = "Begin".into();
        let Command::Begin(begin) = from_value(data).unwrap() else {
            panic!()
        };
        let mut game = begin.build("run".into());
        assert_eq!(result["tiles"], json!(game.map.tiles));
        assert_eq!(result["plans"][1]["stages"][0]["state"], "blocked");
        game.step();
        for (i, kind) in ["fish", "herb", "wolf"].iter().enumerate() {
            let a = &game.agents[i];
            let first = &result["plans"][i]["first"];
            let dest = &game.map.sites[a.dest.or(a.last_action).unwrap()];
            assert_eq!(first["kind"], *kind);
            assert_eq!(first["site"], dest.id);
            let path = first["path"].as_array().unwrap();
            assert_eq!(first["distance"], path.len());
            assert_eq!(path[0], a.pos);
            assert_eq!(*path.last().unwrap(), dest.pos);
            assert_eq!(
                json!(a.path.iter().rev().collect::<Vec<_>>()),
                json!(path[1..])
            );
        }
    }
}

#[test]
fn bad_drafts_cannot_begin() {
    for (key, bad) in [
        ("slot", json!(0)),
        ("roles", json!([0, 1, 6])),
        ("difficulty", json!(3)),
        ("survey_priority", json!(3)),
        (
            "personas",
            json!([{"name":"One","soul":"kind","prompt":"help"}]),
        ),
    ] {
        let mut data = input();
        data[key] = bad;
        assert!(!from_value::<Departure>(data).unwrap().valid());
    }
    let mut data = input();
    data["personas"][0]["name"] = json!("  ");
    assert!(!from_value::<Departure>(data.clone()).unwrap().valid());
    data["personas"][0]["name"] = json!("花".repeat(13));
    assert!(!from_value::<Departure>(data).unwrap().valid());
}
