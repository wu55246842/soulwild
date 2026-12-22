//! A second visit for each choice actually made this season, after the ending.
//! A witness can return to perform real work or the fleet can send its own stores.
use super::*;
use crate::climate::DAY;
// chapter event, choice, island, witness, cargo, quantity, task, actions, trust.
const RETURNS: [[usize; 9]; 51] = [
    [1, 0, 0, 0, 0, 3, 0, 1, 2],
    [1, 1, 0, 2, 1, 1, 1, 2, 3],
    [2, 0, 1, 1, 2, 2, 2, 1, 4],
    [2, 1, 1, 1, 0, 2, 0, 2, 3],
    [3, 0, 0, 2, 3, 1, 1, 1, 3],
    [3, 1, 0, 2, 1, 2, 0, 1, 4],
    [4, 0, 0, 0, 1, 1, 5, 1, 4],
    [4, 1, 0, 0, 0, 2, 4, 1, 2],
    [5, 0, 3, 1, 0, 3, 0, 2, 4],
    [5, 1, 3, 2, 2, 1, 1, 2, 2],
    [6, 0, 0, 0, 3, 1, 3, 2, 2],
    [6, 1, 0, 2, 1, 2, 3, 1, 4],
    [7, 0, 1, 1, 2, 1, 2, 2, 3],
    [7, 1, 0, 2, 3, 2, 3, 1, 4],
    [7, 2, 0, 1, 0, 2, 4, 2, 3],
    [7, 3, 1, 2, 1, 2, 4, 1, 3],
    [8, 0, 3, 0, 0, 2, 5, 1, 3],
    [8, 1, 0, 1, 2, 2, 0, 2, 4],
    [9, 0, 2, 2, 1, 2, 3, 2, 4],
    [9, 1, 0, 0, 0, 3, 4, 1, 4],
    [10, 0, 1, 1, 1, 1, 2, 1, 3],
    [10, 1, 1, 1, 2, 2, 0, 2, 4],
    [11, 0, 3, 2, 3, 2, 4, 2, 4],
    [11, 1, 3, 2, 1, 3, 1, 2, 3],
    [12, 0, 2, 1, 0, 2, 2, 1, 2],
    [12, 1, 2, 2, 2, 1, 3, 1, 3],
    [13, 0, 3, 2, 2, 2, 1, 1, 4],
    [13, 1, 3, 0, 0, 3, 5, 1, 2],
    [14, 0, 4, 0, 3, 2, 4, 1, 4],
    [14, 1, 4, 0, 1, 1, 5, 1, 2],
    [15, 0, 2, 2, 0, 3, 3, 1, 4],
    [15, 1, 2, 1, 2, 2, 2, 2, 4],
    [16, 0, 3, 1, 0, 2, 2, 1, 4],
    [16, 1, 4, 0, 1, 2, 5, 2, 4],
    [17, 0, 3, 1, 0, 2, 0, 2, 3],
    [17, 1, 3, 0, 2, 2, 5, 2, 3],
    [18, 0, 3, 2, 1, 2, 1, 2, 4],
    [18, 1, 2, 2, 3, 2, 3, 2, 4],
    [19, 0, 0, 1, 2, 3, 2, 2, 4],
    [19, 1, 1, 0, 0, 3, 2, 1, 3],
    [20, 0, 4, 0, 1, 2, 5, 1, 4],
    [20, 1, 4, 0, 3, 1, 4, 2, 4],
    [21, 0, 1, 1, 0, 3, 4, 1, 4],
    [21, 1, 2, 2, 3, 2, 4, 2, 3],
    [22, 0, 4, 0, 2, 1, 5, 1, 3],
    [22, 1, 3, 2, 3, 1, 1, 2, 4],
    [23, 0, 4, 2, 3, 3, 3, 1, 4],
    [23, 1, 4, 1, 0, 3, 4, 2, 3],
    [24, 0, 0, 2, 3, 2, 1, 2, 4],
    [24, 1, 1, 1, 2, 3, 0, 1, 4],
    [24, 2, 4, 0, 0, 3, 5, 1, 4],
];
const WORK: [&str; 6] = ["food", "wood", "herb", "ore", "fish", "ruin"];
const AIMS: [&str; 6] = ["采果", "伐木", "采药", "采矿", "钓鱼", "探险"];
const LIMIT: u64 = 6;
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Echoes {
    entries: Vec<Visit>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Visit {
    topic: usize,
    started: u64,
    accepted: Option<u64>,
    // 0 waiting 1 working 2 direct transfer 3 witness success 4 expired 5 waived.
    status: usize,
    actions: Vec<(u64, u32)>,
    end: Option<u64>,
    trust: i32,
}
impl Echoes {
    pub(super) fn empty(&self) -> bool {
        self.entries.is_empty()
    }
    fn active(&self) -> Option<&Visit> {
        self.entries.last().filter(|x| x.status <= 1)
    }
    pub(super) fn valid(&self, v: &Voyage, g: &Game) -> bool {
        if self.empty() {
            return true;
        }
        if g.schema < 46 || v.ending.is_none() || self.entries.len() > 24 || !v.has_island_council()
        {
            return false;
        }
        let mut next = 0;
        for (i, x) in self.entries.iter().enumerate() {
            let Some(&[e, c, k, who, _, _, task, count, trust]) = RETURNS.get(x.topic) else {
                return false;
            };
            let Some(old) = v.history.get(i) else {
                return false;
            };
            if e != i + 1
                || usize::from(old.choice) != c
                || !old.witnesses.contains(&(who as u32 + 1))
                || x.started % DAY != 0
                || x.started > g.tick
                || x.started < next
                || x.started <= v.history.last().unwrap().tick
                || x.status > 5
                || x.actions.len() > count
                || x.trust < 0
                || x.trust > trust as i32
                || x.status != 3 && x.trust != 0
            {
                return false;
            }
            let end = x.started + LIMIT * DAY;
            if (x.status < 2) != x.end.is_none()
                || x.end.is_some_and(|t| {
                    t < x.started || t > end || t > g.tick || (t == end) != (x.status == 4)
                })
                || x.status < 2 && (g.tick >= end || i + 1 != self.entries.len())
                || x.accepted
                    .is_some_and(|a| a < x.started || a >= end || a > x.end.unwrap_or(g.tick))
                || (matches!(x.status, 1 | 3) && x.accepted.is_none())
                || matches!(x.status, 0 | 2) && x.accepted.is_some()
                || x.accepted.is_none() && !x.actions.is_empty()
                || (x.status == 3) != (x.actions.len() == count)
                || x.status == 3 && x.end != x.actions.last().map(|a| a.0)
            {
                return false;
            }
            let mut prev = x.accepted.unwrap_or(x.started);
            for &(t, id) in &x.actions {
                if t <= prev
                    || t > x.end.unwrap_or(g.tick)
                    || t >= end
                    || !g.map.sites.iter().any(|s| {
                        s.id == id && usize::from(s.island) == k + 1 && s.kind == WORK[task]
                    })
                {
                    return false;
                }
                prev = t
            }
            next = x.end.unwrap_or(g.tick) / DAY * DAY + DAY;
        }
        true
    }
    pub(super) fn dawn(&mut self, v: &Voyage, t: u64) {
        if v.ending.is_none() || !v.history.last().is_some_and(|r| r.tick < t) {
            return;
        }
        if let Some(x) = self.entries.last_mut() {
            if x.status <= 1 {
                if t >= x.started + LIMIT * DAY {
                    x.status = 4;
                    x.end = Some(t)
                }
                return;
            }
            if x.end.unwrap() >= t {
                return;
            }
        }
        let Some(r) = v.history.get(self.entries.len()) else {
            return;
        };
        if let Some(topic) = RETURNS
            .iter()
            .position(|a| a[0] == r.event as usize && a[1] == r.choice as usize)
        {
            // Older receipts can lack a witness. Do not invent a past encounter.
            if !r.witnesses.contains(&(RETURNS[topic][3] as u32 + 1)) {
                return;
            }
            self.entries.push(Visit {
                topic,
                started: t,
                accepted: None,
                status: 0,
                actions: Vec::new(),
                end: None,
                trust: 0,
            });
        }
    }
    fn can(a: &Agent, task: usize) -> bool {
        Mind::allowed_goals(&a.persona).contains(&AIMS[task])
    }
    pub(super) fn info(&self, g: &Game) -> serde_json::Value {
        let eligible = self.active().map(|x| {
            let [_, _, k, who, _, _, task, ..] = RETURNS[x.topic];
            [
                Self::can(&g.agents[who], task),
                g.map
                    .sites
                    .iter()
                    .any(|s| s.island as usize == k + 1 && s.kind == WORK[task]),
            ]
        });
        serde_json::json!({"rules":RETURNS.to_vec(),"eligible":eligible,"days":LIMIT})
    }
    pub(super) fn recall(&self, i: usize) -> String {
        let Some(x) = self.entries.iter().rev().find(|x| RETURNS[x.topic][3] == i) else {
            return String::new();
        };
        let [e, c, k, _, _, _, task, goal, ..] = RETURNS[x.topic];
        format!(
            "第{e}封信选项{}的后续在第{}岛，{}。我的{}进度{}/{goal}。",
            c + 1,
            k + 1,
            ["未答复", "已应邀", "已调货", "已办妥", "已过期", "已谢绝"][x.status],
            AIMS[task],
            x.actions.len()
        )
    }
}
impl Voyage {
    pub(crate) fn echo_target(&self, a: &Agent, map: &Map, t: u64) -> Option<usize> {
        let x = self.living.as_ref()?.echoes.active()?;
        let [_, _, k, who, _, _, task, ..] = RETURNS[x.topic];
        if x.status != 1
            || a.id != who as u32 + 1
            || t >= x.started + LIMIT * DAY
            || a.wary()
            || a.energy < 35
            || a.hp < 75
            || a.priority.is_some()
            || !Echoes::can(a, task)
            || a.focus(map).is_some()
            || a.persona.prompt.contains('再')
            || a.persona.prompt.to_lowercase().contains(" then ")
        {
            return None;
        }
        map.sites
            .iter()
            .enumerate()
            .filter(|(_, s)| s.kind == WORK[task] && s.island as usize == k + 1 && s.ready <= t)
            .min_by_key(|(_, s)| crate::world::distance(a.pos, s.pos))
            .map(|(i, _)| i)
    }
    pub(super) fn accept_echo(
        &mut self,
        g: &Game,
        topic: usize,
        choice: usize,
        expected: usize,
    ) -> bool {
        if self.ending.is_none() || !self.may_settle() {
            return false;
        }
        let l = self.living.as_mut().unwrap();
        let Some(x) = l.echoes.entries.last_mut() else {
            return false;
        };
        if x.topic != topic
            || x.status > 1
            || x.status != expected
            || g.tick >= x.started + LIMIT * DAY
        {
            return false;
        }
        let [_, _, k, who, item, qty, task, ..] = RETURNS[topic];
        match choice {
            0 if x.status == 0 => {
                let available = match item {
                    0 => &mut self.ledger.food,
                    1 => &mut self.ledger.wood,
                    2 => &mut self.ledger.herb,
                    _ => &mut self.ledger.ore,
                };
                let p = &mut self.ports[k];
                if *available < qty as u32 || p.stock[item] + qty as u32 > 80 {
                    return false;
                }
                *available -= qty as u32;
                p.stock[item] += qty as u32;
                l.towns[k].quote(p);
                x.status = 2;
                x.end = Some(g.tick)
            }
            1 if x.status == 0
                && Echoes::can(&g.agents[who], task)
                && g.map
                    .sites
                    .iter()
                    .any(|s| s.kind == WORK[task] && s.island as usize == k + 1) =>
            {
                x.status = 1;
                x.accepted = Some(g.tick)
            }
            2 => {
                x.status = 5;
                x.end = Some(g.tick)
            }
            _ => return false,
        }
        true
    }
    pub(crate) fn log_echo(&mut self, i: usize, site: &Site, a: &Agent, t: u64) {
        let Some(x) = self
            .living
            .as_mut()
            .and_then(|l| l.echoes.entries.last_mut())
        else {
            return;
        };
        if x.status != 1
            || t >= x.started + LIMIT * DAY
            || x.actions.last().map_or(x.accepted.unwrap(), |a| a.0) >= t
        {
            return;
        }
        let [_, _, k, who, _, _, task, goal, trust] = RETURNS[x.topic];
        if who != i
            || site.kind != WORK[task]
            || site.island as usize != k + 1
            || !Echoes::can(a, task)
        {
            return;
        }
        x.actions.push((t, site.id));
        if x.actions.len() == goal {
            let p = &mut self.ports[k];
            let before = p.trust;
            p.goodwill(trust as i32);
            x.trust = p.trust - before;
            x.status = 3;
            x.end = Some(t);
            self.people[i].xp = (self.people[i].xp + 1).min(59999);
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::{calling::Calling, storage};
    fn reload(g: &Game) -> Game {
        storage::decode(&serde_json::to_vec(g).unwrap()).unwrap()
    }
    fn visit(g: &Game) -> &Visit {
        g.voyage
            .as_ref()
            .unwrap()
            .living
            .as_ref()
            .unwrap()
            .echoes
            .entries
            .last()
            .unwrap()
    }
    fn choose(g: &mut Game, choice: usize, expected: usize) -> bool {
        g.speed = 0;
        let topic = visit(g).topic;
        let mut v = g.voyage.take().unwrap();
        let ok = v.enterprise(
            g,
            Order::Revisit {
                topic,
                choice,
                expected,
                tick: g.tick,
            },
        );
        g.voyage = Some(v);
        ok
    }
    pub(in crate::living) fn story(route: u8, seed: u32) -> Game {
        let mut g = Game::new(seed);
        g.schema = storage::LATEST;
        let mut v = Voyage::new("signals".into(), true, 1);
        v.callings = Some([0, 1, 2].map(Calling::new));
        v.harbors = Some(Default::default());
        v.start_living(&g);
        assert!(v.start_villages(&g) && v.start_society(&g));
        g.voyage = Some(v);
        for e in 1..=24 {
            while !g.voyage.as_ref().unwrap().waiting {
                g.step();
                assert!(g.tick < 7000)
            }
            let mut v = g.voyage.take().unwrap();
            assert_eq!(v.event, e);
            v.autopilot_challenge(&mut g);
            let choice = match e {
                3 if route == 3 => 0,
                7 => route,
                24 => [0, 2, 1, 2][route as usize],
                _ => route % 2,
            };
            if !v.allowed(choice, &g) {
                v.borrow(choice);
            }
            assert!(
                v.resolve(&mut g, v.revision, choice, format!("visit-{e}")),
                "route {route} event {e} choice {choice}"
            );
            g.voyage = Some(v);
        }
        while g.tick % DAY != 0
            || g.voyage
                .as_ref()
                .unwrap()
                .living
                .as_ref()
                .unwrap()
                .echoes
                .empty()
        {
            g.step();
            assert!(g.tick < 8000)
        }
        reload(&g)
    }
    #[test]
    fn echoes_constraints() {
        let base = story(0, 741);
        let mut bad = base.clone();
        bad.agents[0].persona.prompt = "不要采果".into();
        assert!(!choose(&mut bad, 1, 0));
        let mut bad = base.clone();
        bad.voyage.as_mut().unwrap().ledger.food = 0;
        assert!(!choose(&mut bad, 0, 0));
        bad.voyage.as_mut().unwrap().ledger.food = 5;
        bad.voyage.as_mut().unwrap().ports[0].stock[0] = 80;
        assert!(!choose(&mut bad, 0, 0));
        for mode in 0..2 {
            let mut denied = base.clone();
            denied.speed = 0;
            let mut v = denied.voyage.take().unwrap();
            assert!(v.enterprise(
                &mut denied,
                Order::Govern {
                    tick: base.tick,
                    mode
                }
            ));
            denied.voyage = Some(v);
            for c in 0..3 {
                assert!(!choose(&mut denied, c, 0))
            }
        }
        let mut g = base.clone();
        assert!(choose(&mut g, 1, 0));
        assert!(!choose(&mut g, 2, 0));
        assert!(choose(&mut g, 2, 1));
        assert_eq!(visit(&reload(&g)).status, 5);
        for invite in [false, true] {
            let mut g = base.clone();
            if invite {
                assert!(choose(&mut g, 1, 0));
                g.agents[0].persona.prompt = "不要采果".into();
            }
            for _ in 0..LIMIT * DAY {
                g.step()
            }
            let mut g = reload(&g);
            assert_eq!(visit(&g).status, 4);
            assert!(visit(&g).actions.is_empty());
            assert!(!choose(&mut g, 2, 1));
            let mut edited = json!(g);
            for (field, value) in [("topic", 1), ("status", 1), ("trust", 2), ("end", 0)] {
                edited["voyage"]["living"]["echoes"]["entries"][0][field] = json!(value);
                assert!(storage::decode(&serde_json::to_vec(&edited).unwrap()).is_err());
                edited = json!(g);
            }
            for _ in 0..DAY {
                g.step()
            }
            assert_eq!(visit(&reload(&g)).topic, 2)
        }
    }
    #[test]
    fn echoes_after_actual_endings() {
        let long = std::env::var("SW_MATRIX").as_deref() == Ok("long");
        let mut cases = vec![json!(null); 51];
        for (route, seed) in [(0, 741), (1, 19), (2, 49283), (3, 881)] {
            if !long && route > 0 {
                break;
            }
            let mut g = story(route, seed);
            let mut topics = vec![];
            for step in 0..if long { 24 } else { 2 } {
                let x = visit(&g);
                assert_eq!(x.status, 0);
                let i = x.topic;
                let rule = RETURNS[i];
                let [event, origin, k, who, item, qty, _, count, _] = rule;
                let v = g.voyage.as_ref().unwrap();
                assert_eq!(event, step + 1);
                assert_eq!(v.choice(event as u8), Some(origin as u8));
                topics.push(i);
                if cases[i].is_null() {
                    let mut branch = g.clone();
                    let w = branch.voyage.as_mut().unwrap();
                    w.ledger.food += 4;
                    w.ledger.wood += 4;
                    w.ledger.herb += 4;
                    w.ledger.ore += 4;
                    let original = w.ports[k].stock[item];
                    assert!(choose(&mut branch, 0, 0));
                    assert!(!choose(&mut branch, 0, 0));
                    let supplied = reload(&branch);
                    assert_eq!(visit(&supplied).status, 2);
                    assert_eq!(
                        supplied.voyage.as_ref().unwrap().ports[k].stock[item],
                        original + qty as u32
                    );
                    let mut agent = g.clone();
                    let tally = |w: &Voyage| {
                        let p = &w.living.as_ref().unwrap().people[who];
                        (w.people[who].xp as i32)
                            - p.mastered.iter().sum::<u32>() as i32
                            - 3 * p.honors.iter().sum::<u32>() as i32
                    };
                    let xp = tally(v);
                    assert!(choose(&mut agent, 1, 0), "missing site for {i}");
                    assert!(!choose(&mut agent, 0, 1));
                    agent = reload(&agent);
                    for _ in 0..LIMIT * DAY {
                        agent.step();
                        if visit(&agent).status != 1 {
                            break;
                        }
                    }
                    let agent = reload(&agent);
                    let y = visit(&agent);
                    if y.status == 3 {
                        assert_eq!(tally(agent.voyage.as_ref().unwrap()), xp + 1);
                        assert_eq!(y.actions.len(), count);
                        cases[i] = json!({"seed":seed,"rule":rule,"visit":y,"shipped":qty});
                    } else {
                        println!("MISSED {route} {i} {y:?}")
                    }
                }
                assert!(choose(&mut g, 2, 0));
                assert!(!choose(&mut g, 2, 0));
                for _ in 0..DAY {
                    g.step()
                }
                g = reload(&g);
            }
            println!(
                "ECHOES {}",
                json!({"seed":seed,"route":route,"topics":topics,"samples":cases})
            );
        }
        if long {
            assert!(
                cases.iter().all(|x| !x.is_null()),
                "{:?}",
                cases
                    .iter()
                    .enumerate()
                    .filter(|(_, x)| x.is_null())
                    .map(|(i, _)| i)
                    .collect::<Vec<_>>()
            )
        }
    }
}
