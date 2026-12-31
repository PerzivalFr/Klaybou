use crate::settings::Settings;
use std::collections::HashMap;

pub const PICKS: [&str; 6] = ["background", "raised", "text", "accent", "blue", "green"];
const SHADES: [&str; 11] = ["background", "background2", "window", "raised", "text", "soft", "muted", "accent", "accentText", "blue", "green"];
const BLACK: u32 = 0xFF000000;
const WHITE: u32 = 0xFFFFFFFF;

#[derive(Clone)]
pub struct Palette {
    pub id: &'static str,
    pub name: &'static str,
    pub light: bool,
    pub corners: f32,
    pub opacity: f32,
    pub colors: HashMap<&'static str, u32>,
    pub chosen: HashMap<&'static str, u32>,
}

fn plain(id: &'static str, name: &'static str, light: bool, corners: f32, opacity: f32, shades: [u32; 11]) -> Palette {
    let colors: HashMap<&'static str, u32> = SHADES.into_iter().zip(shades).collect();
    let chosen = PICKS.iter().map(|p| (*p, colors[p])).collect();
    Palette { id, name, light, corners, opacity, colors, chosen }
}

fn dyed(id: &'static str, name: &'static str, corners: f32, opacity: f32, picks: [u32; 6]) -> Palette {
    dye(id, name, corners, opacity, &PICKS.into_iter().zip(picks).collect())
}

pub fn mix(one: u32, other: u32, share: f64) -> u32 {
    let part = |shift: u32| (((one >> shift & 255) as f64 * (1.0 - share) + (other >> shift & 255) as f64 * share).round_ties_even() as u32) << shift;
    BLACK | part(16) | part(8) | part(0)
}

pub fn veil(color: u32, strength: u32) -> u32 { strength << 24 | color & 0xFFFFFF }

fn brightness(color: u32) -> f64 {
    let part = |shift: u32| {
        let c = (color >> shift & 255) as f64 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0)
}

