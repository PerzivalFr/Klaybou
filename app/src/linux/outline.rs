pub type Area = (i32, i32, i32, i32);

pub fn drawn(pixels: &[u8], size: (i32, i32), cell: i32, faint: u8) -> Vec<Area> {
    let (wide, tall) = size;
    if wide <= 0 || tall <= 0 || pixels.len() < (wide * tall * 4) as usize { return Vec::new(); }
    let columns = (wide + cell - 1) / cell;
    let (mut done, mut open): (Vec<Area>, Vec<Area>) = (Vec::new(), Vec::new());
    let mut full = vec![false; columns as usize];
    for top in (0..tall).step_by(cell as usize) {
        full.fill(false);
        let bottom = (top + cell).min(tall);
        for row in pixels[(top * wide * 4) as usize..(bottom * wide * 4) as usize].chunks_exact(wide as usize * 4) {
            for (slot, part) in full.iter_mut().zip(row.chunks(cell as usize * 4)) { *slot |= part.iter().skip(3).step_by(4).any(|a| *a > faint); }
        }
        let mut band = Vec::new();
        let mut x = 0;
        while x < columns {
            let from = x;
            while x < columns && full[x as usize] { x += 1; }
            if x > from { band.push((from * cell, top, (x * cell).min(wide), bottom)); }
            x += 1;
        }
        if !band.is_empty() && band.len() == open.len() && band.iter().zip(&open).all(|(a, b)| (a.0, a.2) == (b.0, b.2)) { for o in &mut open { o.3 = bottom; } } else { done.append(&mut open); open = band; }
    }
    done.append(&mut open);
    done
}

pub fn within(part: Area, size: (i32, i32)) -> Area {
    let (left, top) = (part.0.clamp(0, size.0), part.1.clamp(0, size.1));
    (left, top, part.2.clamp(left, size.0), part.3.clamp(top, size.1))
}

pub fn rows(part: Area, most: usize) -> Vec<Area> {
    let line = (part.2 - part.0).max(0) as usize * 4;
    if line == 0 { return Vec::new(); }
    let step = (most / line).max(1);
    (part.1..part.3).step_by(step).map(|y| (part.0, y, part.2, (y + step as i32).min(part.3))).collect()
}

pub fn ink(pixels: &[u8], wide: i32, part: Area, alpha: u8, solid: bool, swapped: bool) -> Vec<u8> {
    let mut made = Vec::with_capacity(((part.2 - part.0) * (part.3 - part.1) * 4).max(0) as usize);
    for y in part.1..part.3 { made.extend_from_slice(&pixels[((y * wide + part.0) * 4) as usize..((y * wide + part.2) * 4) as usize]); }
    if solid {
        for p in made.chunks_exact_mut(4) { let a = p[3] as u32; if a > 0 { for c in &mut p[..3] { *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8; } } p[3] = 255; }
    } else if alpha < 255 {
        for c in &mut made { *c = ((*c as u32 * alpha as u32 + 127) / 255) as u8; }
    }
    if swapped { for p in made.chunks_exact_mut(4) { p.reverse(); } }
    made
}

pub fn room(whole: Area, free: Area, others: &[Area]) -> Area {
    if free.2 <= free.0 || free.3 <= free.1 { return whole; }
    let panel = |edge: i32, free: i32, others: &mut dyn Iterator<Item = i32>| others.filter(|o| *o >= free && *o < edge).map(|o| o - free).min().unwrap_or((edge - free).max(0));
    let left = panel(-whole.0, -free.0, &mut others.iter().map(|o| -o.0));
    let top = panel(-whole.1, -free.1, &mut others.iter().map(|o| -o.1));
    let right = panel(whole.2, free.2, &mut others.iter().map(|o| o.2));
    let bottom = panel(whole.3, free.3, &mut others.iter().map(|o| o.3));
    let kept = (whole.0 + left, whole.1 + top, whole.2 - right, whole.3 - bottom);
    if kept.2 - kept.0 < 200 || kept.3 - kept.1 < 200 { whole } else { kept }
}

pub fn rate(clock: u32, across: u16, down: u16, flags: u32) -> f64 {
    let lines = down as f64 * if flags & 32 != 0 { 2.0 } else { 1.0 } / if flags & 16 != 0 { 2.0 } else { 1.0 };
    if across == 0 || lines == 0.0 || clock == 0 { return 60.0; }
    (clock as f64 / across as f64 / lines).clamp(60.0, 142.0)
}

pub fn spot(x: i32, y: i32) -> isize { ((y & 0xFFFF) << 16 | x & 0xFFFF) as u32 as isize }

