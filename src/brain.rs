use crate::sim::*;
use hyper::{Body, Client, Request};
use serde_json::{json, Value};
use std::time::Duration;
pub fn island_report(g: &Game, i: usize) -> String {
    let a = &g.agents[i];
    let mut obs = observation(a);
    obs.push_str("\n各岛情况，等待0表示可行动。");
    if let Some(v) = &g.voyage {
        obs.push_str(&v.recall(i));
    }
    for n in 1..=5 {
        let sites = ["village", "tower", "ruin"].map(|k| g.map.landmark(n, k));
        obs.push_str(&format!(
            "\n{}号{} 距离{} 已赠药{} 灯塔等待{} 遗迹等待{}",
            n,
            sites[0].name,
            crate::world::distance(a.pos, sites[0].pos),
            sites[0].level,
            sites[1].ready.saturating_sub(g.tick),
            sites[2].ready.saturating_sub(g.tick)
        ));
    }
    obs
}

pub fn observation(a: &Agent) -> String {
    format!(
        "最近经历：{}。生命{}，体力{}，金币{}，药草{}，木材{}，铜矿{}，遗物{}，声望{}。\n角色性格：{}\n当前愿望：{}",
        a.log.iter().take(3).map(|e|e.text.as_str()).collect::<Vec<_>>().join(" / "),
        a.hp,a.energy,a.bag.gold,a.bag.herb,a.bag.wood,a.bag.ore,a.bag.relic,a.bag.renown,
        a.persona.soul,
        a.persona.prompt
    )
}
pub async fn think(port: u16, obs: String) -> Option<Mind> {
    let data = json!({
        "messages":[
            {"role":"system","content":"角色扮演游戏，选择最符合当前愿望的目标和性格。目标选项：探险、赚钱、修灯塔、狩猎、钓鱼、采药、伐木、采矿、助人、采果。性格选项：谨慎、勇敢、好奇、仁慈、精明。用JSON回答。例：想致富的商人 -> {\"nature\":\"精明\",\"aim\":\"赚钱\"}。善良的医生想救人 -> {\"nature\":\"仁慈\",\"aim\":\"助人\"}。"},
            {"role":"user","content":obs}
        ],
        "temperature":0.1,"max_tokens":64,
        "response_format":{"type":"json_schema","json_schema":{"name":"mind","schema":{
            "type":"object","properties":{"nature":{"type":"string","enum":TRAITS},"aim":{"type":"string","enum":AIMS}},
            "required":["nature","aim"],"additionalProperties":false
        }}}
    });
    let req = Request::post(format!("http://127.0.0.1:{port}/v1/chat/completions"))
        .header("content-type", "application/json")
        .body(Body::from(data.to_string()))
        .ok()?;
    tokio::time::timeout(Duration::from_secs(35), async {
        let response = Client::new().request(req).await.ok()?;
        if !response.status().is_success() {
            return None;
        }
        let bytes = hyper::body::to_bytes(response.into_body()).await.ok()?;
        let value: Value = serde_json::from_slice(&bytes).ok()?;
        let item: Value =
            serde_json::from_str(value["choices"][0]["message"]["content"].as_str()?).ok()?;
        let aim = item["aim"].as_str()?;
        let nature = item["nature"].as_str()?;
        (AIMS.contains(&aim) && TRAITS.contains(&nature)).then(|| Mind {
            aim: aim.into(),
            nature: nature.into(),
            model: true,
        })
    })
    .await
    .ok()
    .flatten()
}
