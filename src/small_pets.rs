use super::*;

const CREAM:u8=50;
const DARK:u8=51;
const PINK:u8=52;
const NOSE:u8=53;
const TUFT:u8=54;
const TUFT_LIGHT:u8=55;
const WING:u8=56;
const WING_LIGHT:u8=57;

impl Renderer {
    // Separate hedgehog model: low snout, small ears and a continuous spiny mantle.
    pub(super) fn build_hedgehog(&mut self,m:Motion){
        self.pose(m,16.);
        let b=self.body;let f=self.face;let p=self.pivot;
        let nap=m.nap;
        let phase=m.phase*1.4;
        let bounce=(1.-(phase*2.).cos())*1.4*m.speed;
        let curl=nap*0.85;
        let sit=m.sit*(1.-nap);
        self.hips=p+b.at(0.,mix(16.+bounce,15.,nap),-9.);
        self.shoulder=p+b.at(0.,mix(15.+bounce+5.*sit,10.,nap),8.);
        self.head=self.shoulder+b.at(0.,mix(3.+3.*m.windup,1.,nap),mix(12.,7.,nap));
        let h=self.head;
        // The mantle overlaps the belly and wraps around both flanks.
        self.oval(self.hips,b,21.,15.,23.-3.*curl,CREAM);
        let mantle=self.hips+b.at(0.,4.,-3.);
        self.oval(mantle,b,22.5,17.5,24.,DARK);
        // Rows follow the surface of an ellipsoid. Each short taper points outward
        // and toward the rear, so the silhouette reads as quills, not curly hair.
        for row in 0..8{
            let z=12.-row as f64*5.;
            let scale=(1.-(z/25.).powi(2)).max(0.10).sqrt();
            let n=(5.+8.*scale).round() as usize;
            for j in 0..n{
                let a=-1.85+3.7*(j as f64+0.5*(row%2) as f64)/(n as f64);
                let x=21.5*scale*a.sin();
                let y=16.2*scale*a.cos();
                let root=mantle+b.at(x,y,z);
                let len=5.6+0.8*((row+j)%3) as f64;
                let tip=root+b.at(a.sin()*len, a.cos()*len*0.92, -3.8-2.*curl);
                let id=if (row+j)%3==0{TUFT_LIGHT}else{TUFT};
                for k in 0..=4{let t=k as f64/4.;self.ball(root.mix(tip,t),mix(3.15,0.85,t),id);}
            }
        }
        for sign in [-1.,1.]{
            for front in [false,true]{
                let cycle=phase+if (sign<0.)==front{PI}else{0.};
                let base=(if front{self.shoulder}else{self.hips})+b.at(sign*10.,-6.,0.);
                let mut foot=p+b.at(sign*11.,3.8+3.3*cycle.cos().max(0.)*m.speed,(if front{16.}else{-14.})+cycle.sin()*6.5*m.speed);
                foot=foot.mix(self.hips+b.at(sign*9.,-11.,if front{11.}else{-8.}),nap);
                if front&&Self::active(sign,m){
                    let up=self.shoulder+b.at(sign*13.,9.,13.);
                    let down=p+b.at(sign*4.,4.,35.);
                    foot=foot+(up-foot)*m.windup+(down-foot)*m.strike;
                    if m.yarn{foot=self.shoulder+b.at(sign*6.,-5.,19.);}
                    self.contact=foot;
                }
                self.creature_limb(base,base.mix(foot,0.5),foot,4.2,3.2,LEG);
                self.oval(foot,b,4.6,3.2,5.,FOOT);
            }
        }
        self.oval(h,f,16.,13.5,16.,HEAD);
        for sign in [-1.,1.]{
            let ear=h+f.at(sign*12.5,8.-2.*nap,-1.);
            self.oval(ear,f,4.5,4.7,3.,EAR);
            self.oval(ear+f.at(0.,0.,2.3),f,2.6,2.7,1.3,PINK);
        }
        // A tapered protruding muzzle is the essential hedgehog profile.
        self.oval(h+f.at(0.,-5.,12.),f,10.5,7.1,10.,CREAM);
        self.oval(h+f.at(0.,-4.,19.),f,6.,4.5,5.7,CREAM);
        self.oval(h+f.at(0.,-2.5,24.),f,3.8,3.1,2.8,NOSE);
    }

