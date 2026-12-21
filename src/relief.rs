//! A traveler keeps one firsthand report. Quotes belong to the captain, not the traveler.
use crate::{
    sim::{Agent, Game, Mind},
    voyage::Voyage,
};
use serde::{Deserialize, Serialize};

pub(super) const LIFETIME: u64 = 360;
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Response {
    Pending,
    Declined,
    Expired,
    Sent,
    Delivered { qty: u32, treated: u32 },
    Revisited { gifts: u32 },
    Resolved,
}
use Response::*;

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct Report {
    pub port: usize,
    pub tick: u64,
    pub(super) stock: u32,
    pub(super) queue: u32,
    pub(super) limit: u32,
    #[serde(default)]
    pub deferred: bool,
    pub response: Response,
}
pub type Reports = [Option<Report>; 3];
pub fn empty(r: &Reports) -> bool {
    r.iter().all(Option::is_none)
}

pub(super) fn needs(stock: u32, queue: u32, limit: u32) -> bool {
    stock < limit || (stock < 12 && queue >= 2)
}
impl Report {
    fn fresh(&self, t: u64) -> bool {
        t.saturating_sub(self.tick) < LIFETIME
    }
    fn active(&self) -> bool {
        matches!(self.response, Pending | Declined | Sent)
    }
}
pub fn valid(reports: &Reports, g: &Game, boat: Option<(usize, u64)>) -> bool {
    reports.iter().enumerate().all(|(i, r)| {
        let Some(r) = r else { return true };
        g.schema >= 16
            && r.port < 5
            && r.tick > 0
            && r.tick <= g.tick
            && r.queue < 1000
            && matches!(r.limit, 4 | 6 | 8)
            && needs(r.stock, r.queue, r.limit)
            && match r.response {
                Declined => r.deferred,
                Pending | Sent | Delivered { .. } => !r.deferred,
                _ => true,
            }
            && (!r.active()
                || !reports[..i]
                    .iter()
                    .flatten()
                    .any(|p| p.active() && p.port == r.port))
            && match r.response {
                Pending | Declined => r.fresh(g.tick) && boat.map(|b| b.0) != Some(r.port),
                Sent => boat.is_some_and(|(k, t)| k == r.port && t >= r.tick && r.fresh(t)),
                Expired => !r.fresh(g.tick),
                Delivered { qty, treated } => (1..=6).contains(&qty) && treated <= qty.min(3),
                Revisited { gifts } => (1..1_000_000).contains(&gifts),
                Resolved => true,
            }
    })
}
impl Voyage {
    pub fn report(&self, i: usize) -> Option<Report> {
        self.harbors.as_ref()?.reports.get(i).copied().flatten()
    }
    pub fn report_stamp(&self, i: usize) -> Option<(u64, Response)> {
        self.report(i).map(|r| (r.tick, r.response))
    }
    pub fn report_recall(&self, i: usize) -> String {
        let Some(r) = self.report(i) else {
            return String::new();
        };
        let outcome = match r.response {
            Pending => "等待领队决定".into(),
            Declined => "领队暂不派船，有药时可自行回访".into(),
            Expired => "消息已过期".into(),
            Sent => "药船在途".into(),
            Delivered { qty, treated } => format!("药船送达{qty}株，救治{treated}人"),
            Revisited { gifts } => format!("已亲自回访赠药{gifts}株"),
            Resolved => "复访时短缺已缓解".into(),
        };
        format!(
            "第{}步亲见{}号港库存草药{}株，候诊{}人。{}。",
            r.tick,
            r.port + 1,
            r.stock,
            r.queue,
            outcome
        )
    }
    pub fn observe_herbs(&mut self, i: usize, a: &Agent, k: usize, t: u64, gifts: u32) {
        let Some(h) = &mut self.harbors else { return };
        let p = &self.ports[k];
        let (stock, queue) = (p.stock[2], p.patients);
        if let Some(r) = &mut h.reports[i] {
            if r.response == Sent {
                return;
            }
            if r.fresh(t) {
                if r.port == k && matches!(r.response, Pending | Declined) {
                    if gifts > 0 {
                        r.response = Revisited { gifts }
                    } else if !needs(stock, queue, r.limit) {
                        r.response = Resolved
                    }
                }
                return;
            }
        }
        let role = self.callings.as_ref().map(|c| c[i].role);
        let limit = if role == Some(1) || a.mind.nature == "仁慈" {
            8
        } else if role == Some(3) || a.mind.nature == "精明" {
            6
        } else {
            4
        };
        if needs(stock, queue, limit)
            && !h
                .reports
                .iter()
                .flatten()
                .any(|r| r.port == k && (r.fresh(t) || r.response == Sent))
            && h.pharmacy
                .as_ref()
                .and_then(|s| s.route_stamp())
                .map(|s| s.0)
                != Some(k)
            && Mind::allowed_goals(&a.persona).contains(&"助人")
        {
            h.reports[i] = Some(Report {
                port: k,
                tick: t,
                stock,
                queue,
                limit,
                deferred: false,
                response: Pending,
            });
        }
    }
    pub fn review_report(&self, g: &Game, i: usize, tick: u64) -> Option<usize> {
        let r = self.report(i)?;
        let (stock, queue) = self.after_rounds(r.port);
        (r.tick == tick
            && r.response == Pending
            && r.fresh(g.tick)
            && needs(stock, queue, r.limit)
            && Mind::allowed_goals(&g.agents.get(i)?.persona).contains(&"助人"))
        .then_some(r.port)
    }
    pub fn relief_target(&self, i: usize, t: u64) -> Option<usize> {
        self.report(i)
            .filter(|r| r.fresh(t) && r.response == Declined)
            .map(|r| r.port)
    }
    pub fn declined(&self, k: usize, t: u64) -> bool {
        self.harbors.as_ref().is_some_and(|h| {
            h.reports
                .iter()
                .flatten()
                .any(|r| r.port == k && r.deferred && r.fresh(t))
        })
    }
    pub fn expire_reports(&mut self, t: u64) {
        if let Some(h) = &mut self.harbors {
            for r in h.reports.iter_mut().flatten() {
                if matches!(r.response, Pending | Declined) && !r.fresh(t) {
                    r.response = Expired
                }
            }
        }
    }
    pub fn ferry_response(&mut self, k: usize, response: Response) {
        if let Some(h) = &mut self.harbors {
            for r in h.reports.iter_mut().flatten().filter(|r| r.port == k) {
                if r.active() {
                    r.response = response;
                    r.deferred = response == Declined;
                } else if response == Sent {
                    r.deferred = false;
                }
            }
        }
    }
}
