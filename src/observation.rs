//! A bounded, player-visible audit of planning. No user-authored strings are logged.
use super::*;
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub(super) struct Tracking {
    applied: u64,
    redirected: u64,
    overridden: u64,
    interrupted: u64,
    stale: u64,
    invalid: u64,
    first_actions: u64,
    followed: u64,
    role_tasks: u64,
    last: Option<Decision>,
    #[serde(skip)]
    pending: Option<(cloud::Follow, u64, u64, Option<u32>)>,
    #[serde(skip_deserializing)]
    next: Option<cloud::Follow>,
    #[serde(skip_deserializing)]
    helper: Option<cloud::Helper>,
    staged: u64,
    dispatched: u64,
    dropped: u64,
    assisted: u64,
}
#[derive(Serialize, Deserialize, Clone)]
struct Decision {
    tick: u64,
    event: Option<u8>,
    before: Option<u32>,
    after: Option<u32>,
    target: Option<u8>,
    proposed: String,
    accepted: String,
    reason: String,
    first: Option<u32>,
    delay: Option<u64>,
    actual: Option<u32>,
    elapsed: Option<u64>,
    status: String,
}
impl Tracking {
    pub(super) fn feedback(&self) -> String {
        self.last
            .as_ref()
            .map(|d| {
                format!(
                    " 上一步{} 岛{:?} 结果{} 首次行动延迟{:?}。二段已执行{}次，取消{}次。",
                    d.accepted, d.target, d.status, d.delay, self.dispatched, self.dropped
                )
            })
            .unwrap_or_default()
    }
    pub(super) fn interrupt(&mut self, why: &str) {
        if self.pending.take().is_some() {
            self.dropped += 1;
        }
        self.next = None;
        self.helper = None;
        if let Some(step) = &mut self.last {
            if step.status == "pending" {
                step.status = why.into();
                self.interrupted += 1;
            }
        }
    }
    pub(super) fn action(&mut self, site: &Site, tick: u64, finished: bool, renown: bool) {
        let Some(d) = &mut self.last else { return };
        if d.status != "pending" {
            return;
        }
        let elapsed = tick.saturating_sub(d.tick);
        if d.first.is_none() {
            self.first_actions += 1;
            self.followed += u64::from(d.after == Some(site.id));
            d.first = Some(site.id);
            d.delay = Some(elapsed);
        }
        if finished || d.target.is_none() {
            d.actual = Some(site.id);
            d.elapsed = Some(elapsed);
            d.status = match d.target {
                None => "done",
                Some(n) if n != site.island => "elsewhere",
                Some(_) => {
                    let work = matches!(
                        (d.accepted.as_str(), site.kind.as_str()),
                        ("助人", "village") | ("修灯塔", "tower") | ("探险", "ruin")
                    );
                    self.role_tasks += u64::from(work && renown);
                    "arrived"
                }
            }
            .into();
        }
    }
}
impl State {
    fn stage(&mut self, i: usize) {
        let t = &mut self.progress[i].tracking;
        if let Some(f) =
            self.cloud.follow.clone().filter(|f| {
                Mind::allowed_goals(&self.game.agents[i].persona).contains(&f.aim.as_str())
            })
        {
            t.staged += 1;
            t.next = Some(f.clone());
            t.pending = Some((
                f,
                self.game.tick + 360,
                self.game.agents[i].revision,
                self.game.voyage.as_ref().map(|v| v.revision),
            ));
        }
        if let Some(h) = self.cloud.helper {
            if self
                .game
                .voyage
                .as_mut()
                .is_some_and(|v| v.advise(h.id as usize, h.island as usize - 1, self.game.tick))
            {
                t.assisted += 1;
                t.helper = Some(h);
            }
        }
    }
    pub(super) fn try_follow(&mut self, i: usize) {
        use cloud::Gate;
        let t = &mut self.progress[i].tracking;
        let Some((f, until, rev, stage)) = t.pending.as_ref() else {
            return;
        };
        let a = &self.game.agents[i];
        let v = self.game.voyage.as_ref();
        let status = t.last.as_ref().map(|d| d.status.as_str());
        let expired = !self.cloud.active()
            || self.game.tick > *until
            || a.revision != *rev
            || v.map(|v| v.revision) != *stage;
        if !expired && status == Some("pending") {
            return;
        }
        let k = f.island as usize - 1;
        let allowed = !expired
            && status == Some("arrived")
            && self.game.speed > 0
            && !self.game.storm()
            && a.hp >= 70
            && a.energy >= 19
            && a.feelings.remaining == 0
            && !a.wary()
            && !v.is_some_and(|v| v.busy(i) || v.waiting || v.advice_blocked(k, self.game.tick))
            && Mind::allowed_goals(&a.persona).contains(&f.aim.as_str())
            && match f.when {
                Gate::Safe => true,
                Gate::Food => a.bag.food > 0,
                Gate::Herb => a.bag.herb > 0,
                Gate::Need => v.is_some_and(|v| {
                    let p = &v.ports[k];
                    p.patients > 0 || (0..4).any(|n| p.stock[n] < [9, 5, 5, 4][n])
                }),
            };
        let mut mind = a.mind.clone();
        mind.aim = f.aim.clone();
        mind.align(&a.persona, a.decisions);
        let same = mind.aim == f.aim;
        t.pending = None;
        t.next = None;
        if allowed && same {
            t.dispatched += 1;
            self.apply_plan(i, mind, Some(k));
        } else {
            t.dropped += 1;
        }
    }
    fn plan_id(&self, i: usize) -> Option<u32> {
        self.game.agents[i].planned_site(&self.game.map, self.game.tick, self.game.voyage.as_ref())
    }
    pub(super) fn apply_plan(&mut self, i: usize, mut mind: Mind, choice: Option<usize>) {
        let tick = self.game.tick;
        let before = self.plan_id(i);
        let proposed = mind.aim.clone();
        let a = &mut self.game.agents[i];
        mind.align(&a.persona, a.decisions);
        let p = &mut self.progress[i];
        let mut reason = "route";
        let deferred = if let Some(n) = choice {
            p.chosen = Some(self.game.map.landmark(n as u8 + 1, "village").name.clone());
            p.model_plans += 1;
            let deferred = a.suggest(&self.game.map, n, tick);
            if deferred {
                p.deferred += 1;
                reason = if a.hp < 70 {
                    "injury"
                } else if a.energy < 19 && a.bag.food == 0 {
                    "food"
                } else {
                    "near"
                };
            } else if a.focus(&self.game.map).is_some() {
                reason = "named";
            }
            deferred
        } else {
            false
        };
        if deferred {
            // Keep the current job until delivery. Only the island is queued.
            mind = a.mind.clone();
        } else if a.mind.aim != mind.aim || a.mind.nature != mind.nature {
            a.note(tick, format!("新的打算 · {} / {}", mind.nature, mind.aim));
            a.cancel();
        }
        if !deferred && mind.aim != proposed {
            reason = "wish";
        }
        let accepted = mind.aim.clone();
        a.mind = mind;
        a.next_thought = tick + 150;
        let after = self.plan_id(i);
        let t = &mut self.progress[i].tracking;
        t.interrupt("replaced");
        t.applied += 1;
        t.overridden += u64::from(proposed != accepted);
        t.redirected += u64::from(before != after);
        t.last = Some(Decision {
            tick,
            event: self.game.voyage.as_ref().map(|v| v.event),
            before,
            after,
            target: choice.map(|n| n as u8 + 1),
            proposed,
            accepted,
            reason: reason.into(),
            first: None,
            delay: None,
            actual: None,
            elapsed: None,
            status: "pending".into(),
        });
    }
    pub(super) fn finish_request(
        &mut self,
        i: usize,
        origin: &std::path::Path,
        key: &crate::agents::TurnKey,
        response: Result<serde_json::Value, String>,
        start: Instant,
    ) {
        let live = !self.closing && key.accepts(&self.game, i, self.generation);
        let result = self.cloud.finish(response, start, live);
        let aim = result.as_ref().map(|m| m.aim.clone());
        let same = origin == self.file;
        if live {
            if !self.cloud.active() {
                self.switch();
            } else if let Some(mind) = result {
                self.apply_plan(i, mind, self.cloud.choice);
                if self.cloud.router {
                    self.stage(i);
                }
            } else {
                self.game.agents[i].next_thought = self.game.tick + 28;
            }
        }
        if same {
            let t = &mut self.progress[i].tracking;
            if !live {
                t.stale += 1;
            }
            if aim.is_none() {
                t.invalid += 1;
            }
        }
        let outcome = if !live {
            "stale"
        } else if aim.is_none() {
            "invalid"
        } else {
            "applied"
        };
        let record = json!({"time":std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(),
            "tick":same.then_some(self.game.tick),"agent":i,"model":if self.cloud.router{cloud::FLASH}else{"qwen-flash"},
            "stats":self.cloud.stats,"island":self.cloud.choice.map(|n|n+1),"aim":aim,
            "current":live,"progress":same.then_some(&self.progress),
            "outcome":outcome});
        use std::io::Write;
        if fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(origin.with_extension("metrics.jsonl"))
            .and_then(|mut log| writeln!(log, "{record}"))
            .is_err()
        {
            self.cloud.stop();
            self.switch();
            self.cloud.stats.error = "监控日志写入失败，已暂停请求".into();
        }
        if same {
            self.save();
        }
    }
}
#[cfg(test)]
#[path = "../tests/internal/tracking.rs"]
mod tests;
