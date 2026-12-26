use super::*;

const MUZZLE:u8=59;
const NOSE:u8=60;
const TONGUE:u8=61;
const CREAM:u8=62;
const MANE:u8=63;
const HORN:u8=64;
const CLAW:u8=65;
const BELLY:u8=66;
const RIDGE:u8=67;
const SHELL:u8=68;
const SHIELD:u8=69;
const DARK:u8=70;
const WARM:u8=71;
const BEE_BAND:u8=72;

impl Renderer {
    fn round_eye_paint(&self,p:V,angle:f64,eye_y:f64,r:f64,ink:u32,blush:u32)->Option<u32>{
        // Angular coordinates keep the nearer eye readable in three-quarter and profile views.
        if p.z<1.0{return None;}
        let angle_p=p.x.abs().atan2(p.z);
        let u=(angle_p-angle)*20.;
        let y=p.y-eye_y;
        if self.m.dazed>0.05{
            let d=u.hypot(y);
            if d<r&&(3.*d-y.atan2(u)).cos()>0.1{return Some(ink);}
        }else if self.blink>0.78{
            if u.abs()<r&&(y-(0.8-0.12*u*u)).abs()<0.7{return Some(ink);}
        }else{
            let w=y/(1.-self.blink*0.9).max(0.15);
            let d=u*u+w*w*0.9;
            if d<r*r{
                if (u+r*0.30).powi(2)+(w-r*0.31).powi(2)<(r*0.27).powi(2){return Some(0xfffcf7);}
                if (u-r*0.35).powi(2)+(w+r*0.35).powi(2)<(r*0.13).powi(2){return Some(0xdac0a9);}
                return Some(ink);
            }
        }
        if ((u-0.6)/(r*0.72)).powi(2)+((y+r+1.8)/1.8).powi(2)<1.{return Some(blush);}
        None
    }

