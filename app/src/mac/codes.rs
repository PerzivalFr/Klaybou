pub const ALT: u32 = 1;
pub const CTRL: u32 = 2;
pub const SHIFT: u32 = 4;
pub const COMMAND: u32 = 8;

const LETTERS: [(u16, u8); 26] = [(0, b'A'), (1, b'S'), (2, b'D'), (3, b'F'), (4, b'H'), (5, b'G'), (6, b'Z'), (7, b'X'), (8, b'C'), (9, b'V'), (11, b'B'), (12, b'Q'), (13, b'W'), (14, b'E'), (15, b'R'), (16, b'Y'), (17, b'T'), (31, b'O'), (32, b'U'), (34, b'I'), (35, b'P'), (37, b'L'), (38, b'J'), (40, b'K'), (45, b'N'), (46, b'M')];
const DIGITS: [u16; 10] = [29, 18, 19, 20, 21, 23, 22, 26, 28, 25];
const PAD: [u16; 10] = [82, 83, 84, 85, 86, 87, 88, 89, 91, 92];
const FUNCTIONS: [u16; 20] = [122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 106, 64, 79, 80, 90];
const OTHERS: [(u16, u32); 32] = [
    (51, 8), (48, 9), (71, 12), (36, 13), (76, 13), (56, 16), (60, 16), (59, 17), (62, 17), (58, 18), (61, 18), (57, 20), (53, 27), (49, 32), (116, 33), (121, 34), (119, 35), (115, 36), (123, 37), (126, 38), (124, 39), (125, 40), (114, 45), (117, 46),
    (55, 91), (54, 92), (67, 106), (69, 107), (78, 109), (65, 110), (75, 111), (81, 187),
];
const MARKS: [(char, u32); 11] = [(';', 186), ('=', 187), (',', 188), ('-', 189), ('.', 190), ('/', 191), ('`', 192), ('[', 219), ('\\', 220), (']', 221), ('\'', 222)];
const PLAIN_MARKS: [(u16, u32); 12] = [(24, 187), (27, 189), (10, 226), (50, 192), (42, 220), (44, 191), (41, 186), (43, 188), (47, 190), (33, 219), (30, 221), (39, 222)];

pub struct Press { pub key: u32, pub held: u32, pub control: Option<u16>, pub text: bool }

fn fixed(code: u16) -> Option<u32> {
    let among = |all: &[u16], first: u32| all.iter().position(|c| *c == code).map(|n| first + n as u32);
    among(&DIGITS, 48).or_else(|| among(&PAD, 96)).or_else(|| among(&FUNCTIONS, 112)).or_else(|| OTHERS.iter().find(|k| k.0 == code).map(|k| k.1))
}

fn plain(code: u16) -> Option<u32> { LETTERS.iter().find(|k| k.0 == code).map(|k| k.1 as u32).or_else(|| PLAIN_MARKS.iter().find(|k| k.0 == code).map(|k| k.1)) }

pub fn windows_key(code: u16, written: Option<char>) -> u32 {
    if let Some(key) = fixed(code) { return key; }
    match written.map(|c| c.to_ascii_uppercase()) {
        Some(c) if c.is_ascii_uppercase() => c as u32,
        Some(c) if c.is_ascii_graphic() => MARKS.iter().find(|m| m.0 == c).map(|m| m.1).unwrap_or(0),
        _ => plain(code).unwrap_or(0),
    }
}

pub fn mac_code(key: u32) -> Option<u16> { (0..127).find(|code| windows_key(*code, None) == key) }

pub fn merged(held: u32) -> u32 { held & (ALT | SHIFT) | if held & (CTRL | COMMAND) > 0 { CTRL } else { 0 } }

pub fn press(code: u16, written: Option<char>, held: u32) -> Press {
    let key = windows_key(code, written);
    let (shift, command, alt, both) = (held & SHIFT, held & COMMAND > 0, held & ALT > 0, merged(held));
    let (key, both) = match key {
        37 | 39 if command => (if key == 37 { 36 } else { 35 }, shift),
        38 | 40 if command => (if key == 38 { 36 } else { 35 }, shift | CTRL),
        8 | 37 | 39 | 46 if alt => (key, shift | CTRL),
        _ => (key, both),
    };
    let control = match key { 8 | 9 | 13 | 27 => Some(key as u16), 65..=90 if both & CTRL > 0 && !alt => Some(key as u16 & 0x1F), _ => None };
    let text = control.is_none() && held & (CTRL | COMMAND) == 0 && !matches!(key, 12 | 16..=20 | 33..=46 | 91 | 92 | 112..=135);
    Press { key, held: both, control, text }
}

pub fn name(key: u32) -> Option<String> {
    Some(match key {
        48..=57 | 65..=90 => (key as u8 as char).to_string(),
        37 => "←".into(), 38 => "↑".into(), 39 => "→".into(), 40 => "↓".into(),
        _ => MARKS.iter().find(|m| m.1 == key)?.0.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_follow_the_layout() {
        assert_eq!(windows_key(12, Some('a')), 0x41);
        assert_eq!(windows_key(12, Some('q')), 0x51);
        assert_eq!(windows_key(9, Some('м')), 0x56);
        assert_eq!(windows_key(9, None), 0x56);
        assert_eq!(windows_key(46, Some(',')), 188);
        assert_eq!(windows_key(41, Some('m')), 0x4D);
        assert_eq!((windows_key(24, Some('-')), windows_key(24, None)), (189, 187));
    }

    #[test]
    fn digits_ignore_the_layout() {
        for (n, code) in DIGITS.iter().enumerate() { assert_eq!(windows_key(*code, Some('&')), 48 + n as u32); }
        assert_eq!((windows_key(89, Some('7')), windows_key(91, Some('8')), windows_key(92, None)), (103, 104, 105));
    }

    #[test]
    fn every_key_goes_back_to_a_mac_key() {
        for key in (48..=57).chain(65..=90).chain(96..=105).chain(112..=131).chain([8, 9, 13, 27, 32, 33, 34, 35, 36, 37, 38, 39, 40, 46, 186, 187, 188, 189, 190, 191, 192, 219, 220, 221, 222]) {
            let code = mac_code(key).unwrap_or_else(|| panic!("{}", key));
            assert_eq!(windows_key(code, None), key);
        }
    }

    #[test]
    fn command_copies_and_pastes() {
        let paste = press(9, Some('v'), COMMAND);
        assert_eq!((paste.key, paste.held, paste.control, paste.text), (0x56, CTRL, Some(22), false));
        let all = press(12, Some('a'), COMMAND);
        assert_eq!((all.key, all.control), (0x41, Some(1)));
    }

    #[test]
    fn arrows_move_like_on_a_mac() {
        let line = press(123, None, COMMAND | SHIFT);
        assert_eq!((line.key, line.held), (36, SHIFT));
        let end = press(125, None, COMMAND);
        assert_eq!((end.key, end.held), (35, CTRL));
        let word = press(124, None, ALT);
        assert_eq!((word.key, word.held), (39, CTRL));
        let erased = press(51, None, ALT);
        assert_eq!((erased.key, erased.held, erased.control), (8, CTRL, Some(8)));
    }

    #[test]
    fn only_writing_keys_give_text() {
        assert!(press(0, Some('a'), 0).text && press(0, Some('a'), ALT).text && press(49, Some(' '), 0).text && press(33, None, 0).text && press(82, Some('0'), 0).text);
        assert!(!press(123, None, 0).text && !press(122, None, 0).text && !press(36, None, 0).text && !press(0, Some('a'), CTRL).text);
        assert_eq!(press(36, None, 0).control, Some(13));
    }
}
