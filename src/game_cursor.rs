// Cursor concealment and parking are independent of the pet animator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum GameCursorMode {
    #[default]
    ScreenBottom = 0,
    WindowTop = 1,
    WindowBottom = 2,
    Hide = 3,
    Follow = 4,
    ScreenBottomRight = 5,
}

impl GameCursorMode {
    pub fn manual_rest(self) -> Self {
        match self { Self::Hide | Self::Follow => Self::ScreenBottom, _ => self }
    }
    pub fn from_number(n: u32) -> Self {
        match n {
            1 => Self::WindowTop,
            2 => Self::WindowBottom,
            3 => Self::Hide,
            4 => Self::Follow,
            5 => Self::ScreenBottomRight,
            _ => Self::ScreenBottom,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum ParkPose {
    #[default]
    Sleep = 0,
    Sit = 1,
    Lie = 2,
    Idle = 3,
}
impl ParkPose {
    pub fn from_number(n: u32) -> Self {
        match n { 1 => Self::Sit, 2 => Self::Lie, 3 => Self::Idle, _ => Self::Sleep }
    }
}

// CURSOR_SHOWING and CURSOR_SUPPRESSED are reported by GetCursorInfo.
pub fn cursor_visible(flags: u32) -> bool {
    flags & 1 != 0 && flags & 2 == 0
}

// The cursor must be captured, not merely hidden. A launcher may draw its own cursor.
#[derive(Default)]
pub struct CaptureProbe {
    anchor: Option<(i32, i32)>,
    first_motion: f64,
    last_motion: f64,
    raw_distance: u32,
    samples: u32,
    locked: bool,
}
impl CaptureProbe {
    pub fn update(&mut self, hidden: bool, clip: Option<Rect>, point: (i32,i32), raw: (i32,i32), now: f64) -> bool {
        if !hidden { *self=Self::default(); return false; }
        if let Some(r)=clip.filter(|r|r.valid()) {
            if r.width()<=8 && r.height()<=8 { *self=Self::default(); return true; }
            // Pushing the mouse against a display or confinement edge is not capture evidence.
            if point.0<=r.left.saturating_add(2) || point.0>=r.right.saturating_sub(3) ||
               point.1<=r.top.saturating_add(2) || point.1>=r.bottom.saturating_sub(3) {
                *self=Self::default(); return false;
            }
        }
        let moved=self.anchor.map_or(true,|p| {
            (p.0 as i64-point.0 as i64).abs()+(p.1 as i64-point.1 as i64).abs()>3
        });
        if moved {
            *self=Self{anchor:Some(point),..Self::default()};
            return false;
        }
        if self.locked { return true; }
        if now-self.last_motion>0.35 { self.raw_distance=0; self.samples=0; }
        let distance=raw.0.unsigned_abs().saturating_add(raw.1.unsigned_abs());
        if distance>0 {
            if self.samples==0 { self.first_motion=now; }
            self.last_motion=now;
            self.samples=self.samples.saturating_add(1);
            self.raw_distance=self.raw_distance.saturating_add(distance);
            if self.samples>=3 && self.raw_distance>=24 && now-self.first_motion>=0.10 {
                self.locked=true;
            }
        }
        self.locked
    }
}

// A sustained capture signal activates the configured behavior.
#[derive(Default)]
pub struct GameCursorGate {
    pub active: bool,
    pending: Option<(bool, f64)>,
}
impl GameCursorGate {
    pub fn update(&mut self, special: bool, now: f64, delay_seconds: u32) -> bool {
        if special == self.active {
            self.pending = None;
        } else {
            let start = match self.pending {
                Some((v, t)) if v == special => t,
                _ => { self.pending = Some((special, now)); now }
            };
            let delay = if special { delay_seconds.clamp(1, 3) as f64 } else { 0.18 };
            if now - start >= delay {
                self.active = special;
                self.pending = None;
            }
        }
        self.active
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32, pub top: i32, pub right: i32, pub bottom: i32,
}
impl Rect {
    pub fn width(self) -> i32 { self.right.saturating_sub(self.left).max(0) }
    pub fn height(self) -> i32 { self.bottom.saturating_sub(self.top).max(0) }
    pub fn valid(self) -> bool { self.width() > 0 && self.height() > 0 }
    fn intersection(self, r: Self) -> Self {
        Self { left: self.left.max(r.left), top: self.top.max(r.top), right: self.right.min(r.right), bottom: self.bottom.min(r.bottom) }
    }
}

pub fn parking_area(work: Rect, monitor: Rect, dpi: f64) -> Option<Rect> {
    if !monitor.valid() || !work.valid() { return None; }
    let work = work.intersection(monitor);
    let margin = (10. * dpi).round().max(4.) as i32;
    // rcWork normally excludes the taskbar. If it is auto-hidden (or absent),
    // leave a small extra lower-edge clearance for the Windows taskbar.
    let bottom = if work.bottom == monitor.bottom { (48. * dpi).round() as i32 } else { margin };
    let area = Rect {
        left: work.left.saturating_add(margin),
        top: work.top.saturating_add(margin),
        right: work.right.saturating_sub(margin),
        bottom: work.bottom.saturating_sub(bottom),
    };
    area.valid().then_some(area)
}

pub fn parking_position(mode: GameCursorMode, safe: Rect, window: Option<(Rect, i32)>, w: i32, h: i32, gap: i32) -> Option<(i32, i32)> {
    if w <= 0 || h <= 0 || w > safe.width() || h > safe.height() { return None; }
    let screen = (if mode == GameCursorMode::ScreenBottomRight { safe.right - w } else { safe.left }, safe.bottom - h);
    let (r, client_top) = match window {
        Some((r, t)) if r.valid() => (r, t),
        _ => return Some(screen),
    };
    let target = safe.intersection(r);
    if !target.valid() { return Some(screen); }
    match mode {
        GameCursorMode::WindowTop => {
            // Prefer the empty strip beside a window, so the title and icon remain visible.
            let outside_x = r.left.saturating_sub(w).saturating_sub(gap);
            if outside_x >= safe.left && outside_x <= safe.right - w {
                return Some((outside_x, target.top.clamp(safe.top, safe.bottom - h)));
            }
            // Maximized/full-screen or no space beside it: sit below the title bar.
            let x = target.left;
            let y = target.top.max(client_top.saturating_add(gap));
            if x <= target.right - w && y <= target.bottom - h { Some((x, y)) } else { Some(screen) }
        }
        GameCursorMode::WindowBottom => {
            if target.width() >= w && target.height() >= h { Some((target.left, target.bottom - h)) } else { Some(screen) }
        }
        _ => Some(screen),
    }
}

pub fn parking_size(w: usize, h: usize, safe: Rect, compact: bool, dpi: f64) -> Option<(usize, usize)> {
    if w == 0 || h == 0 || !safe.valid() { return None; }
    let factor = (safe.width() as f64 / w as f64).min(safe.height() as f64 / h as f64).min(1.);
    let factor = if compact { factor.min(152. * dpi / w as f64) } else { factor };
    let sw = (w as f64 * factor).floor() as usize;
    let sh = (h as f64 * factor).floor() as usize;
    (sw >= 16 && sh >= 16).then_some((sw, sh))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sustained_special_cursor_uses_user_delay() {
        assert_eq!(GameCursorMode::from_number(5), GameCursorMode::ScreenBottomRight);
        for delay in 1..=3 {
            let mut gate = GameCursorGate::default();
            // A confirmed capture signal remains active during stationary periods.
            assert!(!gate.update(true, 0., delay));
            assert!(!gate.update(true, delay as f64 - 0.1, delay));
            assert!(gate.update(true, delay as f64, delay));
            // Ordinary cursor recovery uses a much shorter fixed debounce.
            assert!(gate.update(false, 5., delay));
            assert!(gate.update(false, 5.1, delay));
            assert!(!gate.update(false, 5.2, delay));
        }
    }
    #[test] fn visible_and_hidden_free_cursors_never_park() {
        let mut p=CaptureProbe::default();
        let mut g=GameCursorGate::default();
        let bounds=Rect {left:0,top:0,right:1920,bottom:1080};
        for hidden in [false,true] {
            for i in 0..=100 {
                let now=i as f64 * 0.1 + if hidden { 15. } else { 0. };
                let captured=p.update(hidden,Some(bounds),(100+i*6,100),(6,0),now);
                assert!(!g.update(captured,now,2));
            }
            // A launcher remains safe even when its cursor stops moving.
            assert!(!p.update(hidden,Some(bounds),(700,100),(0,0),if hidden { 30. } else { 12. }));
        }
        assert!(cursor_visible(1));
        assert!(!cursor_visible(0));
        assert!(!cursor_visible(2));
    }
    #[test] fn capture_evidence_and_recovery() {
        let mut p=CaptureProbe::default();
        let mut g=GameCursorGate::default();
        let pos=(400,300);
        let bounds=Rect {left:0,top:0,right:1920,bottom:1080};
        assert!(!p.update(true,Some(bounds),pos,(0,0),0.));
        assert!(!p.update(true,Some(bounds),pos,(10,0),0.1));
        assert!(!p.update(true,Some(bounds),pos,(10,0),0.2));
        assert!(p.update(true,Some(bounds),pos,(10,0),0.3));
        assert!(!g.update(true,0.3,2));
        assert!(p.update(true,Some(bounds),pos,(0,0),2.4));
        assert!(g.update(true,2.4,2));
        assert!(!p.update(true,Some(bounds),(420,300),(20,0),2.5));
        assert!(g.update(false,2.5,2));
        assert!(!g.update(false,2.7,2));
        let clipped=Rect {left:400,top:300,right:401,bottom:301};
        assert!(p.update(true,Some(clipped),pos,(0,0),3.));
        assert!(!p.update(false,Some(clipped),pos,(0,0),3.1));
        for i in 0..20 {
            assert!(!p.update(true,Some(bounds),(0,300),(-20,0),4.+i as f64));
        }
    }
    #[test] fn manual_rest_always_has_a_parking_position() {
        assert_eq!(GameCursorMode::Hide.manual_rest(),GameCursorMode::ScreenBottom);
        assert_eq!(GameCursorMode::Follow.manual_rest(),GameCursorMode::ScreenBottom);
        assert_eq!(GameCursorMode::ScreenBottomRight.manual_rest(),GameCursorMode::ScreenBottomRight);
        assert_eq!(GameCursorMode::WindowTop.manual_rest(),GameCursorMode::WindowTop);
    }
    #[test] fn transient_cursor_changes_restart_timer() {
        let mut gate = GameCursorGate::default();
        assert!(!gate.update(true, 0., 2));
        assert!(!gate.update(true, 1.9, 2));
        assert!(!gate.update(false, 2., 2));
        assert!(!gate.update(true, 2.1, 2));
        assert!(!gate.update(true, 4., 2));
        assert!(gate.update(true, 4.2, 2));
        assert!(gate.update(false, 5., 2));
        assert!(gate.update(true, 5.1, 2));
    }
    #[test] fn focus_switch_can_clear_previous_cursor_state() {
        let mut gate = GameCursorGate::default();
        gate.update(true, 0., 2);
        assert!(gate.update(true, 2., 2));
        // Native focus changes clear stale timing without identifying the application.
        gate = GameCursorGate::default();
        assert!(!gate.update(true, 3., 2));
        assert!(!gate.update(true, 4.9, 2));
        assert!(gate.update(true, 5., 2));
    }
    #[test] fn parking_preserves_size_by_default() {
        let safe = Rect { left: 5, top: 5, right: 1005, bottom: 805 };
        assert_eq!(parking_size(300, 240, safe, false, 1.), Some((300, 240)));
        assert_eq!(parking_size(300, 240, safe, true, 1.), Some((152, 121)));
        assert_eq!(parking_position(GameCursorMode::ScreenBottomRight, safe, None, 300, 240, 8), Some((705, 565)));
        let tiny = Rect { right: 105, bottom: 85, ..safe };
        assert_eq!(parking_size(300, 240, tiny, false, 1.), Some((100, 80)));
    }
    #[test] fn parking_avoids_taskbar_and_negative_monitor_origin() {
        let mon = Rect { left: -1920, top: -100, right: 0, bottom: 980 };
        let work = Rect { bottom: 940, ..mon };
        let safe = parking_area(work, mon, 1.).unwrap();
        let result = parking_position(GameCursorMode::ScreenBottom, safe, None, 150, 130, 8).unwrap();
        assert_eq!(result, (-1910, 800));
        assert_eq!(parking_area(mon, mon, 1.).unwrap().bottom, 932);
        assert!(parking_position(GameCursorMode::ScreenBottom, safe, None, 2000, 100, 8).is_none());
    }
    #[test] fn window_positions_and_fallback() {
        let safe = Rect { left: 10, top: 10, right: 990, bottom: 750 };
        let window = Rect { left: 300, top: 100, right: 800, bottom: 650 };
        assert_eq!(parking_position(GameCursorMode::WindowTop, safe, Some((window, 130)), 100, 90, 8), Some((192, 100)));
        assert_eq!(parking_position(GameCursorMode::WindowBottom, safe, Some((window, 130)), 100, 90, 8), Some((300, 560)));
        let maximized = Rect { left: 0, top: 0, right: 1000, bottom: 800 };
        assert_eq!(parking_position(GameCursorMode::WindowTop, safe, Some((maximized, 32)), 100, 90, 8), Some((10, 40)));
        let tiny = Rect { left: 0, top: 0, right: 40, bottom: 40 };
        assert_eq!(parking_position(GameCursorMode::WindowBottom, safe, Some((tiny, 20)), 100, 90, 8), Some((10, 660)));
    }
}
