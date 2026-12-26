use crate::config::Config;
use std::f64::consts::{PI,TAU};
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub enum Action { #[default] Idle, Walk, Run, Left, Right, Both, Stretch, Loading, Roll, Meow, Spin, Fall, Sit, Lie, Sleep, Wake }
impl Action {
    pub const ALL:[Self;16]=[Self::Idle,Self::Walk,Self::Run,Self::Left,Self::Right,Self::Both,Self::Stretch,Self::Loading,Self::Roll,Self::Meow,Self::Spin,Self::Fall,Self::Sit,Self::Lie,Self::Sleep,Self::Wake];
    pub fn key(self)->&'static str { ["idle","walk","run","pawLeft","pawRight","pawBoth","stretch","loading","roll","meow","purr360","spinFall","sit","lieDown","sleep","wake"][self as usize] }
    fn duration(self)->f64 {match self {Self::Left|Self::Right=>0.52,Self::Both=>0.60,Self::Roll=>0.64,Self::Meow=>0.77,Self::Spin=>2.12,Self::Fall=>2.45,Self::Sleep=>5., _=>2.3}}
    fn paw(self)->u8 {match self {Self::Left=>1,Self::Right=>2,Self::Both=>3,_=>0}}
}
#[derive(Clone,Copy,Debug)]
pub struct Key {pub t:f64,pub lift:f64,pub tilt:f64,pub scale:f64}
#[derive(Clone,Debug)]
pub struct Clip{pub action:Action,pub keys:Vec<Key>}
impl Clip {
    pub fn sample(&self,t:f64)->Key {
        let t=t.clamp(0.,1.);
        for pair in self.keys.windows(2) {
            let (a,b)=(pair[0],pair[1]);
            if t<=b.t {let k=(t-a.t)/(b.t-a.t);return Key{t,lift:mix(a.lift,b.lift,k),tilt:mix(a.tilt,b.tilt,k),scale:mix(a.scale,b.scale,k)};}
        }
        *self.keys.last().expect("validated clip")
    }
}
#[derive(Clone,Copy,Debug,Default)]
pub struct Motion {
    pub time:f64,pub phase:f64,pub yaw:f64,pub look:f64,pub speed:f64,pub sit:f64,pub nap:f64,
    pub turn:f64,pub tumble:f64,pub reach:f64,pub voice:f64,pub joy:f64,pub dazed:f64,
    pub windup:f64,pub strike:f64,pub burst:f64,pub paw:u8,pub loading:bool,pub yarn:bool,pub sleeping:bool,
    pub lift:f64,pub extra_tilt:f64,pub extra_scale:f64,
}
#[derive(Default,Clone,Copy)]
pub struct Input {pub x:f64,pub y:f64,pub dt:f64,pub now:f64,pub unit:f64,pub press:u8,pub grab:bool,pub scroll:bool,pub busy:bool,pub volume:bool,pub demo:Option<Action>,pub freeze_heading:bool}
pub struct Frame {pub motion:Motion,pub action:Action,pub hit:u8,pub x:f64,pub y:f64}
fn mix(a:f64,b:f64,k:f64)->f64{a+(b-a)*k}
fn ease(t:f64)->f64{let t=t.clamp(0.,1.);t*t*(3.-2.*t)}
fn angle(a:f64)->f64{(a+PI).rem_euclid(TAU)-PI}
#[derive(Default)]
pub struct Animator {
    x:f64,y:f64,old_x:f64,old_y:f64,ready:bool,activity:f64,energy:f64,dir:f64,reversed:f64,next_shake:f64,shake_reversals:u8,
    phase:f64,gait:f64,rest:f64,sit:f64,yaw:f64,look:f64,heading:f64,
    trick:Option<Action>,sim_time:f64,start:f64,end:f64,hit_played:bool,queued:u8,pending_meow:bool,
}
impl Animator {
    pub fn reset(&mut self){*self=Self::default();}
    fn act(&mut self,a:Action,t:f64){self.trick=Some(a);self.start=self.sim_time;self.end=self.sim_time+a.duration();self.hit_played=false;self.queued=0;self.activity=t;}
    pub fn step(&mut self,i:Input,c:&Config,clips:&[Clip])->Frame{
        let t=i.now;let dt=i.dt.clamp(0.001,0.06);self.sim_time+=dt;let unit=i.unit.max(0.25);
        if !self.ready {self.ready=true;self.x=i.x;self.y=i.y;self.old_x=i.x;self.old_y=i.y;self.activity=t;self.yaw=-0.69;self.heading=-0.69;self.look=self.heading-0.26*self.heading.sin();}
        // Ignore tiny pointer jitter, but accumulate slow movements against the last accepted position.
        let dx=i.x-self.old_x;let dy=i.y-self.old_y;
        let moved=dx.hypot(dy)>=(2.5*unit).max(2.);
        let steer=moved&&!i.freeze_heading;
        if moved||i.press!=0||i.grab{self.old_x=i.x;self.old_y=i.y;}
        let target_x=self.old_x;let target_y=self.old_y;
        if self.sim_time>=self.end || moved && matches!(self.trick,Some(Action::Sleep|Action::Sit|Action::Lie)){
            if matches!(self.trick,Some(Action::Spin|Action::Fall)){
                self.next_shake=t+0.35;self.energy=0.;self.dir=0.;self.shake_reversals=0;
            }
            self.trick=None;
        }
        if steer||i.press!=0||i.grab||i.scroll||i.volume {self.activity=t;}
        self.energy*=(-dt*2.5).exp();
        if t-self.reversed>0.30{self.shake_reversals=0;self.energy=0.;self.dir=0.;}
        if c.shake && steer && !self.trick.is_some_and(|a|a.paw()!=0) && self.trick!=Some(Action::Fall) && dx.abs()>10.*unit && dx.abs()>dy.abs() && t>self.next_shake {
            if self.dir == -dx.signum() && t-self.reversed<0.27 {
                self.shake_reversals=self.shake_reversals.saturating_add(1);
                self.energy+=(dx.abs()/(35.*unit)).min(1.7);
                if self.shake_reversals>=5&&self.energy>4.35{self.act(Action::Fall,t);self.next_shake=t+1.8;self.energy=0.;self.shake_reversals=0;}
                else if self.shake_reversals>=3&&self.energy>1.55&&self.trick!=Some(Action::Spin){self.act(Action::Spin,t);}
            }
            self.dir=dx.signum();self.reversed=t;
        }
        if c.roll && i.scroll && !self.trick.is_some_and(|a|a.paw()!=0) && self.trick!=Some(Action::Roll){self.act(Action::Roll,t);}
        let grab=i.grab&&c.yarn;
        if grab && self.trick.is_some_and(|a|a.paw()!=0)&&self.hit_played{self.trick=None;self.queued=0;}
        if i.press>0{self.queued=i.press.min(3);}
        if self.queued>0 && self.trick.map_or(true,|a|a.paw()==0){
            self.act([Action::Idle,Action::Left,Action::Right,Action::Both][self.queued as usize],t);
        }
        if i.volume{self.pending_meow=true;}
        if self.pending_meow&&self.trick!=Some(Action::Fall)&&!self.trick.is_some_and(|a|a.paw()!=0){self.act(Action::Meow,t);self.pending_meow=false;}
        if let Some(a)=i.demo{self.act(a,t);if a==Action::Wake{self.rest=1.;}}
        let vx=(target_x-self.x)/unit;let vy=(target_y-self.y)/unit;let mut distance=vx.hypot(vy);
        if distance>780.{self.x=target_x;self.y=target_y;distance=0.;}
        let speed=distance*(1.-(-dt*13.).exp())/dt;
        let idle=t-self.activity;
        // A stopped mouse never requests a camera-facing pose. Steer from the
        // accepted pointer displacement, not the lagging cat-to-cursor vector.
        if steer {
            let desired=dx.atan2(dy);
            if angle(desired-self.heading).abs()>0.12 {self.heading=desired;}
        }
        let neck=self.heading-0.26*self.heading.sin();
        let turn_delta=angle(self.heading-self.yaw);
        if turn_delta.abs()<0.002{self.yaw=self.heading;}else{self.yaw+=turn_delta*(1.-(-dt*10.).exp());}
        let head_delta=angle(neck-self.look);
        if head_delta.abs()<0.002{self.look=neck;}else{self.look+=head_delta*(1.-(-dt*18.).exp());}
        self.look=self.yaw+angle(self.look-self.yaw).clamp(-0.84,0.84);
        let rate=(if grab||i.press>0{38.}else{13.})*c.follow as f64/100.;
        let follow=1.-(-dt*rate).exp();self.x=mix(self.x,target_x,follow);self.y=mix(self.y,target_y,follow);
        self.gait=mix(self.gait,(speed/302.).clamp(0.,1.),1.-(-dt*16.).exp());
        let mut a=if c.idle&&idle>5.2{Action::Sleep}else if c.idle&&idle>4.08{Action::Lie}else if c.idle&&idle>1.9{Action::Sit}else if self.gait>0.63{Action::Run}else if self.gait>0.035{Action::Walk}else{Action::Idle};
        if let Some(trick)=self.trick{a=trick;}
        if i.busy&&self.trick.is_none()&&!matches!(a,Action::Sleep|Action::Lie){a=Action::Loading;} if grab&&a.paw()==0{a=Action::Stretch;}
        if self.rest>0.08&&steer&&a!=Action::Stretch&&self.trick.is_none()&&i.demo.is_none(){a=Action::Wake;}
        let down=matches!(a,Action::Sleep|Action::Lie);
        self.rest=(self.rest+(if down{1.12}else{-3.68})*dt).clamp(0.,1.);
        self.sit=(self.sit+(if a==Action::Sit||down{2.45}else{-3.3})*dt).clamp(0.,1.);
        let age=self.sim_time-self.start;let cycle=(age/(self.end-self.start).max(0.001)).clamp(0.,1.);
        let paw=a.paw();let impact=if paw==3{0.28}else{0.24};
        let hit=if paw!=0&&!self.hit_played&&age>=impact{self.hit_played=true;paw}else{0};
        let stroke=ease((age-impact+0.095)/0.095);
        let running=match a {Action::Run=>self.gait.max(0.8),Action::Walk=>self.gait.max(0.22),Action::Spin=>0.45,_=>0.};
        self.phase=(self.phase+dt*(8.+17.*running)*(if running>0.{1.}else{0.}))%TAU;
        let nap=match a {Action::Left|Action::Right|Action::Both=>ease(self.rest)*0.5,Action::Fall=>ease((age-0.84)/0.32)*ease((2.45-age)/0.4),Action::Roll=>0.88*(cycle*PI).sin(),_=>ease(self.rest)};
        let mut m=Motion{time:t,phase:self.phase,yaw:self.yaw,look:self.look,speed:running,sit:ease(self.sit),nap,
            turn:match a{Action::Spin=>TAU*ease(cycle),Action::Fall=>2.*TAU*ease(age/1.07),_=>0.},
            tumble:match a{Action::Roll=>TAU*ease(cycle),Action::Fall=>1.04*nap,_=>0.},
            voice:if a==Action::Meow{(PI*cycle).sin()}else{0.},joy:if a==Action::Spin{(PI*cycle).sin()}else{0.},
            dazed:if a==Action::Fall{nap}else{0.},loading:a==Action::Loading||i.busy&&matches!(a,Action::Sleep|Action::Lie),sleeping:a==Action::Sleep&&!i.busy,
            paw:if a==Action::Stretch{3}else{paw},yarn:a==Action::Stretch,reach:if a==Action::Stretch{1.}else{0.},
            windup:if paw==0{0.}else{ease(age/(impact-0.095))*(1.-stroke)},
            strike:if paw==0{0.}else{stroke*(1.-ease((age-impact-0.10)/0.17))},
            burst:if paw!=0&&age>=impact{(1.-(age-impact)/0.18).clamp(0.,1.)}else{0.},extra_scale:1.,..Motion::default()};
        if c.custom {if let Some(clip)=clips.iter().find(|clip|clip.action==a){let k=clip.sample(if self.trick==Some(a){cycle}else{(t%1.4)/1.4});m.lift=k.lift;m.extra_tilt=k.tilt;m.extra_scale=k.scale;}}
        Frame{motion:m,action:a,hit,x:self.x,y:self.y}
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CursorVisibility { Show, Hold, Hide }

#[derive(Default)]
pub struct CursorFilter {
    hidden_since: Option<f64>,
    busy_since: Option<f64>,
    clear_since: Option<f64>,
    busy: bool,
}
impl CursorFilter {
    pub fn visibility(&mut self, showing:bool, now:f64)->CursorVisibility {
        if showing { self.hidden_since=None;return CursorVisibility::Show; }
        let start=*self.hidden_since.get_or_insert(now);
        if now-start<0.32 { CursorVisibility::Hold } else { CursorVisibility::Hide }
    }
    pub fn busy(&mut self, raw:bool, now:f64)->bool {
        if raw {
            self.clear_since=None;
            let start=*self.busy_since.get_or_insert(now);
            if now-start>=0.15 { self.busy=true; }
        } else {
            self.busy_since=None;
            let start=*self.clear_since.get_or_insert(now);
            if now-start>=0.18 { self.busy=false; }
        }
        self.busy
    }
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn paw_hit_once(){let mut a=Animator::default();let c=Config::default();let mut hits=0;for j in 0..35 {let f=a.step(Input{now:j as f64*0.016,dt:0.016,unit:1.,press:if j==1{1}else{0},..Input::default()},&c,&[]);if f.hit!=0{hits+=1;}}assert_eq!(hits,1);}
 #[test] fn click_survives_slow_frames_and_busy(){
    let mut a=Animator::default();let c=Config::default();let mut hits=0;let mut saw_windup=false;
    for j in 0..22{
        let f=a.step(Input{now:j as f64*0.4,dt:0.06,unit:1.,press:if j==1{1}else{0},busy:true,scroll:j==3,..Input::default()},&c,&[]);
        if f.hit!=0{assert_eq!(f.hit,1);hits+=1;}
        if f.motion.windup>0.5{saw_windup=true;}
    }
    assert!(saw_windup);assert_eq!(hits,1);
 }
 #[test] fn rapid_clicks_complete_without_restart(){
    let mut a=Animator::default();let c=Config::default();let mut hits=Vec::new();
    for j in 0..100{
        let f=a.step(Input{now:j as f64*0.016,dt:0.016,unit:1.,press:match j{1=>1,5=>2,_=>0},..Input::default()},&c,&[]);
        if f.hit!=0{hits.push(f.hit);}
    }
    assert_eq!(hits,vec![1,2]);
 }
 #[test] fn click_wakes_sleeping_cat(){
    let mut a=Animator::default();let c=Config::default();
    for j in 0..400{a.step(Input{now:j as f64*0.016,dt:0.016,unit:1.,..Input::default()},&c,&[]);}
    let f=a.step(Input{now:6.4,dt:0.016,unit:1.,press:3,..Input::default()},&c,&[]);
    assert_eq!(f.action,Action::Both);assert_eq!(f.motion.paw,3);
 }
 #[test] fn stationary_heading_is_kept_in_all_quadrants(){
    let c=Config::default();
    for (x,y) in [(120.,80.),(-120.,80.),(120.,-80.),(-120.,-80.)] {
        let mut a=Animator::default();
        a.step(Input{dt:0.016,unit:1.,..Input::default()},&c,&[]);
        a.step(Input{x,y,now:0.016,dt:0.016,unit:1.,..Input::default()},&c,&[]);
        let wanted=x.atan2(y);
        let mut last=0.;
        for j in 2..500{
            let f=a.step(Input{x,y,now:j as f64*0.016,dt:0.016,unit:1.,freeze_heading:true,busy:j%4==0,..Input::default()},&c,&[]);
            last=f.motion.yaw;
            if j>120{assert!(angle(last-wanted).abs()<0.005);}
        }
        assert!(angle(last-wanted).abs()<0.005);
        let f=a.step(Input{x:x+25.,y:y-15.,now:8.1,dt:0.016,unit:1.,freeze_heading:true,press:1,..Input::default()},&c,&[]);
        assert!(angle(f.motion.yaw-wanted).abs()<0.005);
        assert_eq!(f.action,Action::Left);
    }
 }
 #[test] fn hidden_cursor_does_not_reset_pose(){
    let mut filter=CursorFilter::default();let mut a=Animator::default();let c=Config::default();
    let mut last=0.;
    for j in 0..400 {let f=a.step(Input{x:30.,y:20.,dt:0.016,now:j as f64*0.016,unit:1.,..Input::default()},&c,&[]);last=f.motion.yaw;}
    for j in 0..12{
        let t=6.5+j as f64*0.6;
        assert_eq!(filter.visibility(false,t),CursorVisibility::Hold);
        assert_eq!(filter.visibility(false,t+0.4),CursorVisibility::Hide);
        assert_eq!(filter.visibility(true,t+0.5),CursorVisibility::Show);
        let f=a.step(Input{x:30.,y:20.,dt:0.016,now:t+0.5,unit:1.,..Input::default()},&c,&[]);
        assert_eq!(f.action,Action::Sleep);assert!((f.motion.yaw-last).abs()<0.001);
    }
 }
 #[test] fn transient_busy_and_jitter(){
    let mut filter=CursorFilter::default();let mut a=Animator::default();let c=Config::default();
    for j in 0..450{
        let now=j as f64*0.016;let busy=filter.busy(j%4==0,now);
        assert!(!busy);
        let f=a.step(Input{x:10.+(j%2) as f64,y:20.,dt:0.016,now,unit:1.,busy,..Input::default()},&c,&[]);
        assert!((f.motion.yaw+0.69).abs()<0.001);
        if j>390{assert_eq!(f.action,Action::Sleep);}
    }
 }
 #[test] fn brief_cursor_hide_is_held(){
    let mut f=CursorFilter::default();
    assert_eq!(f.visibility(true,0.),CursorVisibility::Show);
    for j in 0..20{let t=j as f64*0.3+0.1;assert_eq!(f.visibility(false,t),CursorVisibility::Hold);assert_eq!(f.visibility(true,t+0.1),CursorVisibility::Show);}
 }
 #[test] fn sustained_busy_debounce(){
    let mut f=CursorFilter::default();
    assert!(!f.busy(true,0.));assert!(f.busy(true,0.16));
    assert!(f.busy(false,0.2));assert!(!f.busy(false,0.4));
 }
 #[test] fn sleep_and_wake(){let mut a=Animator::default();let c=Config::default();let mut f=a.step(Input{unit:1.,dt:0.016,..Input::default()},&c,&[]);for j in 1..400{f=a.step(Input{unit:1.,dt:0.016,now:j as f64*0.016,..Input::default()},&c,&[]);}assert_eq!(f.action,Action::Sleep);assert_eq!(a.step(Input{x:10.,unit:1.,dt:0.016,now:6.5,..Input::default()},&c,&[]).action,Action::Wake);}
}
