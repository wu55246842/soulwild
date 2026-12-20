use crate::sim::{Mind, AIMS, TRAITS};
use serde::Serialize;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const ENDPOINT: &str = "https://dashscope.aliyuncs.com/compatible-mode/v1/chat/completions";
pub const PERIOD: Duration = Duration::from_secs(300);

#[derive(Default, Serialize)]
pub struct Stats {
    pub calls: u32,
    pub success: u32,
    pub failures: u32,
    pub input: u64,
    pub output: u64,
    pub missing_usage: u32,
    pub error: String,
    pub latency_ms: u64,
}
pub struct Cloud {
    pub client: reqwest::Client,
    key: Option<String>,
    pub limit: u32,
    pub stats: Stats,
    pub due: Vec<Instant>,
    pub retry: Instant,
    streak: u32,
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
            limit: 900,
            stats: Stats::default(),
            due: vec![Instant::now(); n],
            retry: Instant::now(),
            streak: 0,
        }
    }
    pub fn active(&self) -> bool {
        self.key.is_some()
    }
    pub fn configure(&mut self, key: String, limit: u32) -> bool {
        if !(1..=3000).contains(&limit)
            || !(12..=512).contains(&key.len())
            || !key.bytes().all(|b| b.is_ascii_graphic())
        {
            return false;
        }
        self.key = Some(key);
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
    pub fn next(&self, now: Instant) -> Option<usize> {
        if !self.active() || now < self.retry || self.stats.calls >= self.limit {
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
        if let Ok(v) = &result {
            if let (Some(input), Some(output)) = (
                v["usage"]["prompt_tokens"].as_u64(),
                v["usage"]["completion_tokens"].as_u64(),
            ) {
                self.stats.input += input;
                self.stats.output += output;
            } else {
                self.stats.missing_usage += 1;
            }
        } else {
            self.stats.missing_usage += 1;
        }
        let result = result.and_then(|v| parse(&v).ok_or_else(|| "返回的决策无效".into()));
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
