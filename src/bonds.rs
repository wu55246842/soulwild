use crate::{sim::Game, voyage::Voyage};
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
pub struct Letter {
    pub choice: Option<u8>,
    pub tick: u64,
    pub source: u8,
    pub recipient: usize,
    pub fulfilled: bool,
}
// A relationship has a first request, a later callback, a delivery destination and a witness.
pub const THREADS: [(u8, u8, usize, usize); 6] = [
    (7, 12, 2, 1),
    (4, 14, 4, 0),
    (2, 10, 1, 1),
    (3, 11, 3, 2),
    (1, 9, 0, 0),
    (8, 16, 0, 2),
];
impl Voyage {
    pub fn correspond(&mut self, g: &mut Game, id: usize, choice: u8) -> bool {
        let Some(&(source, _, _, traveler)) = THREADS.get(id) else {
            return false;
        };
        if choice > 1 || self.event <= source || self.letters[id].choice.is_some() {
            return false;
        }
        if choice == 0 {
            if self.pledges.is_some()
                && self
                    .contracts
                    .current
                    .as_ref()
                    .is_some_and(|d| d.agent == traveler && d.island == THREADS[id].2)
            {
                return false;
            }
            self.letters[id] = Letter {
                source,
                recipient: traveler,
                choice: Some(choice),
                tick: g.tick,
                fulfilled: false,
            };
        } else {
            let cost = crate::pledges::FEE[id];
            if self.ledger.gold < cost {
                return false;
            }
            self.ledger.gold -= cost;
            self.letters[id] = Letter {
                source,
                recipient: traveler,
                choice: Some(choice),
                tick: g.tick,
                fulfilled: true,
            };
            self.ports[THREADS[id].2].trust += 3;
            self.people[traveler].xp += 1;
        }
        if let Some(book) = &mut self.pledges {
            book.entries[id].signed = Some(choice);
            book.entries[id].event = self.event;
            book.version += 1;
        }
        true
    }
    pub fn on_delivery(&mut self, agent: usize, port: usize) {
        for (id, &(_, _, k, traveler)) in THREADS.iter().enumerate() {
            let letter = &mut self.letters[id];
            if letter.choice != Some(0) || letter.fulfilled || agent != traveler || port != k {
                continue;
            }
            letter.fulfilled = true;
            self.ports[port].trust += 8;
            let p = &mut self.people[traveler];
            p.xp += 3;
            match id {
                0 => {
                    p.trust[2] += 6;
                    self.people[2].trust[1] += 6;
                }
                1 => {
                    self.charts += 1;
                    p.lamp += 1;
                }
                2 => {
                    self.ports[1].clinic = true;
                    self.garden = true;
                }
                3 => {
                    self.ledger.wood += 2;
                    p.armor += 2;
                }
                4 => {
                    self.debt = self.debt.saturating_sub(5);
                    self.ledger.ore += 1;
                }
                5 => {
                    self.mentor = true;
                    p.rope += 1;
                }
                _ => unreachable!(),
            }
        }
    }
    pub fn threads(&self) -> Vec<serde_json::Value> {
        THREADS.iter().enumerate().map(|(id,&(source,callback,port,agent))|{
            let letter=&self.letters[id];
            serde_json::json!({"source":source,"callback":callback,"port":port,"agent":agent,
              "opened":self.event>source,"answer":letter.choice,"fulfilled":letter.fulfilled,"tick":letter.tick,
              "returnEvent":crate::pledges::RETURN[id],"fee":crate::pledges::FEE[id],
              "state":self.pledges.as_ref().map(|p|p.entries[id].status()),
              "voluntary":self.pledges.as_ref().is_some_and(|p|if letter.choice.is_some(){p.entries[id].event>callback}else{self.event>callback}),
              "outcome":self.choice(callback),"origin":self.choice(source)})
        }).collect()
    }
}
