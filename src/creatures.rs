use super::*;

// IDs in this file are material slots, except the tiger which uses its own established pattern.
const DARK:u8=40;
const LIGHT:u8=41;
const ACCENT:u8=42;
const PINK:u8=43;
const INK:u8=44;
const GLINT:u8=45;
const SECOND:u8=46;
const THIRD:u8=47;

impl Renderer {
    pub(super) fn pose(&mut self,m:Motion,center:f64){
        let tilt=m.tumble+m.extra_tilt;
        self.body=Basis::new(m.yaw+m.turn,0.,tilt);
        self.face=Basis::new(m.look+m.turn,0.13-0.18*m.strike+0.12*m.voice,tilt+0.035*(m.time*3.).sin());
        self.pivot=Basis::new(0.,0.,0.).at(0.,center*(1.-tilt.cos()),0.);
        self.blink=m.nap.max((1.-(m.time%3.7-2.4).abs()/0.13).max(0.));
        self.contact=self.pivot+self.body.at(0.,5.,39.);
    }

    pub(super) fn creature_limb(&mut self,a:V,b:V,c:V,r:f64,s:f64,id:u8){
        // Sample fine antennae continuously; thick, short limbs need fewer spheres.
        let ab=b-a;let bc=c-b;
        let length=ab.dot(ab).sqrt()+bc.dot(bc).sqrt();
        let count=(length/(r.min(s)*0.9)).ceil().clamp(6.,64.) as usize;
        for j in 0..=count{
            let t=j as f64/count as f64;
            self.ball(a.curve(b,c,t),mix(r,s,t),id);
        }
    }

    pub(super) fn active(sign:f64,m:Motion)->bool{
        m.paw==3||(sign>0.&&m.paw==1)||(sign<0.&&m.paw==2)
    }

    // Four-legged animals share a new rounded rig; proportions, gait and appendages are species-specific.
    pub(super) fn build_mammal(&mut self,m:Motion){
        let panda=self.coat==PANDA;let tiger=self.coat==TIGER;
        let round=self.coat==ROUND_CAT;
        let pace=m.phase*if panda{0.68}else{1.};
        let sit=m.sit*(1.-m.nap);
        let stride=if panda{8.}else{11.};
        let height=if panda{19.}else{18.};
        let width=if panda{21.}else if round{19.}else{17.};
        let breath=(m.time*3.).sin()*0.55;
        let bounce=(1.-(2.*pace).cos())*2.*m.speed;
        self.pose(m,24.);
        let b=self.body;let p=self.pivot;
        self.hips=p+b.at(0.,mix(height+bounce-8.*sit,12.,m.nap),-13.);
        self.shoulder=p+b.at(0.,mix(height+bounce+9.*sit+breath,12.,m.nap.max(m.reach*0.4))+5.*m.windup-6.*m.strike,12.-7.*sit);
        self.head=self.shoulder+b.at(0.,mix(if round{19.}else{17.},7.,m.nap)+3.*m.voice,13.);
        let h=self.head;let f=self.face;
        if !panda{
            let root=self.hips+b.at(0.,2.,-15.);
            let wag=(m.time*3.6-pace*0.3).sin();
            let mid=root+b.at(wag*9.,mix(23.,-3.,m.nap),-14.);
            let tip=root+b.at(wag*15.,mix(35.,-6.,m.nap),-30.);
            for j in 0..=30{
                let t=j as f64/30.;
                let radius=mix(4.8,2.8,t);
                self.ball(root.curve(mid,tip,t),radius,TAIL+(j/2) as u8);
            }
        }else{self.ball(self.hips+b.at(0.,0.,-17.),6.,LIGHT);}
        self.oval(self.hips,b,width,height*0.77,17.,BODY);
        self.oval(self.shoulder,b,width*0.96,height*0.76,17.,BODY);
        for sign in [-1.,1.]{
            for front in [false,true]{
                let cycle=pace+(if (sign<0.)==front{PI}else{0.});
                let spread=width*0.60;
                let base=(if front{self.shoulder}else{self.hips})+b.at(sign*spread,-2.,0.);
                let mut end=p+b.at(sign*spread,5.+cycle.cos().max(0.)*6.*m.speed,(if front{19.}else{-16.})+cycle.sin()*stride*m.speed);
                end=end.mix(p+b.at(sign*spread,4.,if front{23.}else{-4.}),m.nap);
                if front&&Self::active(sign,m){
                    let up=self.shoulder+b.at(sign*16.,13.,10.);
                    let down=p+b.at(sign*4.,5.,43.);
                    end=end+(up-end)*m.windup+(down-end)*m.strike;
                    if m.yarn{end=self.shoulder+b.at(sign*9.,-8.,21.);}
                    self.contact=end;
                }
                let knee=base.mix(end,0.5)+b.at(0.,-2.,if front{-4.}else{5.});
                self.creature_limb(base,knee,end,if panda{9.4}else{7.5},if panda{7.4}else{5.8},LEG);
                self.oval(end,b,if panda{8.2}else{5.7},5.,7.1,FOOT);
            }
        }
        let (rx,ry,rz)=if round{(26.,24.,22.5)}else if panda{(25.,23.,22.)}else{(24.5,22.5,21.)};
        self.oval(h,f,rx,ry,rz,HEAD);
        if tiger{self.tiger_ears(m);return;}
        for sign in [-1.,1.]{
            if panda{
                self.ball(h+f.at(sign*20.,17.,-2.),8.,DARK);
            }else{
                let start=h+f.at(sign*16.,16.,-2.);
                let tip=h+f.at(sign*(18.+1.5*(m.time*5.+sign).sin()),29.-5.*m.nap,-1.);
                let axis=Basis::new(m.look+m.turn,0.06,m.tumble+m.extra_tilt+sign*0.19);
                for j in 0..=9{
                    let t=j as f64/9.;
                    self.oval(start.mix(tip,t),axis,mix(8.2,2.,t),mix(6.,2.,t),mix(6.,2.,t),EAR);
                }
                self.oval(start.mix(tip,0.43)+f.at(0.,0.,4.8),axis,4.4,5.5,1.9,PINK);
            }
        }

    }

