use std::collections::HashMap;

const COLORS: usize = 256;
const BAYER: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

struct Pile { keys: Vec<usize>, weight: u64, axis: u32, width: usize }

fn key(r: u8, g: u8, b: u8) -> usize { (r as usize >> 2) << 12 | (g as usize >> 2) << 6 | b as usize >> 2 }

pub fn encode(frames: &[Vec<u8>], w: usize, h: usize, hundredths: u16) -> Vec<u8> {
    let palette = palette(frames);
    let mut nearest = vec![0u16; 1 << 18];
    let mut out = b"GIF89a".to_vec();
    out.extend((w as u16).to_le_bytes());
    out.extend((h as u16).to_le_bytes());
    out.extend([0xF7, 0, 0]);
    for c in &palette { out.extend(c); }
    out.extend([0x21, 0xFF, 11]);
    out.extend(b"NETSCAPE2.0");
    out.extend([3, 1, 0, 0, 0]);
    let mut before: Option<Vec<u8>> = None;
    for pixels in frames {
        let now = indexes(pixels, w, &palette, &mut nearest);
        let (left, top, right, bottom) = before.as_ref().map(|b| changed(b, &now, w)).unwrap_or((0, 0, w, h));
        out.extend([0x21, 0xF9, 4, 4]);
        out.extend(hundredths.to_le_bytes());
        out.extend([0, 0, 0x2C]);
        for v in [left, top, right - left, bottom - top] { out.extend((v as u16).to_le_bytes()); }
        out.push(0);
        let part: Vec<u8> = (top..bottom).flat_map(|y| now[y * w + left..y * w + right].iter().copied()).collect();
        compress(&part, &mut out);
        before = Some(now);
    }
    out.push(0x3B);
    out
}

fn changed(before: &[u8], now: &[u8], w: usize) -> (usize, usize, usize, usize) {
    let (mut left, mut top, mut right, mut bottom) = (w, usize::MAX, 0, 0);
    for i in (0..now.len()).filter(|i| before[*i] != now[*i]) {
        let (x, y) = (i % w, i / w);
        left = left.min(x);
        right = right.max(x + 1);
        top = top.min(y);
        bottom = y + 1;
    }
    if right > 0 { (left, top, right, bottom) } else { (0, 0, 1, 1) }
}

fn measure(keys: Vec<usize>, counts: &[u32]) -> Pile {
    let mut pile = Pile { weight: keys.iter().map(|k| counts[*k] as u64).sum(), keys, axis: 0, width: 0 };
    for shift in [12, 6, 0] {
        let side = |k: &usize| k >> shift & 63;
        let width = pile.keys.iter().map(side).max().unwrap_or(0) - pile.keys.iter().map(side).min().unwrap_or(0);
        if width > pile.width { pile.width = width; pile.axis = shift; }
    }
    pile
}

fn palette(frames: &[Vec<u8>]) -> [[u8; 3]; COLORS] {
    let mut counts = vec![0u32; 1 << 18];
    for p in frames.iter().flat_map(|f| f.chunks_exact(4)) { counts[key(p[2], p[1], p[0])] += 1; }
    let mut piles = vec![measure((0..counts.len()).filter(|k| counts[*k] > 0).collect(), &counts)];
    while piles.len() < COLORS {
        let rank = |p: &Pile| (p.weight as f64).sqrt() * p.width as f64;
        let Some(i) = (0..piles.len()).filter(|i| piles[*i].width > 0).max_by(|a, b| rank(&piles[*a]).total_cmp(&rank(&piles[*b]))) else { break };
        let mut widest = piles.swap_remove(i);
        widest.keys.sort_by_key(|k| k >> widest.axis & 63);
        let (mut seen, mut cut) = (0u64, 1);
        while cut < widest.keys.len() - 1 { seen += counts[widest.keys[cut - 1]] as u64; if seen >= widest.weight / 2 { break; } cut += 1; }
        let rest = widest.keys.split_off(cut);
        piles.push(measure(widest.keys, &counts));
        piles.push(measure(rest, &counts));
    }
    let mut palette = [[0u8; 3]; COLORS];
    for (color, pile) in palette.iter_mut().zip(&piles) {
        for (part, shift) in color.iter_mut().zip([12, 6, 0]) { *part = (pile.keys.iter().map(|k| counts[*k] as f64 * (k >> shift & 63) as f64).sum::<f64>() * 255.0 / 63.0 / pile.weight.max(1) as f64).round() as u8; }
    }
    palette
}

fn indexes(pixels: &[u8], w: usize, palette: &[[u8; 3]; COLORS], nearest: &mut [u16]) -> Vec<u8> {
    pixels.chunks_exact(4).enumerate().map(|(i, p)| {
        let nudge = (BAYER[(i / w & 3) * 4 + (i % w & 3)] * 2 - 15) * 10 / 32;
        let [b, g, r] = [p[0], p[1], p[2]].map(|v| (v as i32 + nudge).clamp(0, 255));
        let k = key(r as u8, g as u8, b as u8);
        if nearest[k] == 0 {
            let far = |c: &[u8; 3]| { let (dr, dg, db) = (r - c[0] as i32, g - c[1] as i32, b - c[2] as i32); 3 * dr * dr + 4 * dg * dg + 2 * db * db };
            nearest[k] = (0..COLORS).min_by_key(|c| far(&palette[*c])).unwrap_or(0) as u16 + 1;
        }
        (nearest[k] - 1) as u8
    }).collect()
}

fn compress(data: &[u8], out: &mut Vec<u8>) {
    const CLEAR: u32 = 256;
    const END: u32 = 257;
    out.push(8);
    let mut packed = Vec::new();
    let (mut bits, mut held, mut size, mut next) = (0u32, 0, 9, END + 1);
    let mut emit = |code: u32, size: u32| { bits |= code << held; held += size; while held >= 8 { packed.push(bits as u8); bits >>= 8; held -= 8; } };
    let mut known: HashMap<u32, u32> = HashMap::new();
    emit(CLEAR, size);
    let mut current = data[0] as u32;
    for b in &data[1..] {
        let pair = current << 8 | *b as u32;
        if let Some(longer) = known.get(&pair) { current = *longer; continue; }
        emit(current, size);
        if next < 4096 {
            known.insert(pair, next);
            if next == 1 << size { size += 1; }
            next += 1;
        } else {
            emit(CLEAR, size);
            known.clear();
            size = 9;
            next = END + 1;
        }
        current = *b as u32;
    }
    emit(current, size);
    emit(END, size);
    emit(0, 7);
    for block in packed.chunks(255) { out.push(block.len() as u8); out.extend(block); }
    out.push(0);
}
