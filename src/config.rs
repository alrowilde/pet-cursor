use std::{fs, path::PathBuf, io::{self, Read}};
use crate::animation::{Action, Clip, Key};
use crate::game_cursor::{GameCursorMode, ParkPose};

pub const ROUND_CAT:usize=0;
pub const CALICO:usize=1;
pub const TIGER:usize=2;
pub const RAT:usize=3;
pub const DRAGON:usize=4;
pub const ROACH:usize=5;
pub const BABY:usize=6;
pub const GOLDEN:usize=7;
pub const PANDA:usize=8;
pub const EAGLE:usize=9;
pub const HEDGEHOG:usize=10;
pub const HAMSTER:usize=11;
pub const STOAT:usize=12;
pub const RED_PANDA:usize=13;
pub const LONG_TAILED_TIT:usize=14;
pub const BEE:usize=15;
pub const COATS:[&str;16]=["Round-headed cat", "Calico cat", "Tiger cub", "Brown pet rat", "Chinese dragon", "Cockroach", "Crawling baby", "Golden retriever", "Giant panda", "Eagle", "Hedgehog", "Roborovski hamster", "White stoat", "Red panda", "Hokkaido long-tailed tit", "Little honeybee"];
pub fn legacy_pet(n:u32)->usize {match n {3=>CALICO,6=>TIGER,7=>RAT,_=>ROUND_CAT}}
#[derive(Clone, Debug)]
pub struct Config {
    pub language: String, pub coat: usize, pub scale: u32, pub volume: u32, pub follow: u32, pub quality: u32,
    pub yarn: bool, pub shake: bool, pub roll: bool, pub idle: bool,
    pub custom: bool, pub strict_mouse: bool, pub game_cursor_mode: GameCursorMode, pub game_cursor_delay: u32, pub park_compact: bool, pub park_pose: ParkPose, pub busy: bool, pub click: bool,
}
impl Default for Config {
    fn default() -> Self { Self { language:"en".into(), coat:0, scale:115, volume:35, follow:100, quality:4, yarn:true, shake:true, roll:true, idle:true, custom:false, strict_mouse:true, game_cursor_mode:GameCursorMode::ScreenBottom, game_cursor_delay:2, park_compact:false, park_pose:ParkPose::Sleep, busy:false, click:true } }
}
pub fn directory() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("pet-cursor")
}
fn bounded_read(path: PathBuf, cap: usize) -> io::Result<String> {
    let mut s=String::new();
    fs::File::open(path)?.take((cap+1) as u64).read_to_string(&mut s)?;
    if s.len()>cap { return Err(io::Error::new(io::ErrorKind::InvalidData,"File too large")); }
    Ok(s)
}
pub fn snap_percent(value: u32, min: u32, max: u32) -> u32 {
    ((value.clamp(min, max) + 2) / 5 * 5).clamp(min, max)
}
impl Config {
    pub fn parse(s: &str) -> Self {
        let mut c=Self::default();
        let mut legacy_hide=false;
        let mut explicit_mode=false;
        for line in s.lines() {
            if let Some((k,v))=line.split_once('=') {
                if k.trim()=="language" { c.language=crate::ui_packs::UiPacks::LANGUAGES[crate::ui_packs::UiPacks::index(v.trim())].0.to_owned(); continue; }
                let n=match v.trim().parse::<u32>() { Ok(n)=>n, Err(_)=>continue };
                match k.trim() {
                    "coat" => c.coat=legacy_pet(n), "pet" => c.coat=if (n as usize)<COATS.len(){n as usize}else{ROUND_CAT}, "scale" => c.scale=snap_percent(n,50,200),
                    "volume" => c.volume=snap_percent(n,0,100), "follow" => c.follow=snap_percent(n,25,200), "quality" => c.quality=match n{0..=2=>2,3=>3,4|5=>4,_=>6},
                    "yarn" => c.yarn=n!=0, "shake" => c.shake=n!=0, "roll" => c.roll=n!=0,
                    "idle" => c.idle=n!=0, "custom" => c.custom=false,
                    "strict_mouse" => c.strict_mouse=n!=0, "hide_cursor" => legacy_hide=n!=0, "game_cursor_mode" => {c.game_cursor_mode=GameCursorMode::from_number(n);explicit_mode=true;}, "game_cursor_delay" => c.game_cursor_delay=n.clamp(1,3), "park_compact" => c.park_compact=n!=0, "park_pose" => c.park_pose=ParkPose::from_number(n), "busy" => c.busy=n!=0, "click" => c.click=n!=0, _=>{}
                }
            }
        }
        if !explicit_mode && legacy_hide { c.game_cursor_mode=GameCursorMode::Hide; }
        c
    }
    pub fn load() -> Self { bounded_read(directory().join("settings.ini"),8192).map(|s|Self::parse(&s)).unwrap_or_default() }
    pub fn save(&self) -> io::Result<()> {
        let dir=directory(); fs::create_dir_all(&dir)?;
        fs::write(dir.join("settings.ini"),format!("language={}\npet={}\nscale={}\nvolume={}\nfollow={}\nquality={}\nyarn={}\nshake={}\nroll={}\nidle={}\ncustom={}\nstrict_mouse={}\ngame_cursor_mode={}\ngame_cursor_delay={}\npark_compact={}\npark_pose={}\nbusy={}\nclick={}\n",
            self.language,self.coat,self.scale,self.volume,self.follow,self.quality,self.yarn as u8,self.shake as u8,self.roll as u8,self.idle as u8,self.custom as u8,self.strict_mouse as u8,self.game_cursor_mode as u32,self.game_cursor_delay,self.park_compact as u8,self.park_pose as u32,self.busy as u8,self.click as u8))
    }
}
// Each row: action, normalized time, vertical lift, tilt (degrees), scale factor.
// Only numerical data is accepted, never scripts, URLs, DLLs or arbitrary filesystem paths.
pub fn parse_clips(s:&str) -> Result<Vec<Clip>,String> {
    let mut clips:Vec<Clip>=Vec::new();
    for (idx,line) in s.lines().enumerate() {
        let line=line.trim(); if line.is_empty() || line.starts_with('#') {continue;}
        let fields:Vec<_>=line.split(',').map(str::trim).collect();
        let err=||format!("Invalid keyframe on line {}",idx+1);
        if fields.len()!=5 {return Err(err());}
        let action=Action::ALL.iter().copied().find(|a|a.key()==fields[0]).ok_or_else(err)?;
        let val=|i:usize| fields[i].parse::<f64>().ok().filter(|v|v.is_finite()).ok_or_else(err);
        let (t,lift,tilt,scale)=(val(1)?,val(2)?,val(3)?,val(4)?);
        if !(0.0..=1.0).contains(&t) || !(-25.0..=25.0).contains(&lift) || !(-45.0..=45.0).contains(&tilt) || !(0.75..=1.25).contains(&scale) {return Err(err());}
        if !clips.iter().any(|c|c.action==action) {clips.push(Clip{action,keys:Vec::new()});}
        let clip=clips.iter_mut().find(|c|c.action==action).unwrap();
        if clip.keys.len()>=64 || clip.keys.last().is_some_and(|k|k.t>=t) {return Err(err());}
        clip.keys.push(Key{t,lift,tilt:tilt.to_radians(),scale});
    }
    for clip in &clips {if clip.keys.len()<2 || clip.keys[0].t!=0.0 || clip.keys.last().unwrap().t!=1.0 {return Err(format!("{}: keyframes must start at 0 and end at 1",clip.action.key()));}}
    Ok(clips)
}
pub const EXAMPLE:&str="# action,time,lift,tilt,scale\n# Example: small hop during meow\nmeow,0,0,0,1\nmeow,0.5,12,-8,1.1\nmeow,1,0,0,1\n";
pub fn load_clips()->Result<Vec<Clip>,String> {
    let path=directory().join("animations.csv");
    match bounded_read(path,65536) {
        Ok(s)=>parse_clips(&s), Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(vec![]), Err(e)=>Err(e.to_string())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn config_bounds(){ let c=Config::parse("coat=99\nscale=0\nfollow=400\nvolume=999");assert_eq!((c.coat,c.scale,c.follow,c.volume),(ROUND_CAT,50,200,100));}
    #[test] fn percentage_steps_and_legacy_values(){
        let c=Config::parse("scale=117\nvolume=38\nfollow=103");
        assert_eq!((c.scale,c.volume,c.follow),(115,40,105));
        for n in 0..=250 {
            for (min,max) in [(50,200),(0,100),(25,200)] {
                let v=snap_percent(n,min,max);
                assert!(v>=min && v<=max && v%5==0);
            }
        }
    }
    #[test] fn new_pet_ids(){assert_eq!(Config::parse("coat=6").coat,TIGER);assert_eq!(Config::parse("coat=7").coat,RAT);assert_eq!(Config::parse("coat=5").coat,ROUND_CAT);assert_eq!(Config::parse("coat=3").coat,CALICO);for i in 0..COATS.len(){assert_eq!(Config::parse(&format!("pet={i}")).coat,i);}}
    #[test] fn quality_preferences(){assert_eq!(Config::parse("coat=2").quality,4);assert_eq!(Config::parse("quality=1").quality,2);assert_eq!(Config::parse("quality=99").quality,6);}
    #[test] fn locale_migration(){assert_eq!(Config::parse("language=uk\npet=15").language,"uk");assert_eq!(Config::parse("language=wrong").language,"en");assert!(!Config::parse("custom=1").custom);}
    #[test] fn game_cursor_migration(){assert_eq!(Config::parse("hide_cursor=0").game_cursor_mode,GameCursorMode::ScreenBottom);assert_eq!(Config::parse("hide_cursor=1").game_cursor_mode,GameCursorMode::Hide);assert_eq!(Config::parse("game_cursor_mode=4\nhide_cursor=1").game_cursor_mode,GameCursorMode::Follow);assert_eq!(Config::parse("game_cursor_mode=99").game_cursor_mode,GameCursorMode::ScreenBottom);}
    #[test] fn parking_options(){let c=Config::parse("game_cursor_mode=5\npark_compact=1\npark_pose=3");assert_eq!(c.game_cursor_mode,GameCursorMode::ScreenBottomRight);assert!(c.park_compact);assert_eq!(c.park_pose,ParkPose::Idle);let defaults=Config::parse("");assert!(!defaults.park_compact);assert_eq!(defaults.park_pose,ParkPose::Sleep);}
    #[test] fn game_delay_bounds(){assert_eq!(Config::parse("").game_cursor_delay,2);assert_eq!(Config::parse("game_cursor_delay=0").game_cursor_delay,1);assert_eq!(Config::parse("game_cursor_delay=9").game_cursor_delay,3);}
    #[test] fn clips(){assert_eq!(parse_clips(EXAMPLE).unwrap().len(),1);assert!(parse_clips("meow,0,NaN,0,1").is_err());assert!(parse_clips("meow,0,0,0,1\nmeow,0,0,0,1").is_err());}
}
pub fn clip_text()->String {bounded_read(directory().join("animations.csv"),65536).unwrap_or_else(|_|EXAMPLE.to_owned())}
pub fn save_clips(s:&str)->Result<Vec<Clip>,String>{
    if s.len()>65536{return Err("Animation file too large".into());}
    let clips=parse_clips(s)?;
    let dir=directory();fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
    fs::write(dir.join("animations.csv"),s).map_err(|e|e.to_string())?;
    Ok(clips)
}
