#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Box4 { pub x: f64, pub y: f64, pub w: f64, pub h: f64 }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sight { pub scale: f64, pub wide: f64, pub tall: f64, pub area: Box4 }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Place { pub window: Box4, pub layer: Box4 }

impl Sight {
    pub fn screen(&self) -> (i32, i32) { ((self.wide * self.scale).round() as i32, (self.tall * self.scale).round() as i32) }

    pub fn work(&self) -> (i32, i32, i32, i32) {
        let (a, s) = (self.area, self.scale);
        ((a.x * s).round() as i32, ((self.tall - a.y - a.h) * s).round() as i32, ((a.x + a.w) * s).round() as i32, ((self.tall - a.y) * s).round() as i32)
    }

    pub fn from_top(&self, x: f64, y: f64) -> (i32, i32) { ((x * self.scale).floor() as i32, (y * self.scale).floor() as i32) }

    pub fn from_bottom(&self, x: f64, y: f64) -> (i32, i32) { self.from_top(x, self.tall - y) }

    pub fn place(&self, at: (i32, i32), size: (i32, i32)) -> Place {
        let s = self.scale;
        let (left, top) = (at.0 as f64 / s, at.1 as f64 / s);
        let (wide, tall) = (size.0.max(1) as f64 / s, size.1.max(1) as f64 / s);
        let (x, y, right, bottom) = (left.floor(), top.floor(), (left + wide).ceil(), (top + tall).ceil());
        Place { window: Box4 { x, y: self.tall - bottom, w: right - x, h: bottom - y }, layer: Box4 { x: left - x, y: bottom - top - tall, w: wide, h: tall } }
    }
}

pub fn pack(at: (i32, i32)) -> isize { ((at.1 & 0xFFFF) << 16 | at.0 & 0xFFFF) as u32 as isize }

pub fn solid(bits: &[u8], size: (i32, i32), at: (i32, i32)) -> bool {
    if at.0 < 0 || at.1 < 0 || at.0 >= size.0 || at.1 >= size.1 { return false; }
    bits.get((at.1 as usize * size.0 as usize + at.0 as usize) * 4 + 3).is_some_and(|a| *a > 0)
}

const NOTCH: f64 = 120.0;
const LINE: f64 = 40.0;

pub fn wheel(delta: f64, precise: bool, step: f64, rest: f64) -> (i16, f64) {
    let wanted = delta * if precise { 1.0 } else { LINE } * NOTCH / step + if rest * delta < 0.0 { 0.0 } else { rest };
    let whole = wanted.trunc().clamp(i16::MIN as f64, i16::MAX as f64);
    (whole as i16, wanted.fract())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RETINA: Sight = Sight { scale: 2.0, wide: 1512.0, tall: 982.0, area: Box4 { x: 0.0, y: 70.0, w: 1512.0, h: 874.0 } };
    const PLAIN: Sight = Sight { scale: 1.0, wide: 1920.0, tall: 1080.0, area: Box4 { x: 60.0, y: 0.0, w: 1860.0, h: 1055.0 } };

    #[test]
    fn work_area_leaves_out_the_menu_bar_and_the_dock() {
        assert_eq!(RETINA.screen(), (3024, 1964));
        assert_eq!(RETINA.work(), (0, 76, 3024, 1824));
        assert_eq!(PLAIN.work(), (60, 25, 1920, 1080));
    }

    #[test]
    fn top_left_window_touches_the_top_of_the_screen() {
        let p = RETINA.place((0, 0), (200, 100));
        assert_eq!(p.window, Box4 { x: 0.0, y: 932.0, w: 100.0, h: 50.0 });
        assert_eq!(p.layer, Box4 { x: 0.0, y: 0.0, w: 100.0, h: 50.0 });
    }

    #[test]
    fn odd_pixels_stay_exact_inside_a_whole_point_window() {
        for at in [(3, 5), (4, 7), (-3, -9), (0, -10000)] {
            for size in [(11, 13), (10, 13), (1, 1)] {
                let p = RETINA.place(at, size);
                for side in [p.window.x, p.window.y, p.window.w, p.window.h] { assert_eq!(side.fract(), 0.0); }
                assert_eq!((p.window.x + p.layer.x) * 2.0, at.0 as f64);
                assert_eq!((RETINA.tall - (p.window.y + p.layer.y + p.layer.h)) * 2.0, at.1 as f64);
                assert_eq!((p.layer.w * 2.0, p.layer.h * 2.0), (size.0 as f64, size.1 as f64));
                assert!(p.layer.x >= 0.0 && p.layer.y >= 0.0 && p.layer.x + p.layer.w <= p.window.w && p.layer.y + p.layer.h <= p.window.h);
            }
        }
    }

    #[test]
    fn both_axes_give_the_same_pointer() {
        assert_eq!(RETINA.from_bottom(10.5, 982.0 - 20.0), (21, 40));
        assert_eq!(RETINA.from_top(10.5, 20.0), (21, 40));
        assert_eq!(RETINA.from_bottom(-5.0, 1000.0), (-10, -36));
    }

    #[test]
    fn packed_points_read_back_like_windows() {
        for at in [(0, 0), (12, 900), (-7, 40), (3000, -2)] {
            let long = pack(at);
            assert_eq!(((long & 0xFFFF) as i16 as i32, (long >> 16 & 0xFFFF) as i16 as i32), at);
        }
    }

    #[test]
    fn only_drawn_pixels_are_solid() {
        let mut bits = vec![0u8; 3 * 2 * 4];
        bits[(3 + 2) * 4 + 3] = 9;
        assert!(solid(&bits, (3, 2), (2, 1)));
        assert!(!solid(&bits, (3, 2), (1, 1)));
        assert!(!solid(&bits, (3, 2), (3, 1)));
        assert!(!solid(&bits, (3, 2), (-1, 0)));
        assert!(!solid(&[], (3, 2), (0, 0)));
    }

    #[test]
    fn trackpad_moves_the_page_by_what_the_finger_moved() {
        let (mut rest, mut moved) = (0.0, 0.0);
        for _ in 0..50 { let (units, left) = wheel(0.3, true, 50.0, rest); rest = left; moved += units as f64 / 120.0 * 50.0; }
        assert!((moved - 15.0).abs() < 0.5);
        assert_eq!(wheel(1.0, false, 60.0, 0.0).0, 80);
        assert!(wheel(-1.0, true, 50.0, 0.9).0 == -2);
    }
}
