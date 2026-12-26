use crate::animation::Motion;
use crate::config::*;
#[path="animals.rs"]
mod animals;
#[path="creatures.rs"]
mod creatures;
#[path="small_pets.rs"]
mod small_pets;
#[path="new_models.rs"]
mod new_models;
use std::{f64::consts::{PI,TAU},ops::{Add,Sub,Mul}};
pub const W:usize=216;
pub const H:usize=190;
pub const X0:f64=108.;
pub const Y0:f64=138.;
const BODY:u8=1;const HEAD:u8=2;const EAR:u8=3;const LEG:u8=4;const FOOT:u8=5;const TAIL:u8=16;
#[derive(Clone,Copy,Default)]
struct V{x:f64,y:f64,z:f64}
fn v(x:f64,y:f64,z:f64)->V{V{x,y,z}}
impl Add for V{type Output=Self;fn add(self,b:Self)->Self{v(self.x+b.x,self.y+b.y,self.z+b.z)}}
impl Sub for V{type Output=Self;fn sub(self,b:Self)->Self{v(self.x-b.x,self.y-b.y,self.z-b.z)}}
impl Mul<f64> for V{type Output=Self;fn mul(self,k:f64)->Self{v(self.x*k,self.y*k,self.z*k)}}
impl V{fn dot(self,b:Self)->f64{self.x*b.x+self.y*b.y+self.z*b.z}fn mix(self,b:Self,k:f64)->Self{self+(b-self)*k}fn curve(self,b:Self,c:Self,k:f64)->Self{self.mix(b,k).mix(b.mix(c,k),k)}}
#[derive(Clone,Copy,Default)]
struct Basis{right:V,up:V,forward:V}
impl Basis {
 fn new(yaw:f64,pitch:f64,roll:f64)->Self{
  let e=0.36_f64;let side=v(1.,0.,0.);let lift=v(0.,-e.cos(),e.sin());let near=v(0.,e.sin(),e.cos());
  let r=side*yaw.cos()-near*yaw.sin();let f=side*yaw.sin()+near*yaw.cos();
  let forward=f*pitch.cos()+lift*pitch.sin();let u=lift*pitch.cos()-f*pitch.sin();
  Self{right:r*roll.cos()+u*roll.sin(),up:u*roll.cos()-r*roll.sin(),forward}
 }
 fn at(self,x:f64,y:f64,z:f64)->V{self.right*x+self.up*y+self.forward*z}
 fn local(self,p:V)->V{v(p.dot(self.right),p.dot(self.up),p.dot(self.forward))}
}
fn mix(a:f64,b:f64,t:f64)->f64{a+(b-a)*t}
fn opaque(c:u32)->u32{0xff000000|c}
fn blend_over(dst:u32,color:u32,alpha:u32)->u32{
 let inv=255-alpha;
 let channel=|shift:u32| (((color>>shift)&255)*alpha+((dst>>shift)&255)*inv+127)/255;
 let out_a=alpha+((dst>>24)*inv+127)/255;
 (out_a<<24)|(channel(16)<<16)|(channel(8)<<8)|channel(0)
}
pub struct Renderer{
 w:usize,h:usize,k:f64,depth:Vec<f32>,parts:Vec<u8>,pixels:Vec<u32>,
 bounds:Option<(usize,usize,usize,usize)>,
 body:Basis,face:Basis,hips:V,shoulder:V,head:V,pivot:V,contact:V,blink:f64,coat:usize,m:Motion,
}
impl Renderer{
 pub fn new(width:usize,height:usize)->Self{
  let n=width*height;Self{w:width,h:height,k:width as f64/W as f64,depth:vec![0.;n],parts:vec![0;n],pixels:vec![0;n],bounds:None,body:Basis::default(),face:Basis::default(),hips:V::default(),shoulder:V::default(),head:V::default(),pivot:V::default(),contact:V::default(),blink:0.,coat:0,m:Motion::default()}
 }
 pub fn resize(&mut self,width:usize,height:usize){
  if self.w!=width||self.h!=height{*self=Self::new(width,height);}
 }
 fn screen(&self,p:V)->(f64,f64){let s=self.m.extra_scale;( (p.x*s+X0)*self.k,(p.y*s+Y0-self.m.lift)*self.k )}
 fn oval(&mut self,center:V,axes:Basis,a:f64,b:f64,c:f64,part:u8){
  let u=axes.right*(1./a);let v=axes.up*(1./b);let q=axes.forward*(1./c);
  let xx=u.x*u.x+v.x*v.x+q.x*q.x;let yy=u.y*u.y+v.y*v.y+q.y*q.y;let zz=u.z*u.z+v.z*v.z+q.z*q.z;
  let xy=u.x*u.y+v.x*v.y+q.x*q.y;let xz=u.x*u.z+v.x*v.z+q.x*q.z;let yz=u.y*u.z+v.y*v.z+q.y*q.z;
  self.span(center,a.max(b).max(c),part,xx-xz*xz/zz,yy-yz*yz/zz,2.*(xy-xz*yz/zz),-xz/zz,-yz/zz,1./zz);
 }
 fn ball(&mut self,center:V,r:f64,id:u8){let k=r*r;self.span(center,r,id,1./k,1./k,0.,0.,0.,k);}
 fn span(&mut self,center:V,r:f64,id:u8,xx:f64,yy:f64,xy:f64,zx:f64,zy:f64,zz:f64){
  let (cx,cy)=self.screen(center);let scale=self.k*self.m.extra_scale;let r=r*scale;
  let x0=((cx-r).floor() as i32).max(0);let x1=((cx+r).ceil() as i32).min(self.w as i32-1);
  let y0=((cy-r).floor() as i32).max(0);let y1=((cy+r).ceil() as i32).min(self.h as i32-1);
  if x0>x1||y0>y1{return;}
  let (x0u,y0u,x1u,y1u)=(x0 as usize,y0 as usize,x1 as usize,y1 as usize);
  self.bounds=Some(match self.bounds{
   Some((l,t,r,b))=>(l.min(x0u),t.min(y0u),r.max(x1u),b.max(y1u)),
   None=>(x0u,y0u,x1u,y1u),
  });
  for y in y0..=y1{let dy=(y as f64+0.5-cy)/scale;let line=1.-yy*dy*dy;let skew=dy*xy;let z0=center.z+dy*zy;
   for x in x0..=x1{let dx=(x as f64+0.5-cx)/scale;let inside=line-dx*(xx*dx+skew);if inside<=0.{continue;}
    let z=(z0+dx*zx+(inside*zz).sqrt()) as f32;let i=y as usize*self.w+x as usize;if self.parts[i]==0||z>self.depth[i]{self.parts[i]=id;self.depth[i]=z;}
   }
  }
 }
 // Transparent membranes use the opaque depth buffer for occlusion without
 // writing to it. All output channels remain premultiplied for layered windows.
 fn membrane(&mut self,center:V,axes:Basis,a:f64,b:f64,c:f64){
  let u=axes.right*(1./a);let v=axes.up*(1./b);let q=axes.forward*(1./c);
  let xx=u.x*u.x+v.x*v.x+q.x*q.x;let yy=u.y*u.y+v.y*v.y+q.y*q.y;let zz=u.z*u.z+v.z*v.z+q.z*q.z;
  let xy=u.x*u.y+v.x*v.y+q.x*q.y;let xz=u.x*u.z+v.x*v.z+q.x*q.z;let yz=u.y*u.z+v.y*v.z+q.y*q.z;
  let (xx,yy,xy,zx,zy,zz)=(xx-xz*xz/zz,yy-yz*yz/zz,2.*(xy-xz*yz/zz),-xz/zz,-yz/zz,1./zz);
  let (cx,cy)=self.screen(center);let scale=self.k*self.m.extra_scale;let r=a.max(b).max(c)*scale;
  let x0=((cx-r).floor() as i32).max(0);let x1=((cx+r).ceil() as i32).min(self.w as i32-1);
  let y0=((cy-r).floor() as i32).max(0);let y1=((cy+r).ceil() as i32).min(self.h as i32-1);
  for y in y0..=y1{
   let dy=(y as f64+0.5-cy)/scale;let line=1.-yy*dy*dy;let skew=dy*xy;
   for x in x0..=x1{
    let dx=(x as f64+0.5-cx)/scale;let inside=line-dx*(xx*dx+skew);
    if inside<=0.{continue;}
    let dz=dy*zy+dx*zx+(inside*zz).sqrt();
    let z=center.z+dz;let i=y as usize*self.w+x as usize;
    if self.parts[i]!=0&&z<(self.depth[i] as f64)-0.05{continue;}
    let p=axes.local(V{x:dx,y:dy,z:dz});
    let t=(p.z/c).clamp(-1.,1.);
    // Central vein and two curved branching veins, drawn in wing-local space.
    let mid=p.x.abs()<0.36;
    let branch=t<0.70&&(p.x.abs()-(1.-t)*a*0.34).abs()<0.25;
    let edge=inside<0.12;
    let (color,alpha)=if self.coat==BEE{
        if edge{(0x99aeb5,183)}else if mid||branch{(0xa9b9c1,130)}else{(0xe3f1f2,147)}
    }else{
        if edge{(0x98725c,154)}else if mid||branch{(0x835c48,128)}else{(0xc7a184,99)}
    };
    self.pixels[i]=blend_over(self.pixels[i],color,alpha);
   }
  }
 }
 fn limb(&mut self,a:V,b:V,c:V,r:f64,s:f64,id:u8){for j in 0..=16{let f=j as f64/16.;self.ball(a.curve(b,c,f),mix(r,s,f),id);}}
 fn disk(&mut self,x:f64,y:f64,r:f64,color:u32){
  let (cx,cy)=self.screen(v(x,y,0.));let r=r*self.k*self.m.extra_scale;
  for iy in ((cy-r) as i32).max(0)..=((cy+r).ceil() as i32).min(self.h as i32-1){
   for ix in ((cx-r) as i32).max(0)..=((cx+r).ceil() as i32).min(self.w as i32-1){
    if (ix as f64+0.5-cx).hypot(iy as f64+0.5-cy)<=r{self.pixels[iy as usize*self.w+ix as usize]=opaque(color);}
   }
  }
 }
 fn line(&mut self,x:f64,y:f64,ex:f64,ey:f64,r:f64,c:u32){let n=((ex-x).hypot(ey-y)*self.k*1.5).ceil().max(1.) as usize;for i in 0..=n{let f=i as f64/n as f64;self.disk(mix(x,ex,f),mix(y,ey,f),r,c);}}
 fn cute_face(&self,p:V,eye_x:f64,eye_y:f64,r:f64,ink:u32,blush:u32)->Option<u32>{
  if p.z<5.{return None;}
  let x=p.x.abs();let u=x-eye_x;let y=p.y-eye_y;
  if self.m.dazed>0.05 {
   let d=u.hypot(y);
   if d<r&&(3.0*d-y.atan2(u)).cos()>0.1{return Some(ink);}
  }else if self.blink>0.78{
   if u.abs()<r&&(y-(0.9-0.13*u*u)).abs()<0.8{return Some(ink);}
  }else{
   let w=y/(1.-self.blink*0.9).max(0.15);let d=u*u+w*w*0.85;
   if d<r*r{
    if (u+r*0.30).powi(2)+(w-r*0.34).powi(2)<(r*0.25).powi(2){return Some(0xfffdf9);}
    if (u-r*0.35).powi(2)+(w+r*0.33).powi(2)<(r*0.13).powi(2){return Some(0xe9dcd3);}
    return Some(ink);
   }
  }
  if ((x-eye_x-1.5)/(r*0.80)).powi(2)+((p.y-eye_y+r+2.)/2.0).powi(2)<1.{return Some(blush);}
  None
 }
 fn accents(&mut self,m:Motion){
  let head=self.head;let p=self.contact;
  if m.burst>0.{for j in -2..=2{let a=j as f64*0.65+m.yaw*0.72;let r=13.-4.*m.burst;let ex=r+12.*m.burst;self.line(p.x+a.sin()*r,p.y+4.+a.cos()*r*0.68,p.x+a.sin()*ex,p.y+4.+a.cos()*ex*0.68,2.,0xffffff);self.line(p.x+a.sin()*r,p.y+4.+a.cos()*r*0.68,p.x+a.sin()*ex,p.y+4.+a.cos()*ex*0.68,0.8,0x343337);}}
  if m.sleeping&&m.nap>0.85{for j in 0..3{let f=(m.time*0.68+j as f64/3.)%1.;let x=head.x+15.+f*11.;let y=head.y-24.-f*30.;let s=5.+f*5.;for (a,b,c,d) in [(x,y,x+s,y),(x+s,y,x,y+s),(x,y+s,x+s,y+s)]{self.line(a,b,c,d,1.8,0xffffff);self.line(a,b,c,d,0.7,0x44444f);}}}
  if m.loading||m.dazed>0.04{for j in 0..9{let a=m.time*6.+j as f64*TAU/9.;self.disk(head.x+a.cos()*if m.dazed>0.04{18.}else{8.},head.y-32.+a.sin()*6.,1.8,if m.dazed>0.04{0xf5c044}else{0xeeeeee});}}
  if m.joy>0.12{let x=head.x+21.;let y=head.y-36.;self.disk(x-3.,y,4.,0xf5c044);self.disk(x+3.,y,4.,0xf5c044);self.line(x-4.,y,x,y+6.,2.,0xf5c044);self.line(x+4.,y,x,y+6.,2.,0xf5c044);}
 }
 pub fn draw(&mut self,mut m:Motion,coat:usize)->&[u32]{
  if m.extra_scale<=0.{m.extra_scale=1.;}
  self.m=m;self.coat=if coat<COATS.len(){coat}else{ROUND_CAT};self.parts.fill(0);self.pixels.fill(0);self.bounds=None;
  match self.coat{
   RAT=>self.build_rat(m),DRAGON=>self.build_long_dragon(m),ROACH=>self.build_flat_roach(m),GOLDEN=>self.build_puppy(m),BEE=>self.build_bee(m),
   BABY=>self.build_baby(m),EAGLE=>self.build_eagle(m),
   HEDGEHOG=>self.build_hedgehog(m),HAMSTER|STOAT|RED_PANDA=>self.build_small_pet(m),LONG_TAILED_TIT=>self.build_tit(m),_=>self.build_mammal(m),
  }
  let radius=((if self.coat==ROACH{1.05}else if self.coat==DRAGON{1.4}else{1.85})*self.k).round().max(1.) as i32;
  let border=opaque(self.pet_border());
  // Dilate contiguous silhouette runs instead of stamping a disk around every edge pixel.
  // This keeps the outline round at higher sampling densities and lowers redundant writes.
  if let Some((left,top,right,bottom))=self.bounds{
   let rim:Vec<i32>=(0..=radius).map(|y|((radius*radius-y*y) as f64).sqrt() as i32).collect();
   for y in top..=bottom{
    let row=y*self.w;let mut x=left;
    while x<=right{
     if self.parts[row+x]==0{x+=1;continue;}
     let lo=x;
     while x<=right&&self.parts[row+x]!=0{x+=1;}
     for dy in -radius..=radius{
      let yy=y as i32+dy;if yy<0||yy>=self.h as i32{continue;}
      let d=rim[dy.unsigned_abs() as usize];
      let a=(lo as i32-d).max(0) as usize;
      let b=(x as i32+d).min(self.w as i32) as usize;
      let offset=yy as usize*self.w;
      self.pixels[offset+a..offset+b].fill(border);
     }
    }
   }
   for y in top..=bottom{for x in left..=right{
    let i=y*self.w+x;let id=self.parts[i];if id==0{continue;}
    let p=v(((x as f64+0.5)/self.k-X0)/m.extra_scale,((y as f64+0.5)/self.k-Y0+m.lift)/m.extra_scale,self.depth[i] as f64);
    let color=match self.coat{TIGER=>self.tiger_pigment(p,id),RAT=>self.rat_pigment(p,id),GOLDEN|DRAGON|ROACH|BEE=>self.new_model_pigment(p,id),HEDGEHOG|HAMSTER|STOAT|RED_PANDA|LONG_TAILED_TIT=>self.small_pet_pigment(p,id),_=>self.creature_pigment(p,id)};self.pixels[i]=opaque(color);
   }}
  }
  if self.coat==ROACH{self.flat_roach_wings(m);}else if self.coat==BEE{self.bee_wings(m);}
  if self.coat==RAT{self.rat_accents(m);}else if self.coat==BEE{self.bee_accents(m);}else if self.coat>=HEDGEHOG{self.small_pet_accents(m);}else{self.creature_accents(m);}
  &self.pixels
 }
}
// Quality levels are physical-pixel supersampling. Limit extra sampling at large sizes,
// but retain at least 2x to avoid jagged high-DPI silhouettes.
pub fn samples_for(width:usize,height:usize,quality:u32)->usize{
 let preferred=quality.clamp(2,6) as usize;
 (2..=preferred).rev().find(|&n|width*height*n*n<=2_100_000).unwrap_or(2)
}

