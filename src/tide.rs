//! Deterministic log replay. Each turn has one fixed tide, including after reload.
use super::*;
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub(super) struct Board{
    pub turn:usize, pub depth:usize, pub life:u8, pub tide:u8, pub pearls:u8,
    pub site:usize,pub level:u8,pub roles:[usize;2], pub phase:u32
}
impl Board{
    pub fn new(seed:u32,site:usize,level:u8,roles:[usize;2])->Self{
        let mut b=Self{turn:0,depth:0,life:10,tide:0,pearls:0,site,level,roles,phase:hash(seed^((site+7) as u32))};
        b.update();b
    }
    fn update(&mut self){
        self.tide=1+((self.phase.rotate_left(self.turn as u32*5)%3) as u8);
    }
    pub fn advance(&mut self,m:u8)->bool{
        if self.life==0 || self.depth>=3{return false;}
        match m {
            0=>self.life=(self.life+1).min(10),
            1=>{self.life=self.life.saturating_sub(self.tide);self.pearls+=2;}
            _=>return false,
        }
        self.depth+=1;
        self.turn+=1;
        self.update();
        true
    }
    pub fn options(&self)->Vec<Value>{
        (0..=1).filter_map(|m|{
            let mut b=self.clone();
            b.advance(m).then(||json!({"id":m,"life":b.life,"pearls":b.pearls}))
        }).collect()
    }
}
#[test]
fn three_forks_trade_safety_for_pearls(){
    let mut b=Board::new(741,2,2,[3,4]);
    let mut other=b.clone();
    for _ in 0..3 {assert!(b.advance(0)&&other.advance(1));}
    assert_eq!((b.life,b.pearls),(10,0));
    assert!(other.life<10 && other.pearls==6);
    assert!(!b.advance(0));
}