    // A compact cream-golden puppy rather than a recolored cat rig.
    pub(super) fn build_puppy(&mut self,m:Motion){
        self.pose(m,18.);
        let b=self.body;let p=self.pivot;
        let nap=m.nap;
        let sit=m.sit*(1.-nap);
        let pace=m.phase*1.12;
        let bounce=(1.-(pace*2.).cos())*1.8*m.speed;
        self.hips=p+b.at(0.,mix(15.+bounce-4.*sit,10.,nap),-9.);
        self.shoulder=p+b.at(0.,mix(17.+bounce+10.*sit,10.,nap)+4.*m.windup-4.*m.strike,8.-4.*sit);
        self.face=Basis::new(m.look+m.turn,0.08-0.14*m.strike,m.tumble+m.extra_tilt+0.045*(m.time*3.).sin()+0.11*m.joy);
        let f=self.face;
        self.head=self.shoulder+b.at(0.,mix(15.+2.*m.voice,6.,nap),9.);
        let h=self.head;
        self.oval(self.hips,b,16.,13.8,17.,BODY);
        self.oval(self.shoulder,b,15.2,13.7,16.,BODY);
        self.oval(self.shoulder+b.at(0.,-2.,10.),b,13.2,12.9,9.5,CREAM);
        // Feathered, modest tail with independent wag, no flat two-tone block.
        let root=self.hips+b.at(0.,3.,-13.);
        let wag=(11.*m.time-pace*0.3).sin();
        let mid=root+b.at(wag*9.,mix(5.,-2.,nap),-9.);
        let tip=root+b.at(wag*16.,mix(10.,-3.,nap),-21.);
        for j in 0..=22{
            let t=j as f64/22.;
            self.ball(root.curve(mid,tip,t),mix(5.5,2.0,t)+1.7*(PI*t).sin(),TAIL+(j/2) as u8);
        }
        for sign in [-1.,1.]{
            for front in [false,true]{
                let cycle=pace+(if (sign<0.)==front{PI}else{0.});
                let base=(if front{self.shoulder}else{self.hips})+b.at(sign*9.0,-4.,0.);
                let mut foot=p+b.at(sign*9.7,4.3+cycle.cos().max(0.)*4.8*m.speed,(if front{15.}else{-12.})+cycle.sin()*10.*m.speed);
                foot=foot.mix(p+b.at(sign*10.,4.2,if front{18.}else{-5.}),nap);
                if front{
                    foot=foot.mix(self.shoulder+b.at(sign*9.,-11.,11.),sit*0.4);
                    if Self::active(sign,m){
                        let up=self.shoulder+b.at(sign*13.,9.,14.);
                        let down=p+b.at(sign*3.5,4.,37.);
                        foot=foot+(up-foot)*m.windup+(down-foot)*m.strike;
                        if m.yarn{foot=self.shoulder+b.at(sign*7.,-6.,21.);}
                        self.contact=foot;
                    }
                }
                let knee=base.mix(foot,0.5)+b.at(0.,-1.,if front{-2.}else{3.});
                self.creature_limb(base,knee,foot,6.8,5.3,LEG);
                self.oval(foot+b.at(0.,0.,1.2),b,7.2,4.7,7.5,FOOT);
            }
        }
        // One smooth round cranium and two continuous drop-shaped ears.
        self.oval(h,f,25.0,23.1,22.8,HEAD);
        for sign in [-1.,1.]{
            let swing=(pace+sign*0.8).sin()*m.speed;
            let center=h+f.at(sign*(23.+1.8*swing),-1.5+3.*swing+3.*nap,0.);
            let axis=Basis::new(m.look+m.turn,0.04,m.tumble+m.extra_tilt+sign*(0.22+0.12*swing));
            self.oval(center,axis,8.3,15.9,7.0,EAR);
        }
        // Short, wide muzzle, small nose and smiling mouth.
        self.oval(h+f.at(0.,-8.2,15.7),f,13.1,8.7,8.0,MUZZLE);
        self.oval(h+f.at(0.,-7.1,22.5),f,5.1,3.3,2.8,NOSE);
        if self.blink<0.78&&(m.voice>0.12||m.joy>0.30||m.speed>0.56){
            self.oval(h+f.at(0.,-13.3,21.0),f,5.0,3.4,2.5,DARK);
            self.oval(h+f.at(0.,-15.7,22.0),f,3.7,3.7,2.6,TONGUE);
        }
    }