    pub(super) fn build_small_pet(&mut self,m:Motion){
        let hamster=self.coat==HAMSTER;
        let stoat=self.coat==STOAT;
        let red=self.coat==RED_PANDA;
        let nap=m.nap;
        let sit=m.sit*(1.-nap);
        let phase=m.phase*if hamster{1.7}else if stoat{1.35}else{0.95};
        let bounce=(1.-(phase*2.).cos())*1.8*m.speed;
        self.pose(m,18.);
        let b=self.body;let f=self.face;let p=self.pivot;
        let length=if stoat{22.}else if red{15.}else{6.5};
        let height=if stoat{15.}else{17.};
        let width=if stoat{13.}else{18.};
        self.hips=p+b.at(0.,mix(height+bounce,10.,nap),-length);
        self.shoulder=p+b.at(0.,mix(height+bounce+11.*sit+0.6*(m.time*4.).sin(),10.,nap)+3.*m.windup-4.*m.strike,length*0.62-5.*sit);
        self.head=self.shoulder+b.at(0.,mix(12.+3.*sit,5.,nap)+2.*m.voice,if stoat{13.}else{12.});
        let h=self.head;
        // Soft bean-shaped bodies, with separate silhouettes and tails.
        self.oval(self.hips,b,width,if stoat{12.}else{17.},if stoat{24.}else{19.},BODY);
        self.oval(self.shoulder,b,width*0.88,14.,if stoat{22.}else{17.},BODY);
        if stoat{self.oval(self.hips.mix(self.shoulder,0.48),b,13.2,12.7,25.,BODY);}
        if stoat||red{
            let root=self.hips+b.at(0.,1.,-14.);
            let wave=(m.time*4.-phase*0.4).sin();
            let mid=root+b.at(8.*wave,mix(8.,-3.,nap),-15.);
            let tip=root+b.at(mix(17.*wave,28.,nap),mix(if red{10.}else{16.},-3.,nap),mix(-32.,10.,nap));
            for j in 0..=32{
                let t=j as f64/32.;
                self.ball(root.curve(mid,tip,t),if red{mix(8.7,5.4,t)+1.8*(PI*t).sin()}else{mix(4.5,2.1,t)},TAIL+(j/2) as u8);
            }
        }else if hamster{
            self.ball(self.hips+b.at(0.,-1.,-17.),3.5,CREAM);
        }
        for sign in [-1.,1.]{
            for front in [false,true]{
                let cycle=phase+if (sign<0.)==front{PI}else{0.};
                let spread=width*0.57;
                let a=(if front{self.shoulder}else{self.hips})+b.at(sign*spread,-5.,0.);
                let stride=if stoat{13.}else if hamster{7.}else{8.};
                let mut end=p+b.at(sign*spread,4.+cycle.cos().max(0.)*4.*m.speed,(if front{length*0.62+8.}else{-length-3.})+cycle.sin()*stride*m.speed);
                end=end.mix(p+b.at(sign*spread,4.,if front{length*0.62+8.}else{-length*0.55}),nap);
                if front{
                    end=end.mix(self.shoulder+b.at(sign*8.,-7.,14.),sit);
                    if Self::active(sign,m){
                        let up=self.shoulder+b.at(sign*14.,11.,13.);
                        let down=p+b.at(sign*4.,4.,38.);
                        end=end+(up-end)*m.windup+(down-end)*m.strike;
                        if m.yarn{end=self.shoulder+b.at(sign*7.,-6.,20.);}
                        self.contact=end;
                    }
                }
                self.creature_limb(a,a.mix(end,0.5),end,if red{6.3}else{5.0},4.,LEG);
                self.oval(end,b,5.2,3.8,6.,FOOT);
            }
        }
        let (rx,ry,rz)=if hamster{(23.,22.,21.)}else if red{(23.5,21.5,21.)}else{(19.5,18.,19.)};
        self.oval(h,f,rx,ry,rz,HEAD);
        for sign in [-1.,1.]{
            let twitch=(m.time*5.+sign*2.).sin()*0.7*(1.-nap);
            let a=h+f.at(sign*(rx*0.72),ry*0.75-3.*nap+twitch,-3.);
            if red{
                let tip=a+f.at(sign*2.8,7.5,0.);
                for j in 0..=7{
                    let t=j as f64/7.;
                    let center=a.mix(tip,t);
                    self.oval(center,f,mix(8.6,3.5,t),mix(5.3,3.4,t),mix(5.3,3.6,t),EAR);
                    self.oval(center+f.at(0.,0.,4.0),f,mix(5.8,2.1,t),mix(4.0,2.2,t),2.1,CREAM);
                }
            }else{
                let size=if hamster{7.0}else{5.9};
                self.oval(a,f,size,size*0.92,4.6,EAR);
                self.oval(a+f.at(0.,0.,3.4),f,size*0.60,size*0.57,1.8,PINK);
            }
        }
        if hamster{
            for sign in [-1.,1.]{
                self.oval(h+f.at(sign*12.,-10.,12.5),f,9.7,6.3,7.9,CREAM);
            }
            self.oval(h+f.at(0.,-6.,20.),f,2.7,2.1,2.1,NOSE);
        }else if red{
            self.oval(h+f.at(0.,-6.5,16.),f,9.8,6.2,7.,CREAM);
            self.oval(h+f.at(0.,-4.8,22.),f,3.5,2.4,2.5,NOSE);
        }else{
            self.oval(h+f.at(0.,-6.,17.),f,8.5,6.,6.4,CREAM);
            self.oval(h+f.at(0.,-4.5,22.),f,3.2,2.4,2.3,NOSE);
        }
    }

