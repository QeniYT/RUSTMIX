//! Four-position rotary selector, in logical channel units (0 through 3).
pub const INPUT_X: i32 = 112;
pub const OUTPUT_X: i32 = 274;
pub const SELECTOR_Y: i32 = 574;

#[derive(Clone, Copy)]
pub struct Drag {
    pub raw: f32,
    pub last_angle: Option<f32>,
    pub moved: bool,
}

pub fn angle_at(x: i32, y: i32, center_x: i32, center_y: i32) -> Option<f32> {
    let (dx, dy) = ((x - center_x) as f32, (y - center_y) as f32);
    (dx * dx + dy * dy >= 100.).then(|| dy.atan2(dx).to_degrees())
}

pub fn position(angle: f32) -> f32 {
    let a = angle.rem_euclid(360.);
    // The unused bottom arc belongs to the nearest end stop.
    let a = if a < 45. {
        a + 360.
    } else if a < 90. {
        405.
    } else if a < 135. {
        135.
    } else {
        a
    };
    ((a - 135.) / 270. * 3.).clamp(0., 3.)
}

pub fn delta(previous: f32, current: f32) -> f32 {
    (current - previous + 180.).rem_euclid(360.) - 180.
}

pub fn magnetic(raw: f32) -> f32 {
    let raw = raw.clamp(0., 3.);
    let stop = raw.round();
    let distance = (raw - stop).abs();
    let t = ((distance - 0.08) / 0.27).clamp(0., 1.);
    let ease = t * t * (3. - 2. * t);
    stop + (raw - stop) * ease
}

pub fn detent(raw: f32, current: usize) -> usize {
    let mut current = current.min(3);
    while current < 3 && raw > current as f32 + 0.58 {
        current += 1;
    }
    while current > 0 && raw < current as f32 - 0.58 {
        current -= 1;
    }
    current
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stops_and_gap() {
        assert_eq!(position(135.), 0.);
        assert_eq!(position(45.), 3.);
        assert_eq!(position(80.), 3.);
        assert_eq!(position(100.), 0.);
        assert_eq!(delta(179., -179.), 2.);
    }
    #[test]
    fn attraction_and_hysteresis() {
        assert_eq!(magnetic(3.05), 3.);
        assert!((magnetic(1.4) - 1.4).abs() < 0.001);
        assert_eq!(detent(1.55, 1), 1);
        assert_eq!(detent(1.59, 1), 2);
        assert_eq!(detent(1.45, 2), 2);
        assert_eq!(detent(1.4, 2), 1);
        assert_eq!(detent(9., 7), 3);
    }
}