    pub(super) fn eye(&mut self,pos:V,axes:Basis,r:f64){
        if self.blink>0.82{self.oval(pos,axes,r,0.65,1.3,INK);}
        else{
            let height=r*(1.-self.blink*0.85);
            self.oval(pos,axes,r,height,2.0,INK);
            self.ball(pos+axes.at(-r*0.23,height*0.34,1.9),r*0.24,GLINT);
        }
    }

    pub(super) fn build_baby(&mut self,m:Motion){
        self.pose(m,19.);
        let b=self.body;let f=self.face;let p=self.pivot;
        let phase=m.phase*0.82;
        let sit=m.sit*(1.-m.nap);
        self.hips=p+b.at(0.,mix(18.,10.,m.nap),-13.);
        self.shoulder=p+b.at(0.,mix(19.+15.*sit+1.7*phase.sin()*m.speed,10.,m.nap),12.-8.*sit);
        self.head=self.shoulder+b.at(0.,mix(19.+4.*m.windup+3.*m.voice,10.,m.nap),10.);
        let h=self.head;
        self.oval(self.hips,b,17.,14.,18.,LIGHT);
        self.oval(self.hips+b.at(0.,8.,0.),b,16.2,5.,15.6,SECOND);
        self.oval(self.shoulder,b,13.,12.,18.,BODY);
        for sign in [-1.,1.]{
            self.oval(self.hips+b.at(sign*14.,1.,7.),b,3.2,5.4,6.,ACCENT);
            for front in [false,true]{
                let phase=phase+(if (sign<0.)==front{PI}else{0.});
                let base=(if front{self.shoulder}else{self.hips})+b.at(sign*10.,-1.,0.);
                let mut end=p+b.at(sign*13.,4.+phase.cos().max(0.)*4.*m.speed,(if front{22.}else{-18.})+phase.sin()*12.*m.speed);
                if front{
                    end=end.mix(self.shoulder+b.at(sign*11.,-13.,8.),sit);
                    if Self::active(sign,m){
                        end=end+b.at(0.,13.*m.windup,17.*m.strike+10.*m.reach);
                        self.contact=end;
                    }
                }
                let knee=base.mix(end,0.5)+b.at(0.,-4.,if front{-5.}else{8.});
                self.creature_limb(base,knee,end,6.8,5.0,BODY);
                self.oval(end,b,6.,4.6,if front{6.}else{8.},BODY);
                if front{self.ball(end+b.at(sign*4.,0.,3.),2.6,BODY);}
            }
        }
        self.oval(h,f,24.,24.5,22.,HEAD);
        for sign in [-1.,1.]{
            self.ball(h+f.at(sign*23.,-1.,0.),5.5,BODY);
            self.ball(h+f.at(sign*25.,-1.,3.),3.1,PINK);
        }
        // One little curled lock on the crown.
        let a=h+f.at(0.,19.,3.);
        self.creature_limb(a,a+f.at(8.,10.,0.),a+f.at(10.,4.,6.),3.0,1.8,DARK);
        self.ball(a+f.at(7.,3.,7.),2.5,DARK);
    }

