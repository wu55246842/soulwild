use crate::sim::{Mind, AIMS, TRAITS};
use serde::Serialize;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const ENDPOINT: &str = "https://dashscope.aliyuncs.com/compatible-mode/v1/chat/completions";
const ROUTER: &str = "https://openrouter.ai/api/v1/chat/completions";
pub const FLASH: &str = "deepseek/deepseek-v4-flash";
pub const BUDGET: f64 = 0.05;
const RESERVE: f64 = 0.002;
pub const PERIOD: Duration = Duration::from_secs(300);

#[derive(Default, Clone, Serialize, serde::Deserialize)]
pub struct Stats {
    pub calls: u32,
    pub success: u32,
    pub failures: u32,
    pub input: u64,
    pub output: u64,
    pub missing_usage: u32,
    pub error: String,
    pub latency_ms: u64,
    pub usd: f64,
    pub unpriced: u32,
}
#[derive(Clone, Debug, Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Follow {
    pub aim: String,
    pub island: u8,
    pub when: Gate,
}
#[derive(Clone, Copy, Debug, Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gate {
    Safe,
    Herb,
    Food,
    Need,
}
#[derive(Clone, Copy, Debug, Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Helper {
    pub id: u8,
    pub island: u8,
}

pub struct Cloud {
    pub client: reqwest::Client,
    key: Option<String>,
    pub limit: u32,
    pub stats: Stats,
    pub due: Vec<Instant>,
    pub retry: Instant,
    streak: u32,
    pub router: bool,
    pub choice: Option<usize>,
    pub follow: Option<Follow>,
    pub helper: Option<Helper>,
}
impl Cloud {
    pub fn new(n: usize) -> Self {
        Self {
            client: reqwest::Client::builder()
                .https_only(true)
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(20))
                .build()
                .unwrap(),
            key: None,
            limit: 90,
            stats: Stats::default(),
            due: vec![Instant::now(); n],
            retry: Instant::now(),
            streak: 0,
            router: false,
            choice: None,
            follow: None,
            helper: None,
        }
    }
    pub fn active(&self) -> bool {
        self.key.is_some()
    }
    pub fn configure(&mut self, key: String, limit: u32) -> bool {
        let router = key.starts_with("sk-or-");
        if self.stats.calls > 0 && self.router != router {
            return false;
        }
        if !(1..=3000).contains(&limit)
            || !(12..=512).contains(&key.len())
            || !key.bytes().all(|b| b.is_ascii_graphic())
        {
            return false;
        }
        self.key = Some(key);
        self.router = router;
        self.limit = limit;
        self.retry = Instant::now();
        self.streak = 0;
        self.stats.error.clear();
        self.due.fill(self.retry);
        true
    }
    pub fn stop(&mut self) {
        self.key = None;
    }
    // A request counts against the cap before I/O. Until its response has
    // been priced, every snapshot must survive a crash as unresolved.
    pub fn awaiting_price(&self) -> bool {
        self.router && self.stats.calls > self.stats.success.saturating_add(self.stats.failures)
    }
    pub fn checkpoint(&self) -> Stats {
        let mut stats = self.stats.clone();
        if self.awaiting_price() {
            stats.unpriced = stats.unpriced.max(1);
        }
        stats
    }
    pub fn restore(&mut self, mut stats: Stats) -> bool {
        let Some(total) = stats.success.checked_add(stats.failures) else {
            return false;
        };
        if !self.router
            || stats.calls > 3000
            || total > stats.calls
            || stats.unpriced > stats.calls
            || stats.missing_usage > stats.calls
            || !stats.usd.is_finite()
            || stats.usd < 0.0
        {
            return false;
        }
        // Old autosaves may have missed the provisional cost marker.
        stats.unpriced = stats.unpriced.max(stats.calls - total);
        // Display only errors produced by this process.
        stats.error.clear();
        self.stats = stats;
        true
    }
    pub fn pending(&self) -> bool {
        self.awaiting_price() && self.stats.unpriced == 0
    }
    pub fn exhausted(&self) -> bool {
        self.router && (self.stats.unpriced > 0 || self.stats.usd + RESERVE > BUDGET)
    }
    pub fn next(&self, now: Instant) -> Option<usize> {
        if !self.active()
            || self.awaiting_price()
            || self.exhausted()
            || now < self.retry
            || self.stats.calls >= self.limit
        {
            return None;
        }
        self.due
            .iter()
            .enumerate()
            .min_by_key(|(_, t)| *t)
            .filter(|(_, t)| **t <= now)
            .map(|(i, _)| i)
    }
    pub fn request(&mut self, i: usize, obs: String) -> reqwest::RequestBuilder {
        self.due[i] = Instant::now() + PERIOD;
        self.stats.calls += 1;
        if self.router {
            return self.client.post(ROUTER).bearer_auth(self.key.as_ref().unwrap()).json(&json!({
                "model":FLASH,"max_tokens":192,"temperature":0.25,
                "reasoning":{"enabled":false},
                "provider":{"sort":"price","max_price":{"prompt":0.20,"completion":0.40,"request":0}},
                "response_format":{"type":"json_object"},
                "messages":[
                    {"role":"system","content":format!("你扮演群岛上的旅人。根据愿望、性格和实时岛况，选行动和接下来优先前往的岛号。性格限{}，行动限{}。探险优先已开放遗迹，助人优先赠药少的村庄，修灯优先熄灭的塔。权衡本人经历、同伴信用、风暴风险和缺货，优先通航岛。必须给出抵达后的第二步next，when限safe(安全)、food(有粮)、herb(有药)、need(当地缺货或有病患)。有可协作人员才附helper，为一人建议目的岛。只输出JSON，例如{{\"nature\":\"好奇\",\"aim\":\"采药\",\"island\":2,\"next\":{{\"aim\":\"助人\",\"island\":1,\"when\":\"herb\"}},\"helper\":{{\"id\":4,\"island\":1}}}}。",TRAITS.join("、"),AIMS.join("、"))},
                    {"role":"user","content":obs}
                ]
            }));
        }
        self.client.post(ENDPOINT).bearer_auth(self.key.as_ref().unwrap()).json(&json!({
            "model":"qwen-flash","enable_thinking":false,"max_tokens":80,"temperature":0.2,
            "response_format":{"type":"json_object"},
            "messages":[
                {"role":"system","content":format!("根据角色性格、愿望和近况，选择下一阶段可行的行动目标和性格。目标限{}，性格限{}。只输出JSON，如{{\"nature\":\"好奇\",\"aim\":\"探险\"}}。",AIMS.join("、"),TRAITS.join("、"))},
                {"role":"user","content":obs}
            ]
        }))
    }
    pub fn finish(
        &mut self,
        result: Result<Value, String>,
        start: Instant,
        live: bool,
    ) -> Option<Mind> {
        self.stats.latency_ms = start.elapsed().as_millis() as u64;
        self.choice = None;
        self.follow = None;
        self.helper = None;
        if self.router {
            match result
                .as_ref()
                .ok()
                .and_then(|v| v["usage"]["cost"].as_f64())
                .filter(|c| c.is_finite() && *c >= 0.)
            {
                Some(c) if (self.stats.usd + c).is_finite() => self.stats.usd += c,
                _ => self.stats.unpriced += 1,
            }
        }
        if let Ok(v) = &result {
            if let (Some(input), Some(output)) = (
                v["usage"]["prompt_tokens"].as_u64(),
                v["usage"]["completion_tokens"].as_u64(),
            ) {
                self.stats.input = self.stats.input.saturating_add(input);
                self.stats.output = self.stats.output.saturating_add(output);
            } else {
                self.stats.missing_usage += 1;
            }
        } else {
            self.stats.missing_usage += 1;
        }
        let result = result.and_then(|v| {
            let m = parse(&v).ok_or_else(|| "返回的决策无效".to_string())?;
            if self.router {
                let data = serde_json::from_str::<Value>(
                    v["choices"][0]["message"]["content"]
                        .as_str()
                        .unwrap_or_default(),
                )
                .unwrap_or_default();
                self.follow = serde_json::from_value::<Follow>(data["next"].clone())
                    .ok()
                    .filter(|f| (1..=5).contains(&f.island) && AIMS.contains(&f.aim.as_str()));
                self.helper = serde_json::from_value::<Helper>(data["helper"].clone())
                    .ok()
                    .filter(|h| (4..=12).contains(&h.id) && (1..=5).contains(&h.island));
                self.choice = data["island"]
                    .as_u64()
                    .filter(|n| (1..=5).contains(n))
                    .map(|n| n as usize - 1);
                if self.choice.is_none() {
                    return Err("岛号无效".into());
                }
            }
            Ok(m)
        });
        match result {
            Ok(m) => {
                self.stats.success += 1;
                if live {
                    self.stats.error.clear();
                    self.streak = 0;
                }
                Some(m)
            }
            Err(e) => {
                self.stats.failures += 1;
                if live {
                    self.stats.error = e;
                    self.streak += 1;
                    if self.streak >= 3
                        || matches!(
                            self.stats.error.as_str(),
                            "HTTP 400" | "HTTP 401" | "HTTP 403" | "HTTP 402"
                        )
                    {
                        self.stop();
                    } else {
                        self.retry = Instant::now() + Duration::from_secs(30 * self.streak as u64);
                    }
                }
                None
            }
        }
    }
}
fn parse(v: &Value) -> Option<Mind> {
    let m: Value = serde_json::from_str(v["choices"][0]["message"]["content"].as_str()?).ok()?;
    let aim = m["aim"].as_str()?;
    let nature = m["nature"].as_str()?;
    (AIMS.contains(&aim) && TRAITS.contains(&nature)).then(|| Mind {
        aim: aim.into(),
        nature: nature.into(),
        model: true,
    })
}
pub async fn send(req: reqwest::RequestBuilder) -> Result<Value, String> {
    let res = req.send().await.map_err(|_| "网络错误或超时".to_string())?;
    if !res.status().is_success() {
        return Err(format!("HTTP {}", res.status().as_u16()));
    }
    res.json().await.map_err(|_| "响应格式错误".into())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn router_cost_and_route_validation() {
        let mut c = Cloud::new(3);
        let key = ["sk-or-", "unit-test"].concat();
        assert!(c.configure(key.clone(), 90));
        let req = c.request(0, "测试".into()).build().unwrap();
        assert_eq!(req.url().as_str(), ROUTER);
        let body: Value = serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
        assert_eq!(body["model"], FLASH);
        assert!(!body.to_string().contains(&key));
        for n in [2, 6] {
            let v = json!({"choices":[{"message":{"content":json!({"island":n,"aim":"助人","nature":"仁慈"}).to_string()}}],"usage":{"cost":0.000025,"prompt_tokens":350,"completion_tokens":15}});
            assert_eq!(c.finish(Ok(v), Instant::now(), true).is_some(), n == 2);
            assert_eq!(c.choice, if n == 2 { Some(1) } else { None });
        }
        assert_eq!(c.stats.usd, 0.00005);
        c.stats.usd = BUDGET - 0.001;
        assert!(c.exhausted());
        assert_eq!(c.next(Instant::now() + PERIOD), None);
        assert!(!serde_json::to_string(&c.stats).unwrap().contains(&key));
    }
    #[test]
    fn schedule_and_response() {
        let mut c = Cloud::new(3);
        let now = Instant::now();
        assert_eq!(c.next(now), None);
        assert!(!c.configure(" ".repeat(20), 10));
        assert!(c.configure("placeholder-test".into(), 4));
        for i in 0..3 {
            assert_eq!(c.next(Instant::now()), Some(i));
            let r = c.request(i, "角色".into()).build().unwrap();
            assert_eq!(r.url().as_str(), ENDPOINT);
            let body: Value =
                serde_json::from_slice(r.body().unwrap().as_bytes().unwrap()).unwrap();
            assert_eq!(body["enable_thinking"], false);
            assert_eq!(body["model"], "qwen-flash");
            assert!(!body.to_string().contains("placeholder"));
            let value = json!({"choices":[{"message":{"content":"{\"aim\":\"赚钱\",\"nature\":\"勇敢\"}"}}],"usage":{"prompt_tokens":450,"completion_tokens":35}});
            assert_eq!(c.finish(Ok(value), now, true).unwrap().nature, "勇敢");
        }
        assert_eq!(
            (c.stats.calls, c.stats.input, c.stats.output),
            (3, 1350, 105)
        );
        assert!(c.next(now + Duration::from_secs(299)).is_none());
        assert_eq!(c.next(Instant::now() + PERIOD), Some(0));
        drop(c.request(0, "".into()));
        assert!(c.next(Instant::now() + PERIOD).is_none());
        assert!(c.finish(Ok(json!({})), now, true).is_none());
        assert_eq!(c.stats.failures, 1);
        assert!(!serde_json::to_string(&c.stats)
            .unwrap()
            .contains("placeholder"));
    }
    #[test]
    fn missing_cost_blocks_more_router_calls() {
        let mut c = Cloud::new(3);
        let key = ["sk-or-", "unit-test"].concat();
        assert!(c.configure(key.clone(), 90));
        drop(c.request(0, String::new()));
        c.finish(Err("Timeout".into()), Instant::now(), false);
        assert_eq!(c.stats.unpriced, 1);
        assert!(c.configure(key, 90));
        assert!(c.next(Instant::now() + PERIOD).is_none());
    }
    #[test]
    fn cloud_failures_stop_billing() {
        let mut c = Cloud::new(3);
        c.configure("placeholder-test".into(), 100);
        c.finish(Err("HTTP 401".into()), Instant::now(), true);
        assert!(!c.active());
        c.configure("placeholder-test".into(), 100);
        for _ in 0..3 {
            c.finish(Err("HTTP 429".into()), Instant::now(), true);
            assert!(c.next(Instant::now()).is_none());
        }
        assert!(!c.active());
    }
}