    pub(super) fn build_tit(&mut self,m:Motion){
        self.pose(m,18.);
        let b=self.body;let f=self.face;let p=self.pivot;
        let flight=m.speed.max(m.reach*0.40)*(1.-m.nap);
        let beat=(m.phase*1.8+m.time*6.).sin();
        let rise=10.*flight+2.*beat.abs()*flight;
        self.hips=p+b.at(0.,mix(17.+rise,10.,m.nap),-7.);
        self.shoulder=p+b.at(0.,mix(23.+rise,13.,m.nap),2.);
        self.head=self.shoulder+b.at(0.,mix(13.+3.*m.windup,5.,m.nap),8.);
        let h=self.head;
        // Characteristic long black-and-white tail, softly rounded at the tips.
        for j in -1i32..=1{
            let root=self.hips+b.at(j as f64*3.,2.,-14.);
            let end=root+b.at(j as f64*4.+4.*beat*flight,6.+7.*flight,-35.+j.abs() as f64*4.);
            self.creature_limb(root,root.mix(end,0.55),end,3.4,2.1,if j==0{DARK}else{WING});
            if j!=0{self.creature_limb(root.mix(end,0.43)+b.at(j as f64*1.4,0.8,0.),root.mix(end,0.72)+b.at(j as f64*1.4,0.8,0.),end+b.at(j as f64*0.8,0.5,0.),1.2,0.9,WING_LIGHT);}
        }
        self.oval(self.hips,b,18.,16.,21.,BODY);
        self.oval(self.shoulder,b,20.,18.,19.,BODY);
        for sign in [-1.,1.]{
            let deploy=(flight+0.65*m.windup+0.45*m.strike).min(1.);
            let a=self.shoulder+b.at(sign*12.,1.,-2.);
            let elbow=a+b.at(sign*mix(3.,15.,deploy),mix(-5.,8.+beat*11.,deploy),-8.);
            let tip=elbow+b.at(sign*mix(1.,14.,deploy),mix(-4.,beat*8.,deploy),-12.);
            self.creature_limb(a,elbow,tip,8.,3.2,WING);
            self.creature_limb(a+b.at(sign*3.,1.,-2.),elbow+b.at(sign*2.,1.,0.),tip,2.5,1.6,WING_LIGHT);
            let foot=p+b.at(sign*6.5,3.+rise*0.75,5.+5.*flight);
            self.creature_limb(self.hips+b.at(sign*5.,-8.,2.),foot+b.at(0.,2.,-1.),foot,2.6,2.,FOOT);
            self.oval(foot+b.at(0.,0.,2.),b,4.6,1.8,4.7,FOOT);
            if Self::active(sign,m){self.contact=tip;}
        }
        self.oval(h,f,23.,22.,21.,HEAD);
        self.oval(h+f.at(0.,-4.,20.),f,3.3,2.3,3.5,NOSE);
        if m.voice>0.1{self.oval(h+f.at(0.,-6.-2.*m.voice,20.),f,2.5,1.5,2.5,NOSE);}
    }