    pub(super) fn build_eagle(&mut self,m:Motion){
        self.pose(m,25.);
        let b=self.body;let f=self.face;let p=self.pivot;
        let fly=m.speed.max(m.reach*0.55);
        let altitude=15.*fly;
        self.hips=p+b.at(0.,mix(17.+altitude,10.,m.nap),-8.);
        self.shoulder=p+b.at(0.,mix(26.+altitude,13.,m.nap),6.);
        self.head=self.shoulder+b.at(0.,16.+3.*m.voice,9.);
        let h=self.head;
        for j in -2..=2{
            let a=self.hips+b.at(j as f64*2.6,0.,-12.);
            let e=a+b.at(j as f64*3.,-3.,-18.);
            self.creature_limb(a,a.mix(e,0.5),e,4.7,2.4,LIGHT);
        }
        self.oval(self.hips,b,13.,13.,18.,BODY);
        self.oval(self.shoulder,b,15.,17.,15.,BODY);
        for sign in [-1.,1.]{
            let beat=(m.phase*1.5+m.time*2.0).sin();
            let deploy=(fly+0.7*m.windup+0.7*m.strike+0.5*m.joy).min(1.)*(1.-m.nap);
            let a=self.shoulder+b.at(sign*10.,3.,0.);
            let elbow=a+b.at(sign*mix(5.,24.,deploy),mix(-5.,11.+beat*14.,deploy),-4.);
            let tip=elbow+b.at(sign*mix(4.,24.,deploy),mix(-8.,-2.+beat*13.,deploy),-10.);
            self.creature_limb(a,a.mix(elbow,0.45),elbow,9.5,8.,BODY);
            self.creature_limb(elbow,elbow.mix(tip,0.5),tip,8.,3.8,DARK);
            for j in 0..6{
                let t=j as f64/5.;
                let base=elbow.mix(tip,t);
                let end=base+b.at(sign*mix(1.,8.+t*6.,deploy),-4.-(5.-t*4.)*deploy,-9.-8.*deploy);
                self.creature_limb(base,base.mix(end,0.5),end,4.3-t*0.9,2.0,if j%2==0{DARK}else{SECOND});
            }
            let foot=p+b.at(sign*7.,4.+altitude*0.76,5.+8.*fly);
            self.creature_limb(self.hips+b.at(sign*7.,-5.,3.),foot+b.at(0.,5.,-3.),foot,3.2,2.6,ACCENT);
            for toe in -1..=1{self.creature_limb(foot,foot+b.at(toe as f64*3.,0.,4.),foot+b.at(toe as f64*3.4,-1.,7.),1.9,1.1,ACCENT);}
            if Self::active(sign,m){self.contact=tip;}
        }
        self.oval(h,f,19.,19.,17.5,LIGHT);
        for sign in [-1.,1.]{
            self.eye(h+f.at(sign*9.5,2.,14.5),f,4.7);
            self.oval(h+f.at(sign*9.5,8.,12.),f,4.5,1.0,1.5,LIGHT);
        }
        let beak=h+f.at(0.,-5.,15.);
        self.oval(beak,f,4.7,3.7,6.,ACCENT);
        self.ball(beak+f.at(0.,-4.,6.),3.6,ACCENT);
        self.oval(beak+f.at(0.,-6.-m.voice*3.,4.),f,4.7,2.4,5.,THIRD);
    }

    pub(super) fn pet_border(&self)->u32{
        match self.coat{
            ROUND_CAT=>0x766b66,CALICO=>0x906b55,TIGER=>0x6d472c,RAT=>0x6b5148,
            DRAGON=>0x496b5d,ROACH=>0x50382f,BABY=>0xbc8d7e,GOLDEN=>0xb28a6b,BEE=>0x886447,
            PANDA=>0x6b6b70,EAGLE=>0x8a6a50,HEDGEHOG=>0x8b6b59,HAMSTER=>0xb18a69,STOAT=>0xa59b95,RED_PANDA=>0x8e5549,LONG_TAILED_TIT=>0x999398,_=>0x777777
        }
    }

