// Decode the 24-byte Win32 RAWMOUSE payload, not keyboard input.
#[derive(Default,Clone,Copy)]
pub struct MouseEvents {
    pub down:u8, // left=1, right=2, middle=4
    pub wheel:bool,
    pub motion:bool,
    pub dx:i32,
    pub dy:i32,
    pub absolute:Option<(i32,i32)>,
}
impl MouseEvents {
    pub fn merge(&mut self,other:Self) {
        self.down|=other.down;
        self.wheel|=other.wheel;
        self.motion|=other.motion;
        self.dx=self.dx.saturating_add(other.dx);
        self.dy=self.dy.saturating_add(other.dy);
        if other.absolute.is_some(){self.absolute=other.absolute;}
    }
}
pub fn decode_mouse(bytes:&[u8])->Option<MouseEvents> {
    if bytes.len()<24{return None;}
    let flags=u16::from_le_bytes([bytes[4],bytes[5]]);
    let absolute=u16::from_le_bytes([bytes[0],bytes[1]])&1!=0;
    let x=i32::from_le_bytes(bytes[12..16].try_into().ok()?);
    let y=i32::from_le_bytes(bytes[16..20].try_into().ok()?);
    Some(MouseEvents {
        down:(flags&1!=0) as u8 | (((flags&4!=0) as u8)<<1) | (((flags&16!=0) as u8)<<2),
        wheel:flags&0x400!=0,
        motion:!absolute&&(x!=0||y!=0),
        dx:if absolute{0}else{x},dy:if absolute{0}else{y},
        absolute:if absolute{Some((x,y))}else{None},
    })
}

// Strict mode trusts new raw motion, not a visible cursor or an open time window.
// A late screen update may consume a matching raw vector once, within 35 ms.
#[derive(Default)]
pub struct PointerGate {
    point:Option<(i32,i32)>,
    observed:Option<(i32,i32)>,
    pending:Option<(i32,i32,f64)>,
    last_absolute:Option<(i32,i32)>,
}
impl PointerGate {
    pub fn update(&mut self,point:(i32,i32),mouse:MouseEvents,click:bool,strict:bool,now:f64)->((i32,i32),bool) {
        let observed=self.observed.replace(point).unwrap_or(point);
        let Some(old)=self.point else { self.point=Some(point);self.last_absolute=mouse.absolute;return (point,false); };
        let delta=((point.0 as f64)-(old.0 as f64),(point.1 as f64)-(old.1 as f64));
        let dist=delta.0.hypot(delta.1);
        let observed_delta=((point.0 as f64)-(observed.0 as f64),(point.1 as f64)-(observed.1 as f64));
        let mut absolute_motion=false;
        if let Some(absolute)=mouse.absolute {
            absolute_motion=self.last_absolute!=Some(absolute);
            self.last_absolute=Some(absolute);
        }
        if self.pending.is_some_and(|(_,_,t)|now-t>0.035){self.pending=None;}
        if mouse.motion&&(mouse.dx!=0||mouse.dy!=0) {
            let (dx,dy,_)=self.pending.unwrap_or((0,0,now));
            self.pending=Some((dx.saturating_add(mouse.dx),dy.saturating_add(mouse.dy),now));
        }
        let relative_motion=self.pending.is_some_and(|(dx,dy,_)|{
            let (x,y)=(dx as f64,dy as f64);
            let length=x.hypot(y);
            // Tolerate Windows acceleration, but not a large cursor jump from tiny raw input.
            let matches=|(dx,dy):(f64,f64)|{
                let d=dx.hypot(dy);
                length>0.&&d>0.&&dx*x+dy*y>0.35*d*length&&d<=12.*length+8.
            };
            matches(delta)||matches(observed_delta)
        });
        let accepted_motion=dist>0.&&(!strict||absolute_motion||relative_motion);
        if accepted_motion||click{
            self.point=Some(point);self.pending=None;
        }
        (self.point.unwrap_or(point),accepted_motion)
    }
}

