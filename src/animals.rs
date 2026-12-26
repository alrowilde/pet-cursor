use super::*;

const EAR_INNER:u8=6;
const MUZZLE:u8=7;
const NOSE:u8=8;
const TIGER_FUR:u32=0xf5af55;
const TIGER_DARK:u32=0x39281f;
const TIGER_CREAM:u32=0xffedce;
const RAT_FUR:u32=0xb49b86;
const RAT_DARK:u32=0x634a43;
const RAT_CREAM:u32=0xd8c4aa;
const RAT_PINK:u32=0xd9a29b;

impl Renderer {
    pub(super) fn tiger_ears(&mut self,m:Motion){
        for sign in [-1.,1.] {
            let flick=0.8*(m.time*3.2+sign).sin();
            let ear=self.head+self.face.at(sign*(19.0+1.7*m.nap),18.0-3.*m.nap+flick,-1.);
            self.oval(ear,self.face,8.5,8.3,5.4,EAR);
            self.oval(ear+self.face.at(0.,0.,4.3),self.face,4.9,4.9,1.8,EAR_INNER);
        }
    }

    pub(super) fn tiger_pigment(&self,point:V,id:u8)->u32{
        if id==EAR{return TIGER_DARK;}
        if id==EAR_INNER{return 0xf4cfab;}
        if id>=TAIL {
            return if (id-TAIL)%5<2||id>=TAIL+23{TIGER_DARK}else{TIGER_FUR};
        }
        if id==HEAD {
            let p=self.face.local(point-self.head);
            let ax=p.x.abs();
            if p.z>3. {
                // Three horizontal strokes and one vertical stroke, mapped onto the 3D forehead.
                let wang=(p.y-14.).abs()<1.0&&ax<5.9
                    ||(p.y-10.).abs()<0.95&&ax<6.4
                    ||(p.y-6.).abs()<1.0&&ax<7.5
                    ||ax<0.95&&(5.3..=14.8).contains(&p.y);
                if wang{return TIGER_DARK;}
                if let Some(c)=self.cute_face(p,12.,-0.6,5.7,0x39281f,0xedb18a){return c;}
                // Light muzzle, tiny nose and mouth.
                if p.y< -4.2&&ax<14.5&&p.z>7. {
                    if ax<3.2&&(p.y+6.8).abs()<1.6-0.22*ax{return 0x653c3e;}
                    if self.m.voice>0.08&&p.y< -7. {
                        let f=(p.y+10.)/self.m.voice;
                        if p.x*p.x+f*f<18.{return 0x70343a;}
                    }
                    if ax<0.8&&(-10.5..=-7.7).contains(&p.y){return TIGER_DARK;}
                    if ax>1.5&&ax<7.5&&(p.y+10.7-0.10*(ax-4.).powi(2)).abs()<0.65{return TIGER_DARK;}
                    if ax>6.3&&ax<11.5&&(p.y+7.6+0.16*ax).abs()<0.65{return 0xbe9772;}
                    return TIGER_CREAM;
                }
                if ax>12.7&&p.y> -3.5&&p.y<13. {
                    let stripe=(p.y+0.27*(ax-13.)+1.).rem_euclid(5.5);
                    if stripe<1.6{return TIGER_DARK;}
                }
            }
            return TIGER_FUR;
        }
        let p=self.body.local(point-self.hips);
        if id==FOOT{return TIGER_CREAM;}
        if id==LEG{return if p.y< -2.&&(p.y+22.).rem_euclid(7.5)<2.5{TIGER_DARK}else{TIGER_FUR};}
        if p.y< -4.&&p.x.abs()<13.{return TIGER_CREAM;}
        let stripe=(p.z+2.1*(p.y*0.19).sin()+0.14*p.x.abs()).rem_euclid(9.);
        if stripe<2.8{TIGER_DARK}else{TIGER_FUR}
    }