    pub(super) fn creature_pigment(&self,point:V,id:u8)->u32{
        if id==INK{return 0x342b31;}
        if id==GLINT{return 0xfffcf2;}
        let p=self.face.local(point-self.head);
        let q=self.body.local(point-self.hips);
        let ax=p.x.abs();
        match self.coat{
            ROUND_CAT|CALICO|PANDA|BABY=>{
                let panda=self.coat==PANDA;let baby=self.coat==BABY;
                let round=self.coat==ROUND_CAT;let calico=self.coat==CALICO;
                let fur=if baby{0xffc8a4}else if round{0xc4b4a3}else{0xfff6e8};
                if id==PINK{return if baby{0xf2a58b}else{0xe8a59c};}
                if id==LIGHT{return if baby{0xfffdf8}else{0xfff6e8};}
                if id==SECOND{return 0xd9e7f1;}
                if id==ACCENT{return 0x91b9db;}
                if id==DARK{return if panda{0x302e34}else if baby{0x79523b}else{0xd49a53};}
                if id==HEAD{
                    let mut tone=fur;
                    if calico{
                        if p.x< -3.&&p.y>1.+0.2*p.x{tone=0x393037;}
                        else if p.x>5.&&p.y> -3.+0.24*p.x{tone=0xe99048;}
                    }
                    if round&&p.y>10.&&p.z>0.{tone=if (p.x+0.17*p.y).abs()<1.5||(p.x.abs()-7.).abs()<1.6{0x897b70}else{0xb3a294};}
                    if p.z>5.{
                        let ex=if baby{10.}else{11.5};
                        let u=ax-ex;let y=p.y-0.5;
                        if panda&&u*u*0.67+(y+1.)*(y+1.)<73.{tone=0x665960;}
                        let ink=if panda&&self.blink>0.78{0xe8d9cd}else{0x332a30};
                        if let Some(c)=self.cute_face(p,ex,0.5,5.9,ink,if panda{0xe8a7b2}else{0xe9ac9f}){return c;}
                        {
                            if ax<2.6&&(p.y+7.8).abs()<1.5{return if baby{0xe7a17c}else{0x785250};}
                            let open=0.8+4.*self.m.voice;
                            if ax<4.0&&((p.y+11.4)/open).powi(2)+p.x*p.x/16.<1.{return 0x965953;}
                            if !baby&&self.m.voice<0.08&&ax>1.2&&ax<5.0&&(p.y+10.4-0.12*(ax-3.3).powi(2)).abs()<0.65{return 0x785250;}
                            if baby&&ax>7.&&ax<13.&&(p.y+6.).abs()<3.{return 0xf4aa96;}
                            if round&&ax>6.&&p.y< -5.&&p.y> -12.{tone=0xddd1c2;}
                        }
                    }
                    return tone;
                }
                if panda&&matches!(id,LEG|FOOT){return 0x302f34;}
                if panda&&id==BODY&&q.z>14.&&q.y> -6.{return 0x343239;}
                if calico {
                    if id==EAR{return if p.x<0.{0x393037}else{0xe99048};}
                    if id>=TAIL{return if (id-TAIL)<7{0xe99048}else{0x393037};}
                    if id==BODY&&q.y> -5.{return if q.z<6.+3.*(q.x*0.2).sin(){0x3c3437}else if q.x> -2.{0xe99048}else{fur};}
                }
                if round&&id>=TAIL{return if (id-TAIL)%5<2{0x8d7e72}else{0xad9d90};}
                if id==FOOT&&!baby{return 0xffeee0;}
                fur
            }
            EAGLE=>{
                if id==LIGHT&&p.z>8.&&((ax-10.)/4.).powi(2)+((p.y+5.)/2.2).powi(2)<1.{return 0xe8b1a4;}
                match id{LIGHT=>0xffefdc,ACCENT=>0xefc064,THIRD=>0xd69a29,DARK=>0x82634d,SECOND=>0xa67e5d,_=>0xb28b69}
            },
            _=>0xcccccc
        }
    }

    pub(super) fn creature_accents(&mut self,m:Motion){
        let mut common=m;common.yarn=false;self.accents(common);
        if !m.yarn{return;}
        let p=self.contact;let x=p.x;let y=p.y+5.;
        match self.coat{
            PANDA=>{for j in 0..3{let offset=j as f64*3.;self.line(x-8.+offset,y+10.,x+4.+offset,y-12.,2.1,0x659d49);self.line(x+offset,y-2.,x+10.+offset,y-7.,1.5,0x86bd60);}},
            DRAGON=>{self.disk(x,y,9.,0xf0bc4d);self.disk(x-2.5,y-3.1,3.,0xffecb0);},
            BABY=>{self.disk(x,y,7.5,0x82bddd);self.disk(x,y,4.1,0xf7d8ae);self.line(x,y-6.,x,y-13.,2.,0xe6ae68);},
            ROACH=>{self.disk(x,y,5.,0xe5c28b);self.disk(x-2.,y-2.,1.7,0xffe6b0);},
            EAGLE=>{self.line(x-8.,y+3.,x+8.,y-2.,3.2,0xb38b5b);self.line(x+2.,y,x+7.,y-7.,1.7,0xb38b5b);},
            GOLDEN=>{self.line(x-8.,y+3.,x+8.,y-3.,4.3,0xfff5d8);for s in [-1.,1.]{self.disk(x+s*8.,y-s*3.-2.,4.3,0xfff5d8);self.disk(x+s*8.,y-s*3.+2.,4.3,0xfff5d8);}},
            _=>{self.disk(x,y,9.5,0xf1c9d3);self.disk(x,y,7.6,0xd97791);for j in -1..=1{self.line(x-5.,y+j as f64*3.,x+5.,y+j as f64*3.+2.,0.8,0xf8dbe3);}}
        }
    }
}