// Raw input handles quick clicks; the polling edge is always a fallback.
// Deduplicate the two reports for the same physical press.
pub struct ButtonFilter {
    previous:u8,
    last:[f64;3],
}
impl Default for ButtonFilter {
    fn default()->Self {Self{previous:0,last:[-10.;3]}}
}
impl ButtonFilter {
    pub fn sample(&mut self,raw:u8,down:u8,now:f64)->u8 {
        let edge=down&!self.previous;
        self.previous=down;
        let reported=(raw|edge)&7;
        let mut accepted=0;
        for i in 0..3 {
            let bit=1u8<<i;
            if reported&bit!=0&&now-self.last[i]>=0.055 {
                self.last[i]=now;accepted|=bit;
            }
        }
        accepted
    }
}
pub fn paw_for(mask:u8)->u8 {
    if mask&4!=0||mask&3==3{3}else{mask&3}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn raw_mouse_layout(){
        let mut p=[0u8;24];p[4..6].copy_from_slice(&0x405u16.to_le_bytes());
        p[12..16].copy_from_slice(&(-7i32).to_le_bytes());
        let e=decode_mouse(&p).unwrap();assert_eq!(e.down,3);assert!(e.wheel&&e.motion);
        assert_eq!(paw_for(e.down),3);assert!(decode_mouse(&p[..8]).is_none());
    }
    #[test]fn input_dedup_and_repeat(){
        let mut b=ButtonFilter::default();
        assert_eq!(b.sample(1,0,0.),1);
        assert_eq!(b.sample(0,1,0.016),0);
        assert_eq!(b.sample(0,1,0.2),0);
        assert_eq!(b.sample(0,0,0.21),0);
        assert_eq!(b.sample(0,1,0.3),1);
        assert_eq!(b.sample(4,0,0.4),4);
    }
    #[test]fn reject_keyboard_warps(){
        let mut p=PointerGate::default();
        let none=MouseEvents::default();
        assert_eq!(p.update((100,100),none,false,true,0.),((100,100),false));
        for j in 1..20 {assert_eq!(p.update((100+j*9,200-j),none,false,true,j as f64*0.1),((100,100),false));}
        let motion=MouseEvents{motion:true,dx:10,dy:12,..none};
        assert_eq!(p.update((200,220),motion,false,true,2.1),((200,220),true));
        assert_eq!(p.update((220,220),none,false,true,2.13),((200,220),false));
        let tiny=MouseEvents{motion:true,dx:1,dy:0,..none};
        assert_eq!(p.update((480,220),tiny,false,true,2.4),((200,220),false));
        assert_eq!(p.update((20,100),none,false,false,2.5),((20,100),true));
    }
    #[test]fn static_absolute_packet_cannot_turn_cat(){
        let mut p=PointerGate::default();
        let same=MouseEvents{absolute:Some((1000,1500)),..MouseEvents::default()};
        assert_eq!(p.update((100,100),same,false,true,0.),((100,100),false));
        assert_eq!(p.update((260,230),same,false,true,0.1),((100,100),false));
        let next=MouseEvents{absolute:Some((1200,1600)),..MouseEvents::default()};
        assert_eq!(p.update((120,110),next,false,true,0.2),((120,110),true));
    }
    #[test]fn late_cursor_sample_consumes_only_matching_motion(){
        let mut p=PointerGate::default();let none=MouseEvents::default();
        p.update((100,100),none,false,true,0.);
        let motion=MouseEvents{motion:true,dx:10,dy:0,..none};
        assert_eq!(p.update((100,100),motion,false,true,0.1),((100,100),false));
        assert_eq!(p.update((110,100),none,false,true,0.12),((110,100),true));
        assert_eq!(p.update((130,100),none,false,true,0.13),((110,100),false));
    }
}