    pub(super) fn small_pet_pigment(&self,point:V,id:u8)->u32{
        let p=self.face.local(point-self.head);
        let q=self.body.local(point-self.hips);
        let (fur,cream,dark,pink)=match self.coat{
            HEDGEHOG=>(0xc5a486,0xffecd6,0x76574a,0xeab5a3),
            HAMSTER=>(0xe2b780,0xfff1dc,0xb78961,0xefb3a9),
            STOAT=>(0xfff8ed,0xfff6e6,0x50434a,0xe4b6af),
            RED_PANDA=>(0xcd7952,0xffead3,0x65413c,0xf0b6a4),
            _=>(0xfffdf8,0xfff9f6,0x544b57,0xf2c5cc)
        };
        if id==NOSE{
            if self.coat==HEDGEHOG&&(p.x+1.1).powi(2)+(p.y+1.5).powi(2)<0.8&&p.z>25.{return 0xbfa59a;}
            return if self.coat==HAMSTER{0xbe817d}else{0x4b3a40};
        }
        if id==PINK{return pink;}
        if id==DARK{return dark;}
        if id==TUFT{return 0x92715c;}
        if id==TUFT_LIGHT{return 0xb5997e;}
        if id==WING{return 0x6d626e;}
        if id==WING_LIGHT{return 0xe9d6d7;}
        if id>=TAIL&&id<40{
            return if self.coat==STOAT{if id>=TAIL+12{0x55454a}else{fur}}
                else if (id-TAIL)%6<3{0x9d523f}else{0xe29961};
        }
        if id==EAR{return if self.coat==HAMSTER{0xc99d73}else if self.coat==RED_PANDA{0xbe6b4e}else if self.coat==HEDGEHOG{0xaa846c}else{fur};}
        if id==HEAD{
            let x=p.x.abs();
            let mut tone=fur;
            if self.coat==RED_PANDA{
                if p.z>3.&&((x-14.)/8.).powi(2)+((p.y+5.)/12.).powi(2)<1.{tone=cream;}
                if p.z>4.&&((x-10.)/6.6).powi(2)+((p.y-5.)/5.0).powi(2)<1.{tone=0xfce4ca;}
                if p.z>6.&&((x-11.)/6.).powi(2)+((p.y+0.4)/6.5).powi(2)<1.{tone=0x9d5443;}
            }else if self.coat==HAMSTER{
                if p.z>5.&&p.y< -3.{tone=cream;}
                // Roborovski hamsters have pale eyebrow spots and no dorsal stripe.
                if p.z>5.&&((x-10.5)/6.).powi(2)+((p.y-10.)/3.2).powi(2)<1.{tone=0xfff4dc;}
            }else if self.coat==HEDGEHOG{tone=cream;}
            let (eye,eye_y,eye_r)=match self.coat{HEDGEHOG=>(8.2,2.5,4.25),HAMSTER=>(10.5,3.0,5.3),STOAT=>(9.0,1.5,4.9),LONG_TAILED_TIT=>(10.1,0.8,5.1),_=>(11.,1.,5.4)};
            if let Some(c)=self.cute_face(p,eye,eye_y,eye_r,0x372c33,pink){return c;}
            if self.coat==LONG_TAILED_TIT&&p.z>10.&&x<2.1&&(p.y+8.).abs()<0.8{return 0xb58e94;}
            return tone;
        }
        if id==CREAM{
            if p.z>12.&&p.x.abs()<4.5{
                let opening=0.8+self.m.voice*3.;
                if (p.x/3.4).powi(2)+((p.y+9.)/opening).powi(2)<1.{return 0xa77774;}
            }
            // Pale cheeks, not flat translucent overlays.
            if self.coat==HAMSTER&&p.z>14.&&((p.x.abs()-13.)/4.).powi(2)+((p.y+9.)/2.1).powi(2)<1.{return pink;}
            return cream;
        }
        if id==LEG||id==FOOT{
            return match self.coat{RED_PANDA=>dark,LONG_TAILED_TIT=>0xa58a85,HAMSTER=>if id==FOOT{pink}else{fur},HEDGEHOG=>if id==FOOT{0xa78875}else{cream},_=>cream};
        }
        if self.coat==LONG_TAILED_TIT&&q.y<0.&&q.x.abs()>8.{return 0xf0d9d7;}
        if q.y< -4.{cream}else{fur}
    }

    pub(super) fn small_pet_accents(&mut self,m:Motion){
        let mut common=m;common.yarn=false;self.accents(common);
        if !m.yarn{return;}
        let x=self.contact.x;let y=self.contact.y+4.;
        match self.coat{
            HEDGEHOG=>{
                self.disk(x,y,8.5,0xd77a7b);
                self.disk(x-2.,y-2.,2.4,0xffbca6);
                self.line(x,y-6.,x+2.,y-11.,1.5,0x7e985d);
            },
            HAMSTER=>{
                self.disk(x,y,7.,0xd7b27e);
                self.line(x-2.,y-4.,x+2.,y+4.,1.1,0x986b50);
            },
            STOAT=>{
                self.disk(x,y,8.,0x9abdc1);
                self.disk(x-2.5,y-2.5,2.4,0xe4f2e9);
            },
            RED_PANDA=>{
                self.line(x-6.,y+8.,x+5.,y-8.,2.3,0x789e68);
                self.line(x,y-1.,x+9.,y-5.,2.9,0x9ac487);
                self.line(x-1.,y+4.,x-8.,y-1.,2.6,0x9ac487);
            },
            _=>{
                self.disk(x,y,5.5,0xe5bf85);
                self.disk(x-1.,y-1.,1.4,0xffe4ba);
            }
        }
    }
}
