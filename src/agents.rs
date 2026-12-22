//! Per-traveler observation boundary for both local and remote policies.
use crate::{
    brain,
    sim::{Game, Mind},
};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnKey {
    generation: u64,
    instance: Option<String>,
    traveler: u32,
    wary: bool,
    revision: u64,
    completed: Option<u64>,
    pledge_version: Option<u32>,
    report: Option<(u64, crate::relief::Response)>,
    message: Option<crate::relay::Message>,
    storm_settled: bool,
    recovery: Option<(u64, bool, usize)>,
    stage: Option<(u32, bool, Option<usize>)>,
    expires: u64,
}
impl TurnKey {
    pub fn issue(g: &Game, i: usize, generation: u64) -> Self {
        Self {
            generation,
            instance: g.voyage.as_ref().map(|v| v.id.clone()),
            traveler: g.agents[i].id,
            wary: g.agents[i].wary(),
            revision: g.agents[i].revision,
            completed: g.voyage.as_ref().map(|_| g.agents[i].decisions),
            pledge_version: g.voyage.as_ref().and_then(|v| v.promise_version()),
            report: g.voyage.as_ref().and_then(|v| v.report_stamp(i)),
            message: g.voyage.as_ref().and_then(|v| v.message(i)),
            recovery: g.voyage.as_ref().and_then(|v| v.recovery_stamp()),
            storm_settled: g
                .voyage
                .as_ref()
                .and_then(|v| v.storm_log.as_ref())
                .is_some_and(|s| s.result.is_some()),
            stage: g
                .voyage
                .as_ref()
                .map(|v| (v.revision, v.waiting, v.watch().map(|r| r.moves.len()))),
            expires: g.tick + 100,
        }
    }
    pub fn accepts(&self, g: &Game, i: usize, generation: u64) -> bool {
        i < g.agents.len()
            && g.speed != 0
            && g.tick <= self.expires
            && generation == self.generation
            && self.traveler == g.agents[i].id
            && self.wary == g.agents[i].wary()
            && g.agents[i].feelings.remaining == 0
            && self.revision == g.agents[i].revision
            && self.completed.map_or(true, |d| d == g.agents[i].decisions)
            && self.pledge_version == g.voyage.as_ref().and_then(|v| v.promise_version())
            && self.report == g.voyage.as_ref().and_then(|v| v.report_stamp(i))
            && self.message == g.voyage.as_ref().and_then(|v| v.message(i))
            && self.recovery == g.voyage.as_ref().and_then(|v| v.recovery_stamp())
            && self.storm_settled
                == g.voyage
                    .as_ref()
                    .and_then(|v| v.storm_log.as_ref())
                    .is_some_and(|s| s.result.is_some())
            && self.instance.as_deref() == g.voyage.as_ref().map(|v| v.id.as_str())
            && self.stage
                == g.voyage
                    .as_ref()
                    .map(|v| (v.revision, v.waiting, v.watch().map(|r| r.moves.len())))
            && !g.voyage.as_ref().is_some_and(|v| v.busy(i))
    }
}
pub struct View {
    pub key: TurnKey,
    pub observation: String,
}
impl View {
    pub fn build(g: &Game, i: usize, generation: u64, regional: bool) -> Self {
        let a = &g.agents[i];
        let mut observation = if regional {
            brain::island_report(g, i)
        } else {
            brain::observation(a)
        };
        observation.push_str(&format!(
            "\n压力{}，安全感{}，紧张达到个人阈值{}。",
            a.feelings.pressure,
            a.feelings.safety,
            a.wary()
        ));
        if let Some(v) = &g.voyage {
            for k in 0..5 {
                if v.risk(k, g.tick) {
                    observation.push_str(&format!(
                        " 岛{}预警：{}。",
                        k + 1,
                        [
                            "全岛海路绕行",
                            "寒潮缺药",
                            "矿道塌方缺铜",
                            "侵蚀缺木",
                            "暗礁绕行"
                        ][k]
                    ));
                }
            }
            if regional {
                observation.push_str(&v.briefing());
                observation.push_str(&v.trade_reflection(i, g.tick));
            }
            if !regional {
                observation.push_str(&v.recall(i));
            }
            observation.push_str(&format!(
                "\n允许目标 {:?}。",
                Mind::allowed_goals(&a.persona)
            ));
        }
        Self {
            key: TurnKey::issue(g, i, generation),
            observation,
        }
    }
}