    pub(super) fn build_rat(&mut self,m:Motion){
        let nap=m.nap;
        let sit=m.sit*(1.-nap);
        let breath=(m.time*3.6).sin()*0.7;
        let trot=m.phase*1.6;
        let bounce=(1.-(2.*trot).cos())*1.5*m.speed;
        let tilt=m.tumble+m.extra_tilt;
        self.body=Basis::new(m.yaw+m.turn,0.,tilt);
        self.pivot=Basis::new(0.,0.,0.).at(0.,17.*(1.-tilt.cos()),0.);
        let lean=self.body.at(0.,-6.*m.strike,3.*m.strike);
        self.hips=self.pivot+self.body.at(0.,mix(15.+bounce,10.,nap),-13.);
        self.shoulder=self.pivot+self.body.at(0.,mix(17.+bounce+14.*sit+breath,9.+breath,nap.max(m.reach*0.4)),mix(10.,6.,sit))+lean;
        let sniff=(m.time*13.).sin()*0.045*(1.-nap);
        self.face=Basis::new(m.look+m.turn,0.12+sniff-0.15*m.strike,tilt+0.035*(m.time*3.).sin());
        self.head=self.shoulder+self.body.at(0.,mix(9.+3.*sit,3.,nap)+2.*m.windup,13.+2.*m.reach);
        self.blink=nap.max((1.-(m.time%3.4-2.1).abs()/0.13).max(0.)).max(m.joy*0.8);
        // Long, nearly hairless tail, held low while running and curled round the body when asleep.
        let curl=nap.max(sit*0.5);
        let wag=(m.time*4.2-m.phase).sin()*7.;
        let root=self.hips+self.body.at(0.,-3.,-11.);
        let a=root+self.body.at(0.,-8.,-15.);
        let b=self.pivot+self.body.at(mix(13.+wag,36.,curl),3.+2.*m.speed,mix(-55.,-28.,curl));
        let tip=self.pivot+self.body.at(mix(28.+10.*(m.time*2.7).sin(),40.,curl),mix(5.+4.*m.speed,3.,curl),mix(-75.,22.,curl));
        for j in 0..=56 {
            let f=j as f64/56.;
            self.ball(root.curve(a,b,f).mix(a.curve(b,tip,f),f),mix(2.7,0.85,f),TAIL+(j/2) as u8);
        }
        self.oval(self.hips,self.body,15.7,13.5,18.2,BODY);
        self.limb(self.hips,self.hips.mix(self.shoulder,0.5)+self.body.at(0.,2.,0.),self.shoulder,13.,10.,BODY);
        self.contact=self.pivot+self.body.at(0.,4.,20.);
        for sign in [-1.,1.]{
            self.rat_leg(sign,false,m,trot);
            self.rat_leg(sign,true,m,trot);
        }
        self.oval(self.head,self.face,20.,19.,18.,HEAD);
        // The overlapping muzzle ellipsoids taper towards a small triangular-looking nose.
        let muzzle=self.head+self.face.at(0.,-6.,12.2);
        self.oval(muzzle,self.face,10.,6.8,8.6,MUZZLE);
        self.oval(muzzle+self.face.at(0.,0.6,4.5),self.face,5.5,4.5,5.2,MUZZLE);
        self.oval(muzzle+self.face.at(0.,1.4,9.0+0.4*(m.time*13.).sin()),self.face,3.8,2.8,2.8,NOSE);
        for sign in [-1.,1.]{
            let twitch=(m.time*4.+sign*2.1).sin()*0.8*(1.-nap);
            let ear=self.head+self.face.at(sign*(16.+nap*2.),14.+twitch-4.*nap,-3.);
            let axes=Basis::new(m.look+m.turn+sign*0.24,0.1,tilt+sign*0.22);
            self.oval(ear,axes,9.0,10.0,4.4,EAR);
            self.oval(ear+axes.at(0.,0.,3.2),axes,5.8,7.1,1.8,EAR_INNER);
        }
    }

