use crate::animation::Action;
use crate::config::{ROUND_CAT,CALICO,RAT,TIGER,HAMSTER,LONG_TAILED_TIT};
use std::ptr::null_mut;
#[link(name="winmm")]
extern "system" {fn PlaySoundW(sound:*const u16,module:*mut std::ffi::c_void,flags:u32)->i32;}
const WAVS:[&[u8];11]=[
 include_bytes!("../assets/meow.wav"),include_bytes!("../assets/chirp.wav"),include_bytes!("../assets/pat.wav"),
 include_bytes!("../assets/tap.wav"),include_bytes!("../assets/both.wav"),include_bytes!("../assets/rub.wav"),
 include_bytes!("../assets/drop.wav"),include_bytes!("../assets/roll.wav"),include_bytes!("../assets/fall.wav"),
 include_bytes!("../assets/purr.wav"),include_bytes!("../assets/sleep.wav")];
pub struct Sound{samples:Vec<Vec<u8>>,volume:u32,previous:Action,last_sleep:f64,sleep_start:f64,last_hit:f64}
impl Sound {
 pub fn new(volume:u32)->Self{let mut s=Self{samples:Vec::new(),volume:0,previous:Action::Idle,last_sleep:-10.,sleep_start:0.,last_hit:-10.};s.set_volume(volume);s}
 pub fn set_volume(&mut self,volume:u32){
  self.stop();self.volume=volume.min(100);self.samples=WAVS.iter().map(|data|{
   let mut b=data.to_vec();
   if b.len()>=44&&&b[0..4]==b"RIFF"&&&b[36..40]==b"data"&&b[34..36]==[16,0] {
    for pair in b[44..].chunks_exact_mut(2){let v=i16::from_le_bytes([pair[0],pair[1]]) as i32*self.volume as i32/100;pair.copy_from_slice(&(v as i16).to_le_bytes());}
   }
   b
  }).collect();
 }
 fn play(&self,n:usize){if self.volume==0{return;}if let Some(b)=self.samples.get(n){unsafe{PlaySoundW(b.as_ptr().cast(),null_mut(),0x0001|0x0002|0x0004);}}}
 pub fn suspend(&self){unsafe{PlaySoundW(std::ptr::null(),null_mut(),0);}}
 pub fn stop(&mut self){self.suspend();self.previous=Action::Idle;}
 pub fn step(&mut self,a:Action,hit:u8,t:f64,coat:usize){
  if a!=self.previous{
   if matches!(self.previous,Action::Sleep|Action::Spin|Action::Roll){self.stop();}
   if self.previous==Action::Stretch&&a!=Action::Fall{self.play(6);}
   match a{Action::Stretch=>self.play(5),Action::Fall=>self.play(8),Action::Roll=>self.play(7),Action::Spin=>{if matches!(coat,ROUND_CAT|CALICO){self.play(9);}},Action::Meow=>{if matches!(coat,ROUND_CAT|CALICO|TIGER){self.play(0);}else if matches!(coat,RAT|HAMSTER|LONG_TAILED_TIT){self.play(1);}},Action::Sleep=>{self.sleep_start=t;self.last_sleep=t-4.;},_=>{}}
   self.previous=a;
  }
  if matches!(coat,ROUND_CAT|CALICO)&&a==Action::Sleep&&t-self.last_sleep>3.5&&t-self.sleep_start<14.{self.last_sleep=t;self.play(10);}
  if hit>0&&t-self.last_hit>0.105{self.last_hit=t;self.play((hit+1) as usize);}
 }
}
impl Drop for Sound{fn drop(&mut self){self.stop();}}