// Resolve every subpixel, not just four bilinear taps from a fixed-size buffer.
// All colors are premultiplied ARGB: averaging preserves correct transparency.
pub fn resolve(src:&[u32],out:&mut[u32],width:usize,height:usize,n:usize)->bool{
 if n==0||src.len()!=width*height*n*n||out.len()!=width*height{return false;}
 let stride=width*n;
 let count=(n*n) as u32;
 for y in 0..height{
  for x in 0..width{
   let mut a=0u32;let mut r=0u32;let mut g=0u32;let mut b=0u32;
   for sy in 0..n{
    let start=(y*n+sy)*stride+x*n;
    for &p in &src[start..start+n]{
     a+=p>>24;r+=(p>>16)&255;g+=(p>>8)&255;b+=p&255;
    }
   }
   let avg=|v:u32|(v+count/2)/count;
   out[y*width+x]=(avg(a)<<24)|(avg(r)<<16)|(avg(g)<<8)|avg(b);
  }
 }
 true
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn sample_budget(){assert_eq!(samples_for(248,218,6),6);assert_eq!(samples_for(864,760,6),2);}
 #[test]fn resolve_coverage(){
  let mut dst=[0u32;1];
  assert!(resolve(&[0xffff0000,0,0,0],&mut dst,1,1,2));
  assert_eq!(dst[0],0x40400000);
  assert!(resolve(&[0xff123456;9],&mut dst,1,1,3));
  assert_eq!(dst[0],0xff123456);
 }
 #[test]fn smooth_alpha(){
  let (w,h)=(248,218);let mut r=Renderer::new(w*3,h*3);let mut out=vec![0;w*h];
  let src=r.draw(Motion{yaw:-0.69,look:-0.45,extra_scale:1.,..Motion::default()},CALICO);
  assert!(resolve(src,&mut out,w,h,3));
  assert!(out.iter().any(|p|{let a=p>>24;a>0&&a<255}));
  assert!(out.iter().all(|p|{let a=p>>24;((p>>16)&255)<=a&&((p>>8)&255)<=a&&(p&255)<=a}));
 }
 #[test]fn all_coats_draw(){let mut r=Renderer::new(W,H);for c in 0..COATS.len(){let f=r.draw(Motion{yaw:-0.7,look:-0.46,extra_scale:1.,..Motion::default()},c);assert!(f.iter().filter(|p|**p!=0).count()>400);assert_eq!(f[0],0);}}
 #[test]fn distinct_pets_and_movement(){
  let mut r=Renderer::new(W,H);
  let base=Motion{extra_scale:1.,yaw:0.55,look:0.5,..Motion::default()};
  let mut frames:Vec<Vec<u32>>=vec![];
  for pet in 0..COATS.len(){
   let idle=r.draw(base,pet).to_vec();
   assert!(frames.iter().all(|f|f!=&idle),"duplicate model {pet}");
   let moving=r.draw(Motion{speed:0.9,phase:1.2,time:0.5,..base},pet);
   assert_ne!(moving,idle.as_slice(),"no motion for {pet}");
   let active=r.draw(Motion{paw:1,windup:0.8,time:0.2,..base},pet);
   assert_ne!(active,idle.as_slice(),"no click response for {pet}");
   frames.push(idle);
  }
 }
 #[test]fn typical_poses_fit_canvas(){
  let mut r=Renderer::new(W,H);
  for pet in 0..COATS.len(){
   for yaw in [-1.57,0.,1.57,3.14]{
    for speed in [0.,0.85]{
     let f=r.draw(Motion{yaw,look:yaw,speed,phase:1.0,time:0.2,extra_scale:1.,..Motion::default()},pet);
     assert!(f[..W].iter().all(|p|*p==0),"top edge {pet}");
     assert!(f[(H-1)*W..].iter().all(|p|*p==0),"bottom edge {pet}");
     assert!(f.chunks_exact(W).all(|row|row[0]==0&&row[W-1]==0),"side edge {pet}");
    }
   }
  }
 }
 #[test]fn tiger_forehead_wang(){
  let mut r=Renderer::new(W,H);
  r.draw(Motion{extra_scale:1.,..Motion::default()},TIGER);
  let dark=0x39281f;
  for (x,y) in [(3.,14.),(4.,10.),(5.,6.),(0.,8.)]{
   let p=r.head+r.face.at(x,y,10.);
   assert_eq!(r.tiger_pigment(p,HEAD),dark);
  }
  let gap=r.head+r.face.at(3.5,12.,10.);
  assert_ne!(r.tiger_pigment(gap,HEAD),dark);
 }
 #[test]fn animals_all_actions_draw(){
  use crate::{animation::{Action,Animator,Input},config::Config};
  let mut r=Renderer::new(W,H);
  for coat in 0..COATS.len() {
   for action in Action::ALL {
    let mut a=Animator::default();let c=Config::default();
    for j in 0..8 {
     let f=a.step(Input{now:j as f64*0.04,dt:0.04,unit:1.,demo:if j==0{Some(action)}else{None},..Input::default()},&c,&[]);
     let pixels=r.draw(f.motion,coat);
     assert!(pixels.iter().any(|p|*p!=0),"{} / {}",coat,action.key());
    }
   }
  }
 }
 #[test]fn new_pet_faces_and_toys(){
  let mut r=Renderer::new(W*2,H*2);
  let base=Motion{extra_scale:1.,..Motion::default()};
  for pet in [HEDGEHOG,HAMSTER,STOAT,RED_PANDA,LONG_TAILED_TIT]{
   let idle=r.draw(base,pet).to_vec();
   assert!(idle.contains(&0xfffffdf9),"eye highlight missing for {pet}");
   let toy=r.draw(Motion{yarn:true,paw:3,reach:1.,..base},pet).to_vec();
   assert_ne!(idle,toy,"toy pose missing for {pet}");
   let asleep=r.draw(Motion{nap:1.,sleeping:true,time:0.5,..base},pet).to_vec();
   assert_ne!(idle,asleep,"sleep pose missing for {pet}");
  }
 }
 #[test]fn membrane_premultiplied_alpha(){
  assert_eq!(blend_over(0,0xff8040,128),0x80804020);
  assert_eq!(blend_over(0xff112233,0xffffff,0),0xff112233);
  assert_eq!(blend_over(0xff112233,0xffffff,255),0xffffffff);
  let mut r=Renderer::new(W*2,H*2);
  let mut visible=false;
  for yaw in [0.,0.8,1.57]{
   let f=r.draw(Motion{speed:1.,joy:0.5,time:0.35,yaw,look:yaw,extra_scale:1.,..Motion::default()},ROACH);
   visible|=f.iter().any(|p|{let a=p>>24;a>0&&a<255});
   assert!(f.iter().all(|p|{let a=p>>24;((p>>16)&255)<=a&&((p>>8)&255)<=a&&(p&255)<=a}));
  }
  assert!(visible,"no translucent membrane from any angle");
  // Thin roach wings are visible even while stationary or sleeping. The
  // opaque body may occlude them at some view angles, as expected.
  for (pose,name) in [
   (Motion{extra_scale:1.,..Motion::default()},"idle"),
   (Motion{sit:1.,extra_scale:1.,..Motion::default()},"sit"),
   (Motion{nap:1.,sleeping:true,extra_scale:1.,..Motion::default()},"sleep"),
  ]{
   let mut visible=false;
   for yaw in [0.,0.8,1.57]{
    let f=r.draw(Motion{yaw,look:yaw,..pose},ROACH);
    visible|=f.iter().any(|p|{let a=p>>24;a>0&&a<255});
    assert!(f.iter().all(|p|{let a=p>>24;((p>>16)&255)<=a&&((p>>8)&255)<=a&&(p&255)<=a}));
   }
   assert!(visible,"roach wings missing during {name}");
  }
 }
 #[test]fn goldie_and_hedgehog_details(){
  let mut r=Renderer::new(W*2,H*2);
  let base=Motion{yaw:0.45,look:0.45,extra_scale:1.,..Motion::default()};
  let goldie=r.draw(base,GOLDEN).to_vec();
  assert!(goldie.contains(&0xffffe8c6)||goldie.contains(&0xffffe6c0),"cream muzzle/chest missing");
  let hedgehog=r.draw(base,HEDGEHOG).to_vec();
  assert!(hedgehog.contains(&0xff92715c)&&hedgehog.contains(&0xffb5997e),"quill colors missing");
  assert!(hedgehog.contains(&0xff4b3a40),"nose missing");
  assert_ne!(hedgehog,goldie);
 }
 #[test]fn bee_and_dragon_visual_details(){
  let mut r=Renderer::new(W*2,H*2);
  let m=Motion{yaw:1.05,look:1.05,speed:0.7,time:0.45,extra_scale:1.,..Motion::default()};
  let bee=r.draw(m,BEE).to_vec();
  assert!(bee.contains(&0xff59423b)&&bee.contains(&0xfff5c457),"bee stripes");
  assert!(bee.iter().any(|p|{let a=*p>>24;a>0&&a<255}),"bee wings");
  let dragon=r.draw(m,DRAGON).to_vec();
  assert!(dragon.contains(&0xffcb6b47)&&dragon.contains(&0xffffd685),"dragon mane and horns");
  assert_ne!(bee,dragon);
  let sleeping=r.draw(Motion{nap:1.,extra_scale:1.,..m},BEE);
  assert!(sleeping.iter().all(|p|*p==0||(*p>>24)==255),"folded bee wings");
 }
 #[test]fn rat_is_a_distinct_animated_model(){
  let mut r=Renderer::new(W,H);
  let idle=Motion{extra_scale:1.,..Motion::default()};
  let cat=r.draw(idle,ROUND_CAT).to_vec();
  let rat=r.draw(idle,RAT).to_vec();
  assert_ne!(cat,rat);
  let running=r.draw(Motion{speed:0.9,phase:1.4,time:0.3,..idle},RAT).to_vec();
  assert_ne!(rat,running);
  let cheese=r.draw(Motion{paw:3,yarn:true,reach:1.,..idle},RAT);
  assert!(cheese.contains(&0xffffcc62));
 }

}