    // Continuous long jade body, flowing mane, antler branches and dragon snout.
    pub(super) fn build_long_dragon(&mut self,m:Motion){
        self.pose(m,18.);
        let b=self.body;let f=self.face;let p=self.pivot;
        let nap=m.nap;
        let wave=m.time*2.9+m.phase*0.55;
        let amp=8.+6.*m.speed;
        let mut spine=[V::default();57];
        for j in 0..=56{
            let t=j as f64/56.;
            let angle=t*PI*1.6;
            let x=mix(amp*(wave-t*7.).sin()*(0.3+0.7*t),25.*angle.sin(),nap);
            let z=mix(23.-82.*t,-5.+25.*angle.cos(),nap);
            let y=mix(17.+15.*(1.-t).powf(3.)+9.5*(t*TAU-wave*0.7).sin()+7.*t.powf(3.)+4.*m.speed,12.,nap);
            spine[j]=p+b.at(x,y,z);
        }
        self.hips=spine[34];self.shoulder=spine[8];
        self.head=spine[0]+b.at(0.,mix(8.,3.,nap)+4.*m.windup-4.*m.strike,5.);
        let h=self.head;
        // No alternating body segments; densely overlap along a continuous tapered curve.
        for j in (0..=56).rev(){
            let t=j as f64/56.;
            let r=mix(13.3,2.8,t.powf(1.4));
            self.ball(spine[j],r,BODY);
            self.ball(spine[j]+b.at(0.,-r*0.61,0.),r*0.59,BELLY);
        }
        // A handful of swept fins, instead of round caterpillar-like beads.
        for j in (5..46).step_by(6){
            let t=j as f64/56.;
            let r=mix(13.3,2.8,t.powf(1.4));
            let root=spine[j]+b.at(0.,r*0.75,0.);
            let tip=root+b.at(0.,4.0+r*0.24,-5.5);
            for k in 0..=4{
                let f=k as f64/4.;
                self.ball(root.mix(tip,f),mix(3.7,0.8,f),RIDGE);
            }
        }
        let tail=spine[56];
        for (sign,len) in [(0.,11.),(-1.,7.),(1.,7.)]{
            let root=tail+b.at(sign*1.8,0.,0.);
            self.creature_limb(root,root+b.at(sign*3.,4.,-len*0.55),root+b.at(sign*4.,8.,-len),3.9,0.9,MANE);
        }
        for (index,front) in [(8,true),(31,false)]{
            for sign in [-1.,1.]{
                let cycle=m.phase+(if sign<0.{PI}else{0.})+index as f64*0.2;
                let a=spine[index]+b.at(sign*8.,-3.,0.);
                let elbow=a+b.at(sign*10.,-8.+cycle.cos()*3.*m.speed,-3.);
                let mut foot=elbow+b.at(sign*3.,-7.+cycle.cos().max(0.)*5.*m.speed,8.+cycle.sin()*6.*m.speed);
                if front&&Self::active(sign,m){
                    foot=foot+b.at(0.,11.*m.windup,13.*m.strike+7.*m.reach);
                    if m.yarn{foot=h+f.at(sign*9.,-12.,12.);}
                    self.contact=foot;
                }
                self.creature_limb(a,elbow,foot,5.0,3.9,BODY);
                self.oval(foot,b,5.0,3.6,6.0,BODY);
                for toe in -1..=1{
                    let claw=foot+b.at(toe as f64*3.,-0.9,3.8);
                    self.creature_limb(claw,claw+b.at(0.,0.3,2.4),claw+b.at(0.,-1.8,4.1),1.65,0.65,CLAW);
                }
            }
        }
        // The lion-like mane surrounds the cheeks and back of the head.
        self.oval(h+f.at(0.,0.,-8.),f,22.,21.2,12.5,MANE);
        for sign in [-1.,1.]{
            for j in 0..3{
                let root=h+f.at(sign*(14.+j as f64*1.1),9.-j as f64*9.,-5.);
                let end=root+f.at(sign*(6.+j as f64),4.-j as f64*2.,-10.);
                self.creature_limb(root,root.mix(end,0.45),end,6.2,1.1,MANE);
            }
        }
        let crest=h+f.at(0.,13.,-6.);
        self.creature_limb(crest,crest+f.at(0.,10.,-4.),crest+f.at(0.,14.,-12.),7.2,1.1,MANE);
        self.oval(h,f,20.0,17.8,19.5,HEAD);
        // An elongated blunt muzzle and separate lower jaw distinguish the dragon from an insect.
        self.oval(h+f.at(0.,-5.,14.),f,13.5,8.0,12.8,MUZZLE);
        self.oval(h+f.at(0.,-10.-3.*m.voice,14.),f,11.5,4.6,10.8,BELLY);
        for sign in [-1.,1.]{
            self.oval(h+f.at(sign*5.7,-1.6,25.8),f,2.5,1.7,1.5,NOSE);
            // Tall branching antlers, not antennae.
            let root=h+f.at(sign*10.0,13.,-5.);
            let fork=root+f.at(sign*3.2,10.,-3.8);
            let main=fork+f.at(sign*1.8,10.,-3.8);
            self.creature_limb(root,fork,main,3.3,1.25,HORN);
            self.creature_limb(fork,fork+f.at(sign*6.,1.8,0.),fork+f.at(sign*9.,6.,-5.),2.45,0.95,HORN);
            let ear=h+f.at(sign*18.,7.,-4.);
            self.oval(ear,f,6.0,4.5,4.2,BODY);
            self.oval(ear+f.at(0.,0.,3.),f,3.3,2.4,1.4,WARM);
            // Two golden whiskers spring from the mouth corners and curl backwards.
            let a=h+f.at(sign*11.,-4.,21.);
            let end=a+f.at(sign*(18.+2.*(wave*0.8).sin()),-7.,-9.);
            self.creature_limb(a,a+f.at(sign*14.,5.,3.),end,1.8,0.72,HORN);
        }
    }