pub fn shrunk(pixels: &[u8], from: usize, to: usize) -> Vec<u8> {
    let mut made = Vec::with_capacity(to * to * 4);
    for y in 0..to {
        for x in 0..to {
            let (rows, columns) = (y * from / to..((y + 1) * from).div_ceil(to), x * from / to..((x + 1) * from).div_ceil(to));
            let mut sum = [0u32; 4];
            let mut count = 0;
            for v in rows { for u in columns.clone() { let p = &pixels[(v * from + u) * 4..][..4]; let a = p[3] as u32; for k in 0..3 { sum[k] += p[k] as u32 * a; } sum[3] += a; count += 1; } }
            let a = sum[3].max(1);
            made.extend([(sum[0] / a) as u8, (sum[1] / a) as u8, (sum[2] / a) as u8, (sum[3] / count) as u8]);
        }
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(wide: i32, tall: i32, full: impl Fn(i32, i32) -> bool) -> Vec<u8> { (0..wide * tall).flat_map(|i| [9, 9, 9, if full(i % wide, i / wide) { 200 } else { 10 }]).collect() }

    #[test]
    fn finds_what_is_drawn() {
        assert_eq!(drawn(&picture(8, 6, |x, y| x > 1 && y < 4), (8, 6), 1, 24), [(2, 0, 8, 4)]);
        assert_eq!(drawn(&picture(10, 10, |x, y| x == 9 && y == 9), (10, 10), 4, 24), [(8, 8, 10, 10)]);
        assert_eq!(drawn(&picture(6, 3, |x, y| y != 1 || x < 2 || x > 3), (6, 3), 1, 24), [(0, 0, 6, 1), (0, 1, 2, 2), (4, 1, 6, 2), (0, 2, 6, 3)]);
        assert!(drawn(&picture(4, 4, |_, _| false), (4, 4), 4, 24).is_empty() && drawn(&[], (4, 4), 4, 24).is_empty());
    }

    #[test]
    fn covers_each_pixel_once() {
        let round = |x: i32, y: i32| (x - 20).pow(2) + (y - 15).pow(2) < 200;
        let all = drawn(&picture(40, 30, round), (40, 30), 1, 127);
        for y in 0..30 { for x in 0..40 { assert_eq!(all.iter().filter(|a| x >= a.0 && x < a.2 && y >= a.1 && y < a.3).count(), round(x, y) as usize); } }
    }

    #[test]
    fn cuts_big_pictures() {
        assert_eq!(rows((0, 0, 100, 10), 1700), [(0, 0, 100, 4), (0, 4, 100, 8), (0, 8, 100, 10)]);
        assert_eq!(rows((5, 2, 100, 3), 10), [(5, 2, 100, 3)]);
        assert!(rows((3, 0, 3, 9), 100).is_empty());
        assert_eq!(within((-5, 2, 90, 99), (40, 30)), (0, 2, 40, 30));
        assert_eq!(within((50, 50, 60, 60), (40, 30)), (40, 30, 40, 30));
    }

    #[test]
    fn mixes_the_ink() {
        let pixels = [10, 20, 30, 40, 100, 100, 100, 200, 0, 0, 0, 0, 1, 2, 3, 255];
        assert_eq!(ink(&pixels, 2, (1, 0, 2, 2), 255, false, false), [100, 100, 100, 200, 1, 2, 3, 255]);
        assert_eq!(ink(&pixels, 2, (1, 0, 2, 1), 128, false, false), [50, 50, 50, 100]);
        assert_eq!(ink(&pixels, 2, (1, 0, 2, 1), 128, true, false), [128, 128, 128, 255]);
        assert_eq!(ink(&pixels, 2, (0, 0, 1, 1), 255, false, true), [40, 30, 20, 10]);
    }

    #[test]
    fn keeps_the_free_part_of_the_main_screen() {
        let main = (0, 0, 1920, 1080);
        assert_eq!(room(main, (0, 32, 1920, 1080), &[]), (0, 32, 1920, 1080));
        assert_eq!(room(main, (0, 0, 0, 0), &[]), main);
        assert_eq!(room((0, 0, 2560, 1440), (0, 0, 4480, 1036), &[(2560, 0, 4480, 1080)]), (0, 0, 2560, 1396));
        assert_eq!(room((1920, 0, 3840, 1080), (0, 0, 3840, 1036), &[main]), (1920, 0, 3840, 1036));
    }

    #[test]
    fn reads_the_rate() {
        assert!((rate(148_500_000, 2200, 1125, 0) - 60.0).abs() < 0.01);
        assert!((rate(333_216_000, 2080, 1111, 0) - 142.0).abs() < 2.3);
        assert_eq!((rate(0, 0, 0, 0), rate(148_500_000, 2200, 1125, 16), rate(65_000_000, 1344, 1000, 0)), (60.0, 120.0, 60.0));
    }

    #[test]
    fn packs_places_like_windows() {
        let read = |long: isize| ((long & 0xFFFF) as i16 as i32, (long >> 16 & 0xFFFF) as i16 as i32);
        for p in [(0, 0), (12, 700), (-3, 5), (40, -9000), (-1, -1)] { assert_eq!(read(spot(p.0, p.1)), p); }
    }

    #[test]
    fn shrinks_pictures() {
        assert_eq!(shrunk(&[255, 0, 0, 255, 0, 0, 0, 0, 255, 0, 0, 255, 0, 0, 0, 0], 2, 1), [255, 0, 0, 127]);
        assert_eq!(shrunk(&[7; 16 * 16 * 4], 16, 3).len(), 36);
    }
}