    fn rat_leg(&mut self,sign:f64,front:bool,m:Motion,trot:f64){
        let cycle=trot+(if sign<0.{PI}else{0.})+(if front{0.}else{PI});
        let spread=if front{7.7}else{10.};
        let stride=cycle.sin()*10.*m.speed;
        let lift=cycle.cos().max(0.)*5.5*m.speed;
        let base=(if front{self.shoulder}else{self.hips})+self.body.at(sign*spread,-1.,0.);
        let mut end=self.pivot+self.body.at(sign*spread,3.8+lift,mix(if front{20.}else{-15.},if front{22.}else{-4.},m.nap)+stride);
        if front{
            end=end.mix(self.shoulder+self.body.at(sign*6.,-2.,13.),m.sit*(1.-m.nap));
        }
        let active=front&&(m.paw==3||(sign>0.&&m.paw==1)||(sign<0.&&m.paw==2));
        if active{
            if m.yarn{
                end=self.pivot+self.body.at(sign*7.,12.,33.);
            }else{
                let up=self.shoulder+self.body.at(sign*17.,7.,12.);
                let down=self.pivot+self.body.at(if m.paw==3{sign*4.}else{0.},4.6,44.);
                end=end+(up-end)*m.windup+(down-end)*m.strike;
            }
        }
        if !front{self.oval(base,self.body,7.2,7.4,9.3,LEG);}
        let elbow=base.mix(end,0.48)+self.body.at(0.,-2.,if front{-3.}else{4.});
        self.limb(base,elbow,end,if front{4.9}else{6.8},2.6,LEG);
        self.oval(end,self.body,3.1,2.6,5.1,FOOT);
        if active{
            self.contact=if m.yarn{self.pivot+self.body.at(0.,12.,33.)}
                else if m.paw==3{self.pivot+self.body.at(0.,4.6,44.)}
                else{end};
        }
    }

    pub(super) fn rat_pigment(&self,point:V,id:u8)->u32{
        if id>=TAIL{
            return if (id-TAIL)%3==0{0xc39287}else{RAT_PINK};
        }
        if id==EAR{return RAT_DARK;}
        if id==EAR_INNER{return 0xe6b2ab;}
        if id==FOOT{return 0xd8aa9d;}
        if id==NOSE{return 0x815452;}
        if id==MUZZLE{
            let p=self.face.local(point-self.head);
            if self.m.voice>0.10&&p.y< -5.&&p.z>17. {
                let f=(p.y+7.2)/self.m.voice;
                if p.x*p.x+f*f<12.{return 0x6f3d3e;}
            }
            if p.y< -1.7{return RAT_CREAM;}
            return 0xbb9e84;
        }
        if id==HEAD{
            let p=self.face.local(point-self.head);
            if let Some(c)=self.cute_face(p,11.,1.4,5.4,0x352c31,0xe8a9a0){return c;}
            if p.y< -5.&&p.z>2.{return RAT_CREAM;}
            return RAT_FUR;
        }
        let local=self.body.local(point-self.hips);
        if local.y< -3.{RAT_CREAM}else if local.y>8.{0x927563}else{RAT_FUR}
    }

    pub(super) fn rat_accents(&mut self,m:Motion){
        // The generic overlays remain identical; the rat holds cheese instead of yarn.
        let mut other=m;other.yarn=false;
        self.accents(other);
        if m.yarn{
            let p=self.contact;let x=p.x;let y=p.y+5.;
            // A small triangle with round holes, outlined in warm brown.
            self.cheese_triangle(x,y,13.,0x6f4a2d);
            self.cheese_triangle(x,y,11.,0xffcc62);
            self.disk(x-3.4,y+1.5,1.7,0xc9903a);
            self.disk(x+3.6,y+3.,1.6,0xc9903a);
            self.disk(x+0.5,y-3.,1.1,0xc9903a);
        }
        // Short whiskers move with the muzzle; don't draw the far side through the face.
        let face=self.face;
        let head=self.head;
        if face.forward.z> -0.1 {
            for sign in [-1.,1.] {
                if face.right.z*sign< -0.65{continue;}
                for j in 0..3 {
                    let a=head+face.at(sign*7.4,-4.8-j as f64*1.9,21.);
                    let b=head+face.at(sign*(16.+j as f64*1.2),-1.8-j as f64*4.+0.7*(m.time*9.+j as f64).sin(),22.);
                    self.line(a.x,a.y,b.x,b.y,0.48,0x695753);
                }
            }
        }
    }

    fn cheese_triangle(&mut self,x:f64,y:f64,r:f64,color:u32){
        // Fill horizontal rows in model coordinates, preserving supersampling.
        let n=(2.*r*self.k*self.m.extra_scale).ceil().max(1.) as usize;
        for j in 0..=n {
            let t=j as f64/n as f64;
            let yy=y-r*0.83+t*r*1.48;
            let half=r*0.86*t;
            self.line(x-half,yy,x+half,yy,0.55,color);
        }
    }
}