    fn shell_open(m:Motion)->f64{
        ((m.speed-0.42).max(0.)*1.65+0.34*m.joy+0.18*m.windup+0.15*m.strike+if m.yarn{0.18}else{0.}).min(1.)*(1.-m.nap)
    }
    pub(super) fn build_flat_roach(&mut self,m:Motion){
        self.pose(m,8.);
        let b=self.body;let f=self.face;let p=self.pivot;
        self.hips=p+b.at(0.,8.5,-10.);
        self.shoulder=p+b.at(0.,9.5,9.);
        self.head=p+b.at(0.,7.8+2.7*m.windup,20.);
        let h=self.head;
        for sign in [-1.,1.]{
            for j in 0..3{
                let cycle=m.phase*1.8+(if (sign<0.)==(j%2==0){PI}else{0.});
                let z=11.-j as f64*11.;
                let a=p+b.at(sign*8.,7.5,z);
                let knee=p+b.at(sign*18.,8.+cycle.cos().max(0.)*4.*m.speed,z+4.);
                let end=p+b.at(sign*(25.-6.*m.nap),2.+cycle.cos().max(0.)*3.*m.speed,z-5.+cycle.sin()*10.*m.speed);
                self.creature_limb(a,knee,knee,2.4,1.55,DARK);
                self.creature_limb(knee,knee.mix(end,0.45),end,1.55,0.85,DARK);
            }
        }
        self.oval(self.hips,b,15.2,7.8,23.5,BODY);
        // Two elongated leathery forewings sit tightly together on a flattened abdomen.
        let open=Self::shell_open(m);
        for sign in [-1.,1.]{
            let shell=self.hips+b.at(sign*(6.6+4.*open),3.6+open*1.5,-2.);
            let axes=Basis::new(m.yaw+m.turn+sign*0.06*open,0.01,m.tumble+m.extra_tilt+sign*0.12*open);
            self.oval(shell,axes,7.7,3.25,21.5,SHELL);
        }
        self.oval(self.shoulder,b,15.0,7.6,13.0,SHIELD);
        self.oval(h,f,10.8,8.4,10.9,HEAD);
        for sign in [-1.,1.]{
            let a=h+f.at(sign*5.8,2.0,7.2);
            let swing=(m.time*6.+sign*1.8).sin();
            let end=a+f.at(sign*(18.+swing*3.),13.+4.*m.windup,30.+7.*m.strike+4.*m.reach);
            self.creature_limb(a,a+f.at(sign*15.,11.+swing*3.,16.),end,0.95,0.46,DARK);
            if Self::active(sign,m){self.contact=end;}
        }
    }
    pub(super) fn flat_roach_wings(&mut self,m:Motion){
        let activity=Self::shell_open(m);
        // Keep the thin wings visible even at rest; only movement drives flutter.
        let open=activity.max(0.42);
        let b=self.body;
        for sign in [-1.,1.]{
            let flutter=(m.time*18.+sign*0.36).sin()*activity;
            let yaw=sign*(0.15+0.68*open);
            let roll=sign*(0.08+0.12*flutter);
            let r=b.right*yaw.cos()+b.forward*yaw.sin();
            let z=b.forward*yaw.cos()-b.right*yaw.sin();
            let axis=Basis{right:r*roll.cos()+b.up*roll.sin(),up:b.up*roll.cos()-r*roll.sin(),forward:z};
            let root=self.hips+b.at(sign*6.,7.8,10.);
            let center=root+axis.at(0.,0.,-15.)+b.at(0.,1.6*open+flutter*0.8,0.);
            self.membrane(center,axis,6.9+open,0.55,15.5);
        }
    }