pub fn contrast(one: u32, other: u32) -> f64 {
    let (a, b) = (brightness(one), brightness(other));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn sided(color: u32, light: bool) -> u32 {
    let mut share = 0.0;
    while share < 1.0 {
        let moved = mix(color, if light { WHITE } else { BLACK }, share);
        if if light { brightness(moved) >= 0.32 } else { brightness(moved) <= 0.1 } { return moved; }
        share += 0.03;
    }
    if light { WHITE } else { BLACK }
}

fn legible(color: u32, backs: &[u32], light: bool, least: f64) -> u32 {
    let mut share = 0.0;
    while share < 1.0 {
        let moved = mix(color, if light { BLACK } else { WHITE }, share);
        if backs.iter().all(|b| contrast(moved, *b) >= least) { return moved; }
        share += 0.04;
    }
    if light { BLACK } else { WHITE }
}

fn dye(id: &'static str, name: &'static str, corners: f32, opacity: f32, chosen: &HashMap<&'static str, u32>) -> Palette {
    let light = brightness(chosen["background"]) > 0.2;
    let back = sided(chosen["background"], light);
    let raised = chosen.get("raised").map(|r| sided(*r, light)).unwrap_or_else(|| mix(back, if light { BLACK } else { WHITE }, if light { 0.06 } else { 0.1 }));
    let text = chosen.get("text").copied().unwrap_or_else(|| mix(if light { BLACK } else { WHITE }, back, if light { 0.12 } else { 0.04 }));
    let backs = [back, mix(back, raised, 0.8), mix(back, raised, 0.35), raised];
    let text = legible(text, &backs, light, 7.0);
    let accent = legible(chosen["accent"], &backs, light, 2.6);
    let shades = [
        backs[0], backs[1], backs[2], raised, text, legible(mix(text, back, 0.22), &backs, light, 4.5), legible(mix(text, back, 0.4), &backs, light, 3.2), accent,
        if contrast(0xFF14110F, accent) > contrast(WHITE, accent) { 0xFF14110F } else { WHITE },
        legible(chosen["blue"], &backs, light, 2.6), legible(chosen["green"], &backs, light, 2.6),
    ];
    let mut palette = plain(id, name, light, corners, opacity, shades);
    palette.chosen.extend(chosen.iter().map(|(k, v)| (*k, *v)));
    palette
}

pub fn is_light(color: u32) -> bool { brightness(color) > 0.2 }

pub fn ready() -> Vec<Palette> {
    vec![
        plain("", "Noir", false, 1.0, 1.0, [0xFF141312, 0xFF24211F, 0xFF1B1918, 0xFF262321, 0xFFFAF9F5, 0xFFD3CFC6, 0xFFA8A49B, 0xFFE38666, 0xFF1A1817, 0xFF8AB8E8, 0xFF8CCB95]),
        plain("", "Blanc", true, 1.0, 1.0, [0xFFFFFFFF, 0xFFF4F1EA, 0xFFFBFAF7, 0xFFF1EEE7, 0xFF1D1B19, 0xFF4B4741, 0xFF746F66, 0xFFC9603C, 0xFFFFFFFF, 0xFF2A6FB8, 0xFF2E8A46]),
        plain("minuit", "Minuit", false, 1.0, 0.96, [0xFF0B1020, 0xFF141C36, 0xFF10162A, 0xFF1A2340, 0xFFEEF2FF, 0xFFC3CCEA, 0xFF93A0C8, 0xFF8EA2FF, 0xFF0B1020, 0xFF6FD3F5, 0xFF7FE0B0]),
        plain("sakura", "Sakura", true, 1.4, 1.0, [0xFFFFF8FA, 0xFFFFEAF1, 0xFFFFF7FA, 0xFFFFE6EE, 0xFF3A1E2B, 0xFF6A4656, 0xFF8E6A79, 0xFFD9487C, 0xFFFFFFFF, 0xFF4A74C9, 0xFF2F8A5B]),
        dyed("ocean", "Océan", 1.2, 0.96, [0xFF071E27, 0xFF10333F, 0xFFE9F8FA, 0xFF3FC9C6, 0xFF86B9FF, 0xFF8FE0A0]),
        dyed("forest", "Forêt", 1.0, 1.0, [0xFF131D16, 0xFF223227, 0xFFF2F6EC, 0xFFE3B261, 0xFF82C6DE, 0xFF8AD48E]),
        dyed("violet", "Violet", 1.2, 1.0, [0xFF190F28, 0xFF2B1C42, 0xFFF6F0FF, 0xFFC78DFF, 0xFF7FC4FF, 0xFF86DDB1]),
        dyed("sand", "Sable", 1.0, 1.0, [0xFFFBF3E4, 0xFFF1E4CC, 0xFF33271A, 0xFFB65E27, 0xFF2E6DA6, 0xFF3A7D3E]),
        dyed("contrast", "Contraste", 0.5, 1.0, [0xFF000000, 0xFF1C1C1C, 0xFFFFFFFF, 0xFFFFD400, 0xFF5CC8FF, 0xFF5CFF8F]),
    ]
}

pub fn own(text: &str) -> Palette {
    let parts: HashMap<&str, &str> = text.split(',').filter_map(|p| p.split_once(':')).collect();
    let usual = &ready()[0];
    let mut chosen = HashMap::new();
    for pick in PICKS {
        let code = parts.get(pick).map(|c| c.trim().trim_start_matches('#')).filter(|c| c.len() == 6).and_then(|c| u32::from_str_radix(c, 16).ok());
        match code {
            Some(c) => { chosen.insert(pick, BLACK | c); }
            None if pick != "raised" && pick != "text" => { chosen.insert(pick, usual.colors[pick]); }
            None => {}
        }
    }
    let number = |key: &str, low: f32, high: f32| parts.get(key).and_then(|v| v.parse::<f32>().ok()).filter(|v| !v.is_nan()).map(|v| v.clamp(low, high)).unwrap_or(1.0);
    dye("own", "Ton thème", number("corners", 0.0, 1.6), number("opacity", 0.8, 1.0), &chosen)
}

pub struct Look {
    pub palette: Palette,
    pub panel: (u32, u32),
    pub rim: u32,
    pub text: u32,
    pub soft: u32,
    pub muted: u32,
    pub clay: u32,
    pub blue: u32,
    pub green: u32,
    pub check: u32,
    pub ink: u32,
    pub clay_fill: u32,
    pub clay_hover: u32,
    pub glass: u32,
    pub glass_hover: u32,
    pub row_hover: u32,
    pub line: u32,
    pub card: u32,
    pub asking: u32,
    pub finished: u32,
    pub chosen: u32,
    pub ash: u32,
    pub idle: u32,
    pub surface: u32,
    pub raised: u32,
    pub well: u32,
    pub added: u32,
    pub removed: u32,
    pub lost: u32,
    pub amber: u32,
    pub alert: u32,
    pub alarm: u32,
}

pub const SNOW: u32 = 0xFFFFFFFF;
pub const RED: u32 = 0xFFCF3E36;
pub const RED_HOVER: u32 = 0xFFDD5148;

impl Look {
    pub fn of(settings: &Settings) -> Look {
        let ready = ready();
        Look::with(if settings.look == "own" && !settings.own_look.is_empty() { own(&settings.own_look) } else {
            ready.iter().find(|p| !p.id.is_empty() && p.id == settings.look).unwrap_or(&ready[settings.white as usize]).clone()
        })
    }

    pub fn with(palette: Palette) -> Look {
        let builtin = palette.id.is_empty();
        let light = palette.light;
        let c = |k: &str| palette.colors[k];
        let tone = |dark: u32, white: u32, themed: u32| if !builtin { themed } else if light { white } else { dark };
        let (text, accent, raised) = (c("text"), c("accent"), c("raised"));
        let strength = (255.0 * palette.opacity).round() as u32;
        Look {
            panel: (veil(c("background"), strength), veil(c("background2"), strength)),
            rim: tone(0x24FFFFFF, 0x24000000, veil(text, 0x24)),
            text,
            soft: c("soft"),
            muted: c("muted"),
            clay: accent,
            blue: c("blue"),
            green: c("green"),
            check: if light { WHITE } else { tone(0xFF1A1817, WHITE, c("accentText")) },
            ink: tone(0xFF1A1817, 0xFF1A1817, c("accentText")),
            clay_fill: tone(0xFFE38666, 0xFFE38666, accent),
            clay_hover: tone(0xFFF09C7E, 0xFFF09C7E, mix(accent, WHITE, 0.22)),
            glass: tone(0x1AFFFFFF, 0x12000000, veil(text, 0x1A)),
            glass_hover: tone(0x2EFFFFFF, 0x22000000, veil(text, 0x2E)),
            row_hover: tone(0x14FFFFFF, 0x0D000000, veil(text, 0x14)),
            line: tone(0x17FFFFFF, 0x17000000, veil(text, 0x1C)),
            card: tone(0x0CFFFFFF, 0x08000000, veil(text, 0x0E)),
            asking: tone(0x21E38666, 0x1FC9603C, veil(accent, 0x24)),
            finished: tone(0x1F8CCB95, 0x1F2E8A46, veil(c("green"), 0x20)),
            chosen: tone(0xFF57514B, WHITE, mix(raised, text, if light { 0.0 } else { 0.22 })),
            ash: tone(0xFFDAD6CE, 0xFF57534D, mix(c("soft"), text, 0.3)),
            idle: tone(0xFF5A554F, 0xFFBDB8AF, mix(raised, text, 0.3)),
            surface: c("window"),
            raised,
            well: if light { 0x0D000000 } else { 0x66000000 },
            added: if light { 0x3334A853 } else { 0x383FB950 },
            removed: if light { 0x2EE5484D } else { 0x40F85149 },
            lost: if light { 0xFFC03A33 } else { 0xFFF2928C },
            amber: if light { 0xFF8A5A00 } else { 0xFFEDBE62 },
            alert: if light { 0x26B87A00 } else { 0x26EDBE62 },
            alarm: if light { 0x1FC03A33 } else { 0x29F2928C },
            palette,
        }
    }

    pub fn corner(&self, radius: f32) -> f32 { radius * self.palette.corners }
}

fn told(chosen: &HashMap<&'static str, u32>, corners: f32, opacity: f32) -> String {
    let mut parts: Vec<String> = PICKS.iter().filter_map(|p| chosen.get(p).map(|c| format!("{p}:#{:06X}", c & 0xFFFFFF))).collect();
    let number = |v: f32| { let t = format!("{v:.3}"); t.trim_end_matches('0').trim_end_matches('.').to_string() };
    parts.push(format!("corners:{}", number(corners)));
    parts.push(format!("opacity:{}", number(opacity)));
    parts.join(",")
}

pub fn repaint(p: &Palette, pick: &'static str, color: u32) -> String {
    let mut chosen = p.chosen.clone();
    let fresh = BLACK | color;
    chosen.insert(pick, fresh);
    if pick == "background" {
        chosen.remove("raised");
        if is_light(fresh) != p.light { chosen.remove("text"); }
    }
    told(&chosen, p.corners, p.opacity)
}

pub fn reshape(p: &Palette, corners: f32, opacity: f32) -> String { told(&p.chosen, corners, opacity) }

pub fn tint(hue: f32, saturation: f32, lightness: f32) -> u32 {
    let channel = |n: f32| {
        let k = (n + hue / 30.0) % 12.0;
        (255.0 * (lightness - saturation * lightness.min(1.0 - lightness) * (k - 3.0).min(9.0 - k).min(1.0).max(-1.0))).round().clamp(0.0, 255.0) as u32
    };
    BLACK | channel(0.0) << 16 | channel(8.0) << 8 | channel(4.0)
}

pub fn split(color: u32) -> (f32, f32, f32) {
    let part = |shift: u32| (color >> shift & 255) as f32 / 255.0;
    let (r, g, b) = (part(16), part(8), part(0));
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    let range = high - low;
    let light = (high + low) / 2.0;
    if range == 0.0 { return (0.0, 0.0, light); }
    let hue = 60.0 * if high == r { ((g - b) / range + 6.0) % 6.0 } else if high == g { (b - r) / range + 2.0 } else { (r - g) / range + 4.0 };
    (hue, range / (1.0 - (2.0 * light - 1.0).abs()), light)
}

pub fn rainbow(saturation: f32, lightness: f32) -> Vec<(f32, u32)> { (0..13).map(|i| (i as f32 / 12.0, tint((i * 30 % 360) as f32, saturation, lightness))).collect() }
