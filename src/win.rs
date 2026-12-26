// Native Win32 overlay, tray, raw input and rendering. Settings run on the Slint main thread.
use crate::{animation::{Action,Animator,Input,Clip,CursorFilter,Motion},config::{self,Config},render::{Renderer,W,H,X0,Y0,samples_for,resolve},sound::Sound,input::{MouseEvents,PointerGate,ButtonFilter,decode_mouse,paw_for}};
use crate::settings::{Command, UiBridge};
use crate::game_cursor::{CaptureProbe, GameCursorGate, GameCursorMode, ParkPose, Rect, cursor_visible, parking_area, parking_position, parking_size};
use std::{sync::mpsc::Receiver,cell::RefCell,ffi::c_void,mem::{size_of,zeroed},ptr::{null,null_mut},time::Instant};
type Handle=*mut c_void;type Hwnd=Handle;type Lresult=isize;
const WM_COMMAND:u32=0x111;const WM_TIMER:u32=0x113;const WM_INPUT:u32=0xff;const WM_CLOSE:u32=0x10;const WM_TRAY:u32=0x8001;
const LAYERED:u32=0x80000;const TOPMOST:u32=8;const NOACTIVATE:u32=0x08000000;const TOOLWINDOW:u32=0x80;const TRANSPARENT:u32=0x20;
const ID_SETTINGS:usize=201;const ID_PAUSE:usize=202;const ID_EXIT:usize=203;const ID_STANDBY:usize=204;
#[repr(C)]#[derive(Clone,Copy,Default)]struct Point{x:i32,y:i32}
#[repr(C)]struct Size{cx:i32,cy:i32}
#[repr(C)]struct Msg{hwnd:Hwnd,message:u32,wparam:usize,lparam:isize,time:u32,pt:Point,private:u32}
#[repr(C)]struct WndClass{style:u32,proc:Option<unsafe extern "system" fn(Hwnd,u32,usize,isize)->Lresult>,cls_extra:i32,wnd_extra:i32,instance:Handle,icon:Handle,cursor:Handle,background:Handle,menu:*const u16,name:*const u16}
#[repr(C)]struct CursorInfo{size:u32,flags:u32,cursor:Handle,pt:Point}
#[repr(C)]struct BitmapInfo{size:u32,width:i32,height:i32,planes:u16,bits:u16,compression:u32,image_size:u32,xppm:i32,yppm:i32,used:u32,important:u32,colors:u32}
#[repr(C)]struct Blend{op:u8,flags:u8,alpha:u8,format:u8}
#[repr(C)]struct RawDevice{page:u16,usage:u16,flags:u32,target:Hwnd}
#[repr(C)]struct RawHeader{kind:u32,size:u32,device:Handle,param:usize}
#[repr(C)]struct Notify{size:u32,hwnd:Hwnd,id:u32,flags:u32,callback:u32,icon:Handle,tip:[u16;128],state:u32,state_mask:u32,info:[u16;256],version:u32,title:[u16;64],info_flags:u32,guid:[u8;16],balloon_icon:Handle}
#[link(name="user32")]
extern "system"{
 fn RegisterClassW(c:*const WndClass)->u16;
 fn CreateWindowExW(ex:u32,class:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:Hwnd,menu:Handle,instance:Handle,param:Handle)->Hwnd;
 fn DefWindowProcW(w:Hwnd,m:u32,p:usize,l:isize)->Lresult;
 fn GetMessageW(m:*mut Msg,w:Hwnd,min:u32,max:u32)->i32;fn TranslateMessage(m:*const Msg)->i32;fn DispatchMessageW(m:*const Msg)->Lresult;
 fn DestroyWindow(w:Hwnd)->i32;fn ShowWindow(w:Hwnd,cmd:i32)->i32;
 fn SetWindowPos(w:Hwnd,after:Hwnd,x:i32,y:i32,width:i32,height:i32,flags:u32)->i32;fn SetForegroundWindow(w:Hwnd)->i32;
 fn SetTimer(w:Hwnd,id:usize,interval:u32,cb:Handle)->usize;fn KillTimer(w:Hwnd,id:usize)->i32;
 fn GetCursorInfo(p:*mut CursorInfo)->i32;fn GetClipCursor(r:*mut Rect)->i32;
 fn GetForegroundWindow()->Hwnd;fn GetWindowRect(w:Hwnd,r:*mut Rect)->i32;fn ClientToScreen(w:Hwnd,p:*mut Point)->i32;fn MonitorFromWindow(w:Hwnd,flags:u32)->Handle;fn GetCursorPos(p:*mut Point)->i32;fn GetAsyncKeyState(key:i32)->i16;
 fn LoadCursorW(h:Handle,name:*const u16)->Handle;fn LoadIconW(h:Handle,name:*const u16)->Handle;
 fn DestroyIcon(h:Handle)->i32;
 fn UpdateLayeredWindow(w:Hwnd,dc:Handle,at:*const Point,size:*const Size,src:Handle,source:*const Point,key:u32,blend:*const Blend,flags:u32)->i32;
 
 fn CreatePopupMenu()->Handle;fn AppendMenuW(m:Handle,flags:u32,id:usize,label:*const u16)->i32;fn TrackPopupMenu(m:Handle,flags:u32,x:i32,y:i32,reserved:i32,w:Hwnd,rect:*const Rect)->i32;fn DestroyMenu(m:Handle)->i32;
 fn RegisterRawInputDevices(dev:*const RawDevice,count:u32,size:u32)->i32;fn GetRawInputData(raw:Handle,cmd:u32,data:Handle,size:*mut u32,header:u32)->u32;
 fn SendMessageW(w:Hwnd,msg:u32,p:usize,l:isize)->Lresult;
 fn SetProcessDpiAwarenessContext(context:Handle)->i32;fn MonitorFromPoint(p:Point,flags:u32)->Handle;fn GetMonitorInfoW(m:Handle,info:*mut MonitorInfo)->i32;
 fn MessageBoxW(w:Hwnd,text:*const u16,caption:*const u16,kind:u32)->i32;
 fn RegisterWindowMessageW(s:*const u16)->u32;
}
#[repr(C)]struct MonitorInfo{size:u32,monitor:Rect,work:Rect,flags:u32}
#[link(name="shcore")]extern "system"{fn GetDpiForMonitor(m:Handle,kind:i32,x:*mut u32,y:*mut u32)->i32;}
#[link(name="gdi32")]extern "system"{
 fn CreateCompatibleDC(dc:Handle)->Handle;fn CreateDIBSection(dc:Handle,info:*const BitmapInfo,usage:u32,bits:*mut Handle,section:Handle,offset:u32)->Handle;
 fn SelectObject(dc:Handle,obj:Handle)->Handle;fn DeleteObject(obj:Handle)->i32;fn DeleteDC(dc:Handle)->i32;
}
#[link(name="shell32")]extern "system"{fn Shell_NotifyIconW(msg:u32,data:*mut Notify)->i32;}
#[link(name="kernel32")]extern "system"{fn GetModuleHandleW(name:*const u16)->Handle;fn CreateMutexW(attr:Handle,owner:i32,name:*const u16)->Handle;fn GetLastError()->u32;fn CloseHandle(h:Handle)->i32;}
fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(std::iter::once(0)).collect()}
fn h(v:usize)->Handle{v as Handle}
fn msgbox(w:Hwnd,s:&str){unsafe{MessageBoxW(w,wide(s).as_ptr(),wide("pet-cursor").as_ptr(),0x30);}}
#[derive(Default)]
struct Events{tick:bool,exit:bool,commands:Vec<usize>,mouse:MouseEvents,tray:bool,restore_tray:bool,taskbar:u32}
thread_local!{static EVENTS:RefCell<Events>=RefCell::new(Events::default());}
unsafe extern "system" fn overlay_proc(w:Hwnd,m:u32,p:usize,l:isize)->Lresult{
 match m{
  0x84=>return -1, // HTTRANSPARENT
  0x21=>return 3,  // MA_NOACTIVATE
  WM_TIMER=>{EVENTS.with(|e|e.borrow_mut().tick=true);return 0;}
  WM_CLOSE=>{EVENTS.with(|e|e.borrow_mut().exit=true);return 0;}
  WM_COMMAND=>{EVENTS.with(|e|{let mut e=e.borrow_mut();if e.commands.len()<64{e.commands.push(p&0xffff);}});return 0;}
  WM_TRAY=>{if l as u32==0x205||l as u32==0x202{EVENTS.with(|e|e.borrow_mut().tray=true);}return 0;}
  WM_INPUT=>{
   let mut buf=[0u64;8];let mut n=size_of::<[u64;8]>() as u32;let header=size_of::<RawHeader>() as u32;
   let got=GetRawInputData(l as Handle,0x10000003,buf.as_mut_ptr().cast(),&mut n,header);
   if got!=u32::MAX&&got>=header+24&&got<=64&&buf[0] as u32==0{
    let bytes=std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(),got as usize);
    if let Some(mouse)=decode_mouse(&bytes[header as usize..]){
     EVENTS.with(|e|e.borrow_mut().mouse.merge(mouse));
    }
   }
   // WM_INPUT cleanup for foreground messages is handled by DefWindowProc.
  }
  _=>{EVENTS.with(|e|{let mut e=e.borrow_mut();if e.taskbar!=0&&m==e.taskbar{e.restore_tray=true;}});}
 }
 DefWindowProcW(w,m,p,l)
}
struct Surface{dc:Handle,bmp:Handle,old:Handle,bits:*mut u32,w:usize,h:usize}
impl Surface {
 unsafe fn new(w:usize,hh:usize)->Option<Self>{
  let dc=CreateCompatibleDC(null_mut());if dc.is_null(){return None;}
  let info=BitmapInfo{size:40,width:w as i32,height:-(hh as i32),planes:1,bits:32,compression:0,image_size:0,xppm:0,yppm:0,used:0,important:0,colors:0};
  let mut bits=null_mut();let bmp=CreateDIBSection(dc,&info,0,&mut bits,null_mut(),0);
  if bmp.is_null()||bits.is_null(){if !bmp.is_null(){DeleteObject(bmp);}DeleteDC(dc);return None;}
  let old=SelectObject(dc,bmp);if old.is_null()||old as isize == -1{DeleteObject(bmp);DeleteDC(dc);return None;}
  Some(Self{dc,bmp,old,bits:bits.cast(),w,h:hh})
 }
 unsafe fn display(&mut self,window:Hwnd,pixels:&[u32],samples:usize,x:i32,y:i32)->bool{
  let out=std::slice::from_raw_parts_mut(self.bits,self.w*self.h);
  if !resolve(pixels,out,self.w,self.h,samples){return false;}
  let at=Point{x,y};let size=Size{cx:self.w as i32,cy:self.h as i32};let source=Point::default();let blend=Blend{op:0,flags:0,alpha:255,format:1};
  UpdateLayeredWindow(window,null_mut(),&at,&size,self.dc,&source,0,&blend,2)!=0
 }
}
impl Drop for Surface{fn drop(&mut self){unsafe{SelectObject(self.dc,self.old);DeleteObject(self.bmp);DeleteDC(self.dc);}}}
unsafe fn icon()->(Handle,bool){
 let embedded=LoadIconW(GetModuleHandleW(null()),101 as *const u16);if !embedded.is_null(){return(embedded,false);}
 (LoadIconW(null_mut(),32512 as *const u16),false)
}
unsafe fn tray(w:Hwnd,ico:Handle,op:u32,language:&str)->bool{
 let mut n:Notify=zeroed();n.size=size_of::<Notify>() as u32;n.hwnd=w;n.id=1;n.flags=7;n.callback=WM_TRAY;n.icon=ico;
 for (out,ch) in n.tip.iter_mut().zip(format!("pet-cursor | {}",crate::ui_packs::UiPacks::text(language).settings).encode_utf16()){*out=ch;}
 Shell_NotifyIconW(op,&mut n)!=0
}
unsafe fn menu(w:Hwnd,paused:bool,standby:bool,language:&str)->usize{
 let t=crate::ui_packs::UiPacks::text(language);
 let menu=CreatePopupMenu();if menu.is_null(){return 0;}
 AppendMenuW(menu,0,ID_SETTINGS,wide(t.settings).as_ptr());
 AppendMenuW(menu,0,ID_STANDBY,wide(if standby{t.end_standby}else{t.standby}).as_ptr());
 AppendMenuW(menu,0,ID_PAUSE,wide(if paused{t.resume}else{t.pause}).as_ptr());
 AppendMenuW(menu,0x800,0,null());AppendMenuW(menu,0,ID_EXIT,wide(t.exit).as_ptr());
 let mut p=Point::default();GetCursorPos(&mut p);SetForegroundWindow(w);
 let result=TrackPopupMenu(menu,0x0100|0x0002,p.x,p.y,0,w,null());DestroyMenu(menu);
 // Dismiss correct notification-area menu state.
 SendMessageW(w,0,0,0);result.max(0) as usize
}
// Opt-in bounded diagnostics for orientation regressions. No keys, text, coordinates,
// device identifiers or mouse trajectories are written.
struct Diagnostics {
 file:std::fs::File, count:u32, last_time:f64, last_action:Option<Action>, last_yaw:f64, last_mode:Option<(bool,bool,bool,bool,bool)>,
}
impl Diagnostics {
 fn open()->Option<Self>{
  if !std::env::args().any(|a|a=="--diagnostics"){return None;}
  use std::io::Write;
  let dir=config::directory();std::fs::create_dir_all(&dir).ok()?;
  let mut file=std::fs::File::create(dir.join("diagnostics.txt")).ok()?;
  writeln!(file,"elapsed_s action yaw_deg raw_move accepted_move click wheel cursor_visible busy").ok()?;
  Some(Self{file,count:0,last_time:-1.,last_action:None,last_yaw:0.,last_mode:None})
 }
 fn mode(&mut self,now:f64,showing:bool,captured:bool,automatic:bool,manual:bool,paused:bool){
  use std::io::Write;
  let state=(showing,captured,automatic,manual,paused);
  if self.count>=1500||self.last_mode==Some(state){return;}
  if writeln!(self.file,"# {now:.2} visible={} captured={} automatic={} manual={} paused={}",showing as u8,captured as u8,automatic as u8,manual as u8,paused as u8).is_err(){self.count=1500;return;}
  self.count+=1;self.last_mode=Some(state);
 }
 fn record(&mut self,now:f64,action:Action,yaw:f64,mouse:MouseEvents,accepted:bool,click:bool,showing:bool,busy:bool){
  use std::io::Write;
  if self.count>=1500{return;}
  let yaw=yaw.to_degrees();
  if self.last_action==Some(action)&&(yaw-self.last_yaw).abs()<5.&&!mouse.motion&&!accepted&&!click&&!mouse.wheel&&now-self.last_time<0.5{return;}
  if writeln!(self.file,"{now:.2} {} {yaw:.0} {} {} {} {} {} {}",action.key(),(mouse.motion||mouse.absolute.is_some()) as u8,accepted as u8,click as u8,mouse.wheel as u8,showing as u8,busy as u8).is_err(){self.count=1500;return;}
  self.count+=1;self.last_time=now;self.last_action=Some(action);self.last_yaw=yaw;
 }
}
unsafe fn monitor_dpi(mon:Handle)->f64{
 let mut dx=96;let mut dy=96;
 if !mon.is_null()&&GetDpiForMonitor(mon,0,&mut dx,&mut dy)==0{(dx as f64/96.).clamp(0.75,3.)}else{1.}
}
struct App{
 window:Hwnd,ui:UiBridge,ico:Handle,c:Config,clips:Vec<Clip>,anim:Animator,sound:Sound,renderer:Renderer,surface:Option<Surface>,
 filter:CursorFilter,pointer:PointerGate,buttons:ButtonFilter,diagnostics:Option<Diagnostics>,clock:Instant,last:f64,paused:bool,visible:bool,ready:bool,raw:bool,drag_origin:Point,drag_started:f64,dragging:bool,old_volume:bool,
 game_gate:GameCursorGate,capture:CaptureProbe,manual_park:Option<(Hwnd,Point)>,foreground:Hwnd,cursor_refresh:f64,
 wait:Handle,starting:Handle,demo:Option<Action>,monitor:Handle,dpi:f64,area:Rect,raise:f64,interval:u32,
}
impl App{
 unsafe fn set_interval(&mut self,n:u32){if self.interval!=n&&SetTimer(self.window,1,n,null_mut())!=0{self.interval=n;}}
 unsafe fn hide_visual(&mut self){
  if self.visible{ShowWindow(self.window,0);self.visible=false;self.sound.suspend();}
 }
 unsafe fn hide(&mut self){
  self.hide_visual();self.anim.reset();self.filter=CursorFilter::default();self.pointer=PointerGate::default();self.sound.stop();self.ready=false;self.game_gate=GameCursorGate::default();self.capture=CaptureProbe::default();self.foreground=null_mut();
 }
 unsafe fn apply(&mut self,c:Config){
  if c.save().is_err(){self.ui.status(false);return;}
  if self.c.volume!=c.volume{self.sound.set_volume(c.volume);}
  if self.c.coat!=c.coat||self.c.game_cursor_mode!=c.game_cursor_mode{self.anim.reset();self.pointer=PointerGate::default();self.dragging=false;self.sound.stop();self.ready=false;}
  let changed_language=self.c.language!=c.language;
  self.c=c;self.surface=None;self.ui.status(true);
  if changed_language{tray(self.window,self.ico,1,&self.c.language);}
 }
 unsafe fn command(&mut self,id:usize)->bool{
  match id{
   ID_SETTINGS=>self.ui.open(self.c.clone()),
   ID_STANDBY=>{
    if self.manual_park.take().is_none(){
     let active=GetForegroundWindow();
     let anchor=if active.is_null()||active==self.window{self.foreground}else{active};
     let mut point=Point::default();GetCursorPos(&mut point);
     self.manual_park=Some((anchor,point));
    }
    self.paused=false;self.demo=None;self.hide();self.dragging=false;self.set_interval(16);
   },
   ID_PAUSE=>{self.paused=!self.paused;if self.paused{self.manual_park=None;self.demo=None;self.hide();}},
   ID_EXIT=>return false,
   _=>{}
  }
  true
 }
 unsafe fn ui_command(&mut self,cmd:Command)->bool{
  match cmd{
   Command::Apply(c)=>self.apply(c),
   Command::Language(language)=>{self.c.language=language;if self.c.save().is_err(){self.ui.status(false);}tray(self.window,self.ico,1,&self.c.language);},
   Command::Preview(action)=>{if self.manual_park.take().is_some(){self.hide();}self.demo=Some(action);self.paused=false;},
   Command::Quit=>return false,
  }
  true
 }
 unsafe fn park(&mut self,foreground:Hwnd,actual:Point,now:f64,mode:GameCursorMode,park_pose:ParkPose){
  self.demo=None;
  let mut mon=if foreground.is_null(){null_mut()}else{MonitorFromWindow(foreground,2)};
  if mon.is_null(){mon=MonitorFromPoint(actual,2);}
  let mut info=MonitorInfo{size:size_of::<MonitorInfo>() as u32,monitor:Rect::default(),work:Rect::default(),flags:0};
  if mon.is_null()||GetMonitorInfoW(mon,&mut info)==0{self.hide_visual();self.set_interval(150);return;}
  let dpi=monitor_dpi(mon);
  let Some(safe)=parking_area(info.work,info.monitor,dpi)else{self.hide_visual();self.set_interval(150);return;};
  let unit=self.c.scale as f64/100.*dpi;
  let normal_w=((W as f64*unit).round() as usize).clamp(64,864);
  let normal_h=((H as f64*unit).round() as usize).clamp(57,760);
  let Some((sw,sh))=parking_size(normal_w,normal_h,safe,self.c.park_compact,dpi)else{self.hide_visual();self.set_interval(150);return;};
  let mut rect=Rect::default();
  let mut client=Point::default();
  let window=if !foreground.is_null()&&GetWindowRect(foreground,&mut rect)!=0{
   let top=if ClientToScreen(foreground,&mut client)!=0{client.y}else{rect.top+(32.*dpi) as i32};
   Some((rect,top))
  }else{None};
  let Some((x,y))=parking_position(mode,safe,window,sw as i32,sh as i32,(8.*dpi) as i32)else{self.hide_visual();self.set_interval(150);return;};
  if self.surface.as_ref().map_or(true,|s|s.w!=sw||s.h!=sh){self.surface=Surface::new(sw,sh);}
  let Some(surface)=self.surface.as_mut()else{self.hide_visual();self.set_interval(150);return;};
  let samples=samples_for(sw,sh,self.c.quality.min(3));
  self.renderer.resize(sw*samples,sh*samples);
  let (sit,nap,sleeping)=match park_pose{
   ParkPose::Sleep=>(1.,1.,true),ParkPose::Sit=>(1.,0.,false),ParkPose::Lie=>(1.,1.,false),ParkPose::Idle=>(0.,0.,false)
  };
  let pose=Motion{time:now,yaw:0.74,look:0.74,sit,nap,sleeping,extra_scale:1.,..Motion::default()};
  let pixels=self.renderer.draw(pose,self.c.coat);
  if !surface.display(self.window,pixels,samples,x,y){self.hide_visual();self.surface=None;self.set_interval(150);return;}
  if !self.visible{ShowWindow(self.window,4);self.visible=true;}
  if now>self.raise{SetWindowPos(self.window,h(usize::MAX),0,0,0,0,0x13);self.raise=now+2.;}
  self.set_interval(125);
 }
 unsafe fn tick(&mut self,mouse:MouseEvents){
  let now=self.clock.elapsed().as_secs_f64();let dt=(now-self.last).clamp(0.001,0.06);self.last=now;
  let mut cursor=CursorInfo{size:size_of::<CursorInfo>() as u32,flags:0,cursor:null_mut(),pt:Point::default()};
  let got_cursor=GetCursorInfo(&mut cursor)!=0;
  let showing=got_cursor&&cursor_visible(cursor.flags);
  let mut actual=Point::default();
  if GetCursorPos(&mut actual)==0{actual=cursor.pt;}
  let down=(GetAsyncKeyState(1)<0) as u8|(((GetAsyncKeyState(2)<0) as u8)<<1)|(((GetAsyncKeyState(4)<0) as u8)<<2);
  let mut clicks=self.buttons.sample(mouse.down,down,now);
  let vol=GetAsyncKeyState(0xaf)<0||GetAsyncKeyState(0xae)<0||GetAsyncKeyState(0xad)<0;
  let vol_edge=vol&&!self.old_volume;self.old_volume=vol;
  if self.paused||!got_cursor {if let Some(d)=self.diagnostics.as_mut(){d.mode(now,showing,false,false,self.manual_park.is_some(),self.paused);}self.hide_visual();self.game_gate=GameCursorGate::default();self.capture=CaptureProbe::default();self.set_interval(80);return;}
  if let Some((anchor,point))=self.manual_park {
   if let Some(d)=self.diagnostics.as_mut(){d.mode(now,showing,false,false,true,false);}
   self.park(anchor,point,now,self.c.game_cursor_mode.manual_rest(),ParkPose::Sleep);return;
  }
  // Refresh busy cursor handles after cursor-theme changes.
  if now>=self.cursor_refresh {
   self.wait=LoadCursorW(null_mut(),32514 as *const u16);
   self.starting=LoadCursorW(null_mut(),32650 as *const u16);
   self.cursor_refresh=now+5.;
  }
  let active_window=GetForegroundWindow();
  let foreground=if active_window==self.window{self.foreground}else{active_window};
  let was_active=self.game_gate.active;
  // The HWND is only a parking anchor. On focus change discard old timing,
  // not the window based on its name, process, size or application type.
  if foreground!=self.foreground{
   self.foreground=foreground;self.game_gate=GameCursorGate::default();self.capture=CaptureProbe::default();
  }
  let mut clip=Rect::default();
  let confinement=if !showing&&GetClipCursor(&mut clip)!=0{Some(clip)}else{None};
  let special=self.capture.update(!showing,confinement,(actual.x,actual.y),(mouse.dx,mouse.dy),now);
  let game_active=self.game_gate.update(special,now,self.c.game_cursor_delay);
  if let Some(d)=self.diagnostics.as_mut(){d.mode(now,showing,special,game_active,false,false);}
  if was_active!=game_active{
   self.anim.reset();self.pointer=PointerGate::default();self.filter=CursorFilter::default();
   self.sound.stop();self.ready=false;self.dragging=false;self.drag_origin=actual;self.drag_started=now;clicks=0;
  }
  if game_active{
   match self.c.game_cursor_mode{
    GameCursorMode::Hide=>{self.demo=None;self.hide_visual();self.set_interval(100);return;}
    GameCursorMode::Follow=>{},
    _=>{self.park(foreground,actual,now,self.c.game_cursor_mode,self.c.park_pose);return;}
   }
  }
  // In explicit follow mode accept the OS cursor position even for software-driven movement.
  // Games with a private in-game cursor or locked OS cursor cannot expose those coordinates.
  let direct=self.c.game_cursor_mode==GameCursorMode::Follow&&game_active;
  let ((px,py),accepted_motion)=self.pointer.update((actual.x,actual.y),mouse,clicks!=0,!direct&&self.c.strict_mouse&&self.raw,now);
  let point=Point{x:px,y:py};
  if clicks&1!=0{self.drag_origin=point;self.drag_started=now;self.dragging=false;}
  if down&1==0{self.dragging=false;}
  else if now-self.drag_started>=0.14&&(point.x as i64-self.drag_origin.x as i64).abs()+(point.y as i64-self.drag_origin.y as i64).abs()>(12.*self.dpi) as i64{
   self.dragging=true;
  }
  let mon=MonitorFromPoint(point,2);
  if mon!=self.monitor||!self.ready{
   self.monitor=mon;self.dpi=monitor_dpi(mon);
   let mut info=MonitorInfo{size:size_of::<MonitorInfo>() as u32,monitor:Rect::default(),work:Rect::default(),flags:0};
   if !mon.is_null()&&GetMonitorInfoW(mon,&mut info)!=0{self.area=info.monitor;}
   self.ready=true;
  }
  let unit=self.c.scale as f64/100.*self.dpi;
  let sw=((W as f64*unit).round() as usize).clamp(64,864);let sh=((H as f64*unit).round() as usize).clamp(57,760);
  if self.surface.as_ref().map_or(true,|s|s.w!=sw||s.h!=sh){self.surface=Surface::new(sw,sh);if self.surface.is_none(){self.hide_visual();return;}}
  // Preview is a one-shot request; it never disables ordinary mouse reactions.
  let busy=self.filter.busy(self.c.busy&&showing&&(cursor.cursor==self.wait||cursor.cursor==self.starting),now);
  let input=Input{x:point.x as f64,y:point.y as f64,dt,now,unit,
   press:if self.c.click{paw_for(clicks)}else{0},grab:self.dragging,
   scroll:mouse.wheel,busy,volume:vol_edge,demo:self.demo.take(),freeze_heading:!accepted_motion};
  let f=self.anim.step(input,&self.c,&self.clips);
  if let Some(trace)=self.diagnostics.as_mut(){trace.record(now,f.action,f.motion.yaw,mouse,accepted_motion,clicks!=0,showing,busy);}
  let anchor=if f.motion.yarn{37.}else{44.};
  let ux=sw as f64/W as f64;let uy=sh as f64/H as f64;
  let mut x=(f.x-ux*(X0+anchor*f.motion.yaw.sin())).round() as i32;
  let mut y=(f.y-uy*(Y0+anchor*0.36*f.motion.yaw.cos()+3.)).round() as i32;
  if self.area.right>self.area.left&&self.area.bottom>self.area.top{
   // Keep most of the cat on its current monitor, even at the display edge.
   x=x.clamp(self.area.left-(sw as i32/5),(self.area.right-sw as i32*4/5).max(self.area.left-sw as i32/5));
   y=y.clamp(self.area.top-(sh as i32/8),(self.area.bottom-sh as i32*3/4).max(self.area.top-sh as i32/8));
  }
  let samples=samples_for(sw,sh,self.c.quality);
  self.renderer.resize(sw*samples,sh*samples);
  let pixels=self.renderer.draw(f.motion,self.c.coat);
  if let Some(s)=self.surface.as_mut(){
   if !s.display(self.window,pixels,samples,x,y){self.hide_visual();self.surface=None;return;}
   if !self.visible{ShowWindow(self.window,4);self.visible=true;}
  }
  if now>self.raise{SetWindowPos(self.window,h(usize::MAX),0,0,0,0,0x13);self.raise=now+2.;}
  self.sound.step(f.action,f.hit,now,self.c.coat);
  self.set_interval(match f.action{Action::Sleep|Action::Lie=>42,Action::Sit|Action::Idle=>25,_=>16});
 }
}
pub fn startup_error(message:&str){msgbox(null_mut(),message);}
pub fn init_dpi(){unsafe{SetProcessDpiAwarenessContext((-4isize) as Handle);}}
pub fn run(ui:UiBridge,commands:Receiver<Command>){unsafe{
 let mutex=CreateMutexW(null_mut(),0,wide("Local\\PetCursor.SingleInstance").as_ptr());let err=GetLastError();
 if mutex.is_null(){msgbox(null_mut(),"Unable to create instance lock.");return;}
 if err==183{CloseHandle(mutex);msgbox(null_mut(),"pet-cursor is already running. Open its tray icon.");return;}
 let instance=GetModuleHandleW(null());let (ico,owned)=icon();let cursor=LoadCursorW(null_mut(),32512 as *const u16);
 let overlay_class=wide("PetCursorOverlay");
 let class=WndClass{style:0,proc:Some(overlay_proc),cls_extra:0,wnd_extra:0,instance,icon:ico,cursor,background:null_mut(),menu:null(),name:overlay_class.as_ptr()};
 if RegisterClassW(&class)==0{msgbox(null_mut(),"Window class registration failed.");if owned{DestroyIcon(ico);}CloseHandle(mutex);return;}
 let window=CreateWindowExW(LAYERED|TOPMOST|NOACTIVATE|TOOLWINDOW|TRANSPARENT,overlay_class.as_ptr(),wide("pet-cursor").as_ptr(),0x80000000,-10000,-10000,1,1,null_mut(),null_mut(),instance,null_mut());
 if window.is_null(){msgbox(null_mut(),"Unable to create overlay.");if owned{DestroyIcon(ico);}CloseHandle(mutex);return;}
 let c=Config::load();
 if !tray(window,ico,0,&c.language){DestroyWindow(window);if owned{DestroyIcon(ico);}CloseHandle(mutex);msgbox(null_mut(),"Unable to create tray icon.");return;}
 EVENTS.with(|e|e.borrow_mut().taskbar=RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
 let device=RawDevice{page:1,usage:2,flags:0x100,target:window};
 let raw=RegisterRawInputDevices(&device,1,size_of::<RawDevice>() as u32)!=0;
 let clips=vec![];
 let mut app=App{window,ui,ico,sound:Sound::new(c.volume),c,clips,anim:Animator::default(),renderer:Renderer::new(1,1),surface:None,filter:CursorFilter::default(),pointer:PointerGate::default(),buttons:ButtonFilter::default(),diagnostics:Diagnostics::open(),clock:Instant::now(),last:0.,paused:false,visible:false,ready:false,raw,
 drag_origin:Point::default(),drag_started:0.,dragging:false,old_volume:false,wait:LoadCursorW(null_mut(),32514 as *const u16),starting:LoadCursorW(null_mut(),32650 as *const u16),
 game_gate:GameCursorGate::default(),capture:CaptureProbe::default(),manual_park:None,foreground:null_mut(),cursor_refresh:5.,
 demo:None,monitor:null_mut(),dpi:1.,area:Rect::default(),raise:0.,interval:16};
 if !config::directory().join("settings.ini").exists(){app.ui.open(app.c.clone());}
 if !raw{msgbox(window,"Raw mouse input unavailable. Click detection will use polling; wheel animation is disabled.");}
 if SetTimer(window,1,16,null_mut())==0{msgbox(window,"Unable to start animation timer.");}else{
  let mut message:Msg=zeroed();'loop_:loop{
   let result=GetMessageW(&mut message,null_mut(),0,0);if result<=0{break;}
   TranslateMessage(&message);DispatchMessageW(&message);
   let (tick,exit,ids,mouse,open,restore)=EVENTS.with(|e|{
    let mut e=e.borrow_mut();let tick=std::mem::take(&mut e.tick);
    let mouse=if tick{std::mem::take(&mut e.mouse)}else{MouseEvents::default()};
    (tick,std::mem::take(&mut e.exit),std::mem::take(&mut e.commands),mouse,std::mem::take(&mut e.tray),std::mem::take(&mut e.restore_tray))
   });
   if exit{break;}
   if restore{tray(window,app.ico,0,&app.c.language);}
   if open{let id=menu(window,app.paused,app.manual_park.is_some(),&app.c.language);if !app.command(id){break;}}
   for id in ids{if !app.command(id){break 'loop_;}}
   if tick{for cmd in commands.try_iter(){if !app.ui_command(cmd){break 'loop_;}}}
   if tick{app.tick(if open{MouseEvents::default()}else{mouse});}
  }
 }
 KillTimer(window,1);app.hide();tray(window,ico,2,&app.c.language);DestroyWindow(window);
 drop(app);if owned{DestroyIcon(ico);}CloseHandle(mutex);
}}