    pub(super) fn build_bee(&mut self,m:Motion){
        self.pose(m,17.);
        let b=self.body;let f=self.face;let p=self.pivot;
        let nap=m.nap;
        let rise=(6.+5.*m.speed+2.1*(m.time*8.).sin())*(1.-nap);
        self.hips=p+b.at(0.,mix(18.+rise,11.,nap),-9.);
        self.shoulder=p+b.at(0.,mix(21.+rise,12.,nap),4.);
        self.head=self.shoulder+b.at(0.,mix(8.+4.*m.windup,4.,nap),12.);
        let h=self.head;
        // Plump yellow-and-black abdomen, broad bumblebee-like body and six small feet.
        self.oval(self.hips,b,21.0,17.1,23.,BEE_BAND);
        self.oval(self.shoulder,b,17.2,16.0,16.5,WARM);
        self.oval(h,f,20.8,20.5,19.5,HEAD);
        for sign in [-1.,1.]{
            for j in 0..3{
                let z=4.-j as f64*10.;
                let base=self.hips+b.at(sign*12.0,-8.,z);
                let wave=(m.time*9.+j as f64*1.1+sign).sin();
                let mut end=base+b.at(sign*5.,-7.+wave*2.*(1.-nap),4.);
                end=end.mix(self.hips+b.at(sign*8.5,-11.,z+4.),nap);
                if j==0&&Self::active(sign,m){
                    end=end+b.at(0.,9.*m.windup,12.*m.strike+8.*m.reach);
                    if m.yarn{end=h+f.at(sign*7.,-13.,15.);}
                    self.contact=end;
                }
                self.creature_limb(base,base+b.at(sign*5.,-4.,0.),end,2.7,2.0,DARK);
                self.ball(end,2.5,DARK);
            }
            let root=h+f.at(sign*9.,17.,1.);
            let bend=(m.time*5.+sign*2.).sin()*(1.-nap);
            let tip=root+f.at(sign*(6.+bend),9.-4.*nap,2.);
            self.creature_limb(root,root+f.at(sign*2.,6.,0.),tip,1.65,1.1,DARK);
            self.ball(tip,3.2,DARK);
        }
    }

    pub(super) fn bee_wings(&mut self,m:Motion){
        let awake=1.-m.nap;
        if awake<0.08{return;}
        let b=self.body;
        for sign in [-1.,1.]{
            let flap=(m.time*22.+sign*0.12).sin()*awake;
            let angle=sign*(1.12+0.18*flap);
            let roll=sign*(0.40+0.43*flap);
            let r=b.right*angle.cos()+b.forward*angle.sin();
            let z=b.forward*angle.cos()-b.right*angle.sin();
            let x=r*roll.cos()+b.up*roll.sin();
            let up=b.up*roll.cos()-r*roll.sin();
            let pitch=0.55+0.15*flap;
            let axis=Basis{right:x,up:up*pitch.cos()+z*pitch.sin(),forward:z*pitch.cos()-up*pitch.sin()};
            let root=self.shoulder+b.at(sign*7.4,13.5,-7.);
            let center=root+axis.at(0.,0.,-14.5)+b.at(0.,2.0+1.7*flap,0.);
            // Distinct forewing / hindwing pair on each side.
            self.membrane(center+b.at(sign*1.5,-3.0,-6.),axis,6.2,0.62,10.4);
            self.membrane(center,axis,10.3,0.72,16.2);
        }
    }
    pub(super) fn bee_accents(&mut self,m:Motion){
        let mut common=m;common.yarn=false;self.accents(common);
        if m.yarn{
            let p=self.contact;let x=p.x;let y=p.y+4.;
            self.line(x,y+2.,x+1.,y+13.,1.7,0x7da46b);
            for j in 0..5{
                let a=j as f64*TAU/5.;
                self.disk(x+a.cos()*5.,y+a.sin()*5.,4.2,0xffc0cf);
            }
            self.disk(x,y,4.2,0xf6ce69);
        }
    }

    pub(super) fn new_model_pigment(&self,point:V,id:u8)->u32{
        let p=self.face.local(point-self.head);
        let q=self.body.local(point-self.hips);
        let x=p.x.abs();
        match self.coat{
            GOLDEN=>{
                match id{
                    EAR=>{
                        // Soft camel ear, with a restrained inner warm gradient.
                        if p.z>3.&&p.y<1.&&p.y> -13.&&x>18.{0xd4a16c}else{0xdca66d}
                    },
                    CREAM=>0xffe6c0,
                    FOOT=>0xf5d2a0,
                    MUZZLE=>{
                        if p.z>18.0{
                            if x<0.75&&(-11.0..=-8.0).contains(&p.y){return 0x8b6555;}
                            if x>0.6&&x<7.7&&(p.y+11.4-0.12*(x-3.6).powi(2)).abs()<0.75{return 0x8b6555;}
                        }
                        0xffe8c6
                    },
                    NOSE=>if (p.x+1.4).powi(2)+(p.y+6.0).powi(2)<1.1&&p.z>23.{0xb39e95}else{0x44363a},
                    TONGUE=>0xeaa7a8,DARK=>0x6b4142,
                    HEAD=>{
                        let angle=p.x.abs().atan2(p.z);
                        if p.z>3.&&(angle-0.55).abs()<0.22&&(p.y-10.3+1.2*(angle-0.55)).abs()<0.85{return 0xd09a68;}
                        if let Some(c)=self.round_eye_paint(p,0.58,1.8,5.3,0x4a352e,0xe9b0a2){return c;}
                        if p.y< -4.&&p.z>4.&&x<19.{0xf7d7ac}else{0xf4ce98}
                    },
                    TAIL..=39=>0xe5b77e,
                    _=>0xecc18b
                }
            },
            DRAGON=>{
                match id{
                    MANE=>0xcb6b47,RIDGE=>0xd38a52,HORN=>0xffd685,CLAW=>0xffe2a1,
                    BELLY=>0xf1c983,WARM=>0xe6a071,NOSE=>0x426a59,
                    MUZZLE=>{
                        if p.z>15.&&p.y< -5.&&x<11.5&&(p.y+8.7-0.06*(x-6.).powi(2)).abs()<0.8{return 0x477464;}
                        0xa5d5a3
                    },
                    HEAD=>{
                        if let Some(c)=self.round_eye_paint(p,0.66,2.7,5.1,0x34493a,0xe5a48a){return c;}
                        let angle=p.x.abs().atan2(p.z);
                        if p.z>3.&&(angle-0.65).abs()<0.29&&(p.y-9.3+1.5*(angle-0.65)).abs()<1.0{return 0x519981;}
                        0x78bca2
                    },
                    _=>0x67b49a
                }
            },
            ROACH=>{
                match id{
                    DARK=>0x4f372f,
                    SHELL=>{
                        if q.x.abs()<1.4{return 0x5a362d;}
                        if q.z< -1.&&q.y>3.&&q.x.abs()>4.9&&q.x.abs()<7.0{return 0xa5755b;}
                        0x85533f
                    },
                    SHIELD=>{
                        if q.y>5.8&&q.x.abs()<7.4{0x9c6d53}else{0x754b3e}
                    },
                    HEAD=>{
                        if let Some(c)=self.round_eye_paint(p,0.76,0.7,3.4,0x32272b,0xc9907c){return c;}
                        if p.z>5.&&x<2.8&&(p.y+3.8+0.09*p.x*p.x).abs()<0.65{return 0x503731;}
                        0x96664f
                    },
                    _=>0x684436
                }
            },
            BEE=>{
                match id{
                    DARK=>0x54403b,WARM=>0xf2c460,
                    BEE_BAND=>{
                        if (-15.5..=-8.).contains(&q.z)||(0.0..=7.4).contains(&q.z){0x59423b}else{0xf5c457}
                    },
                    HEAD=>{
                        if let Some(c)=self.round_eye_paint(p,0.56,0.3,5.8,0x3d3032,0xeeb0a0){return c;}
                        if p.z>6.&&x<3.8&&(p.y+7.2-0.11*p.x*p.x).abs()<0.8{return 0x765044;}
                        0xffd979
                    },
                    _=>0xf5c457,
                }
            },
            _=>0xcccccc,
        }
    }
}
