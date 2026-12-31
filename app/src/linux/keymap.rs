const LATIN2: &str = " Ą˘Ł¤ĽŚ§¨ŠŞŤŹ ŽŻ°ą˛ł´ľśˇ¸šşťź˝žżŔÁÂĂÄĹĆÇČÉĘËĚÍÎĎĐŃŇÓÔŐÖ×ŘŮÚŰÜÝŢßŕáâăäĺćçčéęëěíîďđńňóôőö÷řůúűüýţ˙";
const LATIN3: &str = " Ħ˘£¤ Ĥ§¨İŞĞĴ  Ż°ħ²³´µĥ·¸ışğĵ½ żÀÁÂ ÄĊĈÇÈÉÊËÌÍÎÏ ÑÒÓÔĠÖ×ĜÙÚÛÜŬŜßàáâ äċĉçèéêëìíîï ñòóôġö÷ĝùúûüŭŝ˙";
const LATIN4: &str = " ĄĸŖ¤ĨĻ§¨ŠĒĢŦ Ž¯°ą˛ŗ´ĩļˇ¸šēģŧŊžŋĀÁÂÃÄÅÆĮČÉĘËĖÍÎĪĐŅŌĶÔÕÖ×ØŲÚÛÜŨŪßāáâãäåæįčéęëėíîīđņōķôõö÷øųúûüũū˙";
const ARABIC: &str = "    ¤       ،              ؛   ؟ ءآأؤإئابةتثجحخدذرزسشصضطظعغ     ـفقكلمنهوىيًٌٍَُِّْ             ";
const HEBREW: &str = "  ¢£¤¥¦§¨©×«¬ ®¯°±²³´µ¶·¸¹÷»¼½¾                                ‗אבגדהוזחטיךכלםמןנסעףפץצקרשת     ";
const THAI: &str = " กขฃคฅฆงจฉชซฌญฎฏฐฑฒณดตถทธนบปผฝพฟภมยรฤลฦวศษสหฬอฮฯะัาำิีึืฺุู    ฿เแโใไๅๆ็่้๊๋์ํ๎๏๐๑๒๓๔๕๖๗๘๙๚๛    ";
const KANA: &str = " 。「」、・ヲァィゥェォャュョッーアイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワン゛゜";
const CYRILLIC: &str = " ђѓёєѕіїјљњћќґўџ№ЂЃЁЄЅІЇЈЉЊЋЌҐЎЏюабцдефгхийклмнопярстужвьызшэщчъЮАБЦДЕФГХИЙКЛМНОПЯРСТУЖВЬЫЗШЭЩЧЪ";
const GREEK: &str = " ΆΈΉΊΪ ΌΎΫ Ώ  ΅― άέήίϊΐόύϋΰώ     ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣ ΤΥΦΧΨΩ       αβγδεζηθικλμνξοπρσςτυφχψω      ";
const DEAD: [(u32, char, &str); 14] = [
    (0xFE50, '`', "AÀEÈIÌNǸOÒUÙWẀYỲaàeèiìnǹoòuùwẁyỳΑᾺΕῈΗῊΙῚΟῸΥῪΩῺαὰεὲηὴιὶοὸυὺωὼ"),
    (0xFE51, '´', "AÁCĆEÉGǴIÍKḰLĹMḾNŃOÓPṔRŔSŚUÚWẂYÝZŹaácćeégǵiíkḱlĺmḿnńoópṕrŕsśuúwẃyýzźæǽÆǼøǿØǾΑΆΕΈΗΉΙΊΟΌΥΎΩΏαάεέηήιίοόυύωώ"),
    (0xFE52, '^', "AÂCĈEÊGĜHĤIÎJĴOÔSŜUÛWŴYŶZẐaâcĉeêgĝhĥiîjĵoôsŝuûwŵyŷzẑ"),
    (0xFE53, '~', "AÃEẼIĨNÑOÕUŨVṼYỸaãeẽiĩnñoõuũvṽyỹ"),
    (0xFE54, '¯', "AĀEĒGḠIĪOŌUŪYȲaāeēgḡiīoōuūyȳæǣÆǢΑᾹΙῙΥῩαᾱιῑυῡ"),
    (0xFE55, '˘', "AĂEĔGĞIĬOŎUŬaăeĕgğiĭoŏuŭΑᾸΙῘΥῨαᾰιῐυῠ"),
    (0xFE56, '˙', "AȦBḂCĊDḊEĖFḞGĠHḢIİMṀNṄOȮPṖRṘSṠTṪWẆXẊYẎZŻaȧbḃcċdḋeėfḟgġhḣmṁnṅoȯpṗrṙsṡtṫwẇxẋyẏzż"),
    (0xFE57, '¨', "AÄEËHḦIÏOÖUÜWẄXẌYŸaäeëhḧiïoötẗuüwẅxẍyÿΙΪΥΫιϊυϋ"),
    (0xFE58, '°', "AÅUŮaåuůwẘyẙ"),
    (0xFE59, '˝', "OŐUŰoőuű"),
    (0xFE5A, 'ˇ', "AǍCČDĎEĚGǦHȞIǏKǨLĽNŇOǑRŘSŠTŤUǓZŽaǎcčdďeěgǧhȟiǐjǰkǩlľnňoǒrřsštťuǔzž"),
    (0xFE5B, '¸', "CÇDḐEȨGĢHḨKĶLĻNŅRŖSŞTŢcçdḑeȩgģhḩkķlļnņrŗsştţ"),
    (0xFE5C, '˛', "AĄEĘIĮOǪUŲaąeęiįoǫuų"),
    (0xFE63, '/', "oøOØdđDĐlłLŁhħHĦtŧTŦbƀiɨ"),
];

const NAMED: [(u32, char); 24] = [
    (0xAA9, '—'), (0xAAA, '–'), (0xAAE, '…'), (0xAC9, '™'), (0xAD0, '‘'), (0xAD1, '’'), (0xAD2, '“'), (0xAD3, '”'), (0xAE6, '•'), (0xAFD, '‚'), (0xAFE, '„'), (0x8FB, '←'), (0x8FC, '↑'), (0x8FD, '→'), (0x8FE, '↓'), (0x8BC, '≤'), (0x8BD, '≠'), (0x8BE, '≥'),
    (0x8D6, '√'), (0x13BC, 'Œ'), (0x13BD, 'œ'), (0x13BE, 'Ÿ'), (0xFF80, ' '), (0xFFBD, '='),
];

const KEYS: [(u32, u16); 74] = [
    (0xFF08, 8), (0xFF09, 9), (0xFE20, 9), (0xFF0B, 12), (0xFF0D, 13), (0xFF13, 19), (0xFF14, 145), (0xFF1B, 27), (0xFF50, 36), (0xFF51, 37), (0xFF52, 38), (0xFF53, 39), (0xFF54, 40), (0xFF55, 33), (0xFF56, 34), (0xFF57, 35), (0xFF60, 41), (0xFF61, 44), (0xFF62, 43), (0xFF63, 45), (0xFF67, 93), (0xFF6A, 47), (0xFF7F, 144),
    (0xFF80, 32), (0xFF89, 9), (0xFF8D, 13), (0xFF95, 36), (0xFF96, 37), (0xFF97, 38), (0xFF98, 39), (0xFF99, 40), (0xFF9A, 33), (0xFF9B, 34), (0xFF9C, 35), (0xFF9D, 12), (0xFF9E, 45), (0xFF9F, 46), (0xFFAA, 106), (0xFFAB, 107), (0xFFAC, 110), (0xFFAD, 109), (0xFFAE, 110), (0xFFAF, 111),
    (0xFFE1, 16), (0xFFE2, 16), (0xFFE3, 17), (0xFFE4, 17), (0xFFE5, 20), (0xFFE7, 18), (0xFFE8, 18), (0xFFE9, 18), (0xFFEA, 18), (0xFFEB, 91), (0xFFEC, 92), (0xFE03, 18), (0xFFFF, 46),
    (0x1008_FF11, 174), (0x1008_FF12, 173), (0x1008_FF13, 175), (0x1008_FF14, 179), (0x1008_FF15, 178), (0x1008_FF16, 177), (0x1008_FF17, 176), (0x1008_FF18, 172), (0x1008_FF19, 180), (0x1008_FF1B, 170), (0x1008_FF26, 166), (0x1008_FF27, 167), (0x1008_FF28, 169), (0x1008_FF29, 168), (0x1008_FF30, 171), (0x1008_FF31, 179), (0x1008_FF32, 181), (0x1008_FFB2, 182),
];

const PLACES: [(u8, &[u16]); 5] = [
    (10, &[49, 50, 51, 52, 53, 54, 55, 56, 57, 48, 189, 187]),
    (24, &[81, 87, 69, 82, 84, 89, 85, 73, 79, 80, 219, 221]),
    (38, &[65, 83, 68, 70, 71, 72, 74, 75, 76, 186, 222, 192]),
    (51, &[220, 90, 88, 67, 86, 66, 78, 77, 188, 190, 191]),
    (94, &[226]),
];

const SHIFT: u8 = 1;
const CAPS: u8 = 2;
const CONTROL: u8 = 4;
const ALT: u8 = 8;
const NUMBERS: u8 = 16;
const SUPER: u8 = 64;

pub struct Grade { pub mask: u8, pub levels: Vec<(u8, u8)> }

pub struct Key { pub grades: [u8; 4], pub groups: u8, pub width: u8, pub signs: Vec<u32> }

#[derive(Default)]
pub struct Layout { pub first: u8, pub grades: Vec<Grade>, pub keys: Vec<Key> }

impl Layout {
    fn key(&self, code: u8) -> Option<&Key> { self.keys.get(code.checked_sub(self.first)? as usize) }

    fn group(key: &Key, wanted: u8) -> Option<u8> {
        let count = key.groups & 15;
        if count == 0 { return None; }
        if wanted < count { return Some(wanted); }
        Some(match key.groups >> 6 { 1 => count - 1, 2 => Some(key.groups >> 4 & 3).filter(|g| *g < count).unwrap_or(0), _ => wanted % count })
    }

    fn at(&self, code: u8, group: u8, level: u8) -> u32 {
        let Some(key) = self.key(code) else { return 0 };
        let Some(group) = Self::group(key, group).filter(|_| level < key.width) else { return 0 };
        key.signs.get(group as usize * key.width as usize + level as usize).copied().unwrap_or(0)
    }

    pub fn sign(&self, code: u8, state: u16) -> u32 {
        let (held, wanted) = (state as u8, (state >> 13 & 3) as u8);
        let Some(key) = self.key(code) else { return 0 };
        let Some(group) = Self::group(key, wanted) else { return 0 };
        let Some(grade) = self.grades.get(key.grades[group as usize & 3] as usize) else { return self.at(code, wanted, 0) };
        let level = grade.levels.iter().find(|l| l.0 == held & grade.mask).map_or(0, |l| l.1);
        let sign = self.at(code, wanted, level);
        if held & CAPS == 0 || grade.mask & CAPS != 0 { return sign; }
        match text(sign) { Some(c) if c.is_lowercase() => { let mut upper = c.to_uppercase(); match (upper.next(), upper.next()) { (Some(u), None) => sign_of(u), _ => sign } } _ => sign }
    }

    pub fn virtual_key(&self, code: u8, state: u16) -> u16 {
        let sign = self.sign(code, state);
        if let Some(k) = KEYS.iter().find(|k| k.0 == sign) { return k.1; }
        match sign { 0xFFB0..=0xFFB9 => return (sign - 0xFFB0) as u16 + 96, 0xFFBE..=0xFFD5 => return (sign - 0xFFBE) as u16 + 112, _ => {} }
        let group = (state >> 13 & 3) as u8;
        let plain = text(self.at(code, group, 0));
        let latin = |c: Option<char>| c.filter(|c| c.is_ascii_alphabetic()).map(|c| c.to_ascii_uppercase() as u16);
        if plain == Some(' ') { return 32; }
        if let Some(letter) = latin(plain) { return letter; }
        if let Some(digit) = [plain, text(self.at(code, group, 1))].into_iter().flatten().find(|c| c.is_ascii_digit()) { return digit as u16; }
        let place = PLACES.iter().find_map(|(from, all)| all.get(code.checked_sub(*from)? as usize).copied()).unwrap_or(0);
        let foreign = plain.is_some_and(char::is_alphabetic);
        if let Some(letter) = (0..4).find_map(|g| latin(text(self.at(code, g, 0)))).filter(|_| foreign) { return letter; }
        if (65..=90).contains(&place) && !foreign { 223 } else { place }
    }

    pub fn code_of(&self, key: u16) -> Option<u8> { (0..self.keys.len()).map(|i| self.first + i as u8).find(|c| self.virtual_key(*c, 0) == key || self.virtual_key(*c, NUMBERS as u16) == key) }
}

fn sign_of(c: char) -> u32 { match c as u32 { n @ (0x20..=0x7E | 0xA0..=0xFF) => n, n => n | 0x0100_0000 } }

pub fn held(state: u16) -> u32 {
    let on = |bit: u8, value: u32| if state as u8 & bit != 0 { value } else { 0 };
    on(CONTROL, 2) | on(ALT, 1) | on(SHIFT, 4) | on(SUPER, 8)
}

pub fn text(sign: u32) -> Option<char> {
    let (page, low) = (sign >> 8, sign & 0xFF);
    let table = match page { 1 => LATIN2, 2 => LATIN3, 3 => LATIN4, 4 => KANA, 5 => ARABIC, 6 => CYRILLIC, 7 => GREEK, 0xC => HEBREW, 0xD => THAI, _ => "" };
    if let Some(c) = NAMED.iter().find(|n| n.0 == sign) { return Some(c.1); }
    if low >= 0xA0 && !table.is_empty() { return table.chars().nth(low as usize - 0xA0).filter(|c| *c != ' '); }
    match sign {
        0x20..=0x7E | 0xA0..=0xFF | 0x20A0..=0x20AC => char::from_u32(sign),
        0xFFAA..=0xFFB9 => char::from_u32(sign - 0xFF80),
        0x0100_0020..=0x0110_FFFF => char::from_u32(sign - 0x0100_0000).filter(|c| !c.is_control()),
        _ => None,
    }
}

#[derive(Default)]
pub struct Typist { dead: Option<usize> }

impl Typist {
    fn read(&mut self, sign: u32) -> String {
        let fresh = DEAD.iter().position(|d| d.0 == sign);
        match (self.dead, fresh, text(sign)) {
            (None, Some(_), _) => { self.dead = fresh; String::new() }
            (Some(old), Some(new), _) => { self.dead = None; [DEAD[old].1, DEAD[new].1].iter().collect() }
            (Some(old), None, Some(c)) => {
                self.dead = None;
                let (_, accent, pairs) = DEAD[old];
                if c == ' ' { return accent.into(); }
                let made = pairs.chars().step_by(2).zip(pairs.chars().skip(1).step_by(2)).find(|p| p.0 == c);
                made.map_or_else(|| [accent, c].iter().collect(), |p| p.1.into())
            }
            (None, None, Some(c)) => c.into(),
            _ => String::new(),
        }
    }

    pub fn units(&mut self, layout: &Layout, code: u8, state: u16) -> Vec<u16> {
        let (sign, held) = (layout.sign(code, state), state as u8);
        let control = held & CONTROL != 0;
        let plain = match sign { 0xFF08 => if control { 127 } else { 8 }, 0xFF09 | 0xFF89 => 9, 0xFF0D | 0xFF8D => if control { 10 } else { 13 }, 0xFF1B => 27, _ => 0 };
        if held & (ALT | SUPER) != 0 { return Vec::new(); }
        if plain != 0 { self.dead = None; return vec![plain]; }
        if control { return Some(layout.virtual_key(code, state)).filter(|k| (65..=90).contains(k)).map(|k| k - 64).into_iter().collect(); }
        self.read(sign).encode_utf16().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL3: u16 = 128;

    fn made(groups: u8, keys: &[(u8, u8, &[u32])]) -> Layout {
        let grades = vec![
            Grade { mask: 0, levels: vec![] },
            Grade { mask: 1, levels: vec![(1, 1)] },
            Grade { mask: 3, levels: vec![(1, 1), (2, 1)] },
            Grade { mask: 129, levels: vec![(1, 1), (128, 2), (129, 3)] },
            Grade { mask: 17, levels: vec![(16, 1), (1, 1)] },
        ];
        let empty = |_| Key { grades: [0; 4], groups: 0, width: 0, signs: vec![] };
        let mut all: Vec<Key> = (8..=130).map(empty).collect();
        for (code, grade, signs) in keys { all[*code as usize - 8] = Key { grades: [*grade; 4], groups, width: (signs.len() / groups as usize) as u8, signs: signs.to_vec() }; }
        Layout { first: 8, grades, keys: all }
    }

    fn french() -> Layout {
        made(1, &[(24, 2, &[0x61, 0x41]), (11, 3, &[0xE9, 0x32, 0xFE53, 0x7E]), (26, 3, &[0x65, 0x45, 0x20AC, 0xA2]), (34, 1, &[0xFE52, 0xFE57]), (58, 1, &[0x2C, 0x3F]), (59, 1, &[0x3B, 0x2E]), (47, 2, &[0x6D, 0x4D]), (48, 1, &[0xF9, 0x25]), (65, 0, &[0x20]), (22, 0, &[0xFF08]), (36, 0, &[0xFF0D]), (79, 4, &[0xFF95, 0xFFB7]), (50, 0, &[0xFFE1]), (67, 0, &[0xFFBE]), (55, 2, &[0x76, 0x56])])
    }

    fn typed(layout: &Layout, keys: &[(u8, u16)]) -> String { let mut t = Typist::default(); String::from_utf16_lossy(&keys.iter().flat_map(|k| t.units(layout, k.0, k.1)).collect::<Vec<_>>()) }

    #[test]
    fn follows_the_layout_of_the_user() {
        let l = french();
        assert_eq!(typed(&l, &[(24, 0), (24, 1), (24, 2), (24, 3), (11, 0), (11, 1), (26, LEVEL3)]), "aAAaé2€");
        assert_eq!(typed(&l, &[(11, 2)]), "É");
        assert_eq!(typed(&l, &[(34, 0), (26, 0), (34, 1), (26, 0), (34, 0), (65, 0), (34, 0), (59, 0), (11, LEVEL3), (24, 0)]), "êë^^;ã");
        assert_eq!(typed(&l, &[(34, 0), (50, 0), (26, 1)]), "Ê");
        assert_eq!(typed(&l, &[(79, 16), (22, 0), (36, 0)]), "7\u{8}\r");
        assert_eq!(typed(&l, &[(55, 4), (24, 4), (24, 8), (24, 64)]), "\u{16}\u{1}");
    }

    #[test]
    fn gives_the_windows_keys() {
        let l = french();
        let keys: Vec<u16> = [(24, 0), (24, 1), (11, 0), (34, 0), (58, 0), (59, 0), (47, 0), (48, 0), (65, 0), (22, 0), (36, 0), (79, 0), (79, 16), (50, 0), (67, 0), (55, 4), (120, 0), (3, 0)].iter().map(|k| l.virtual_key(k.0, k.1)).collect();
        assert_eq!(keys, [65, 65, 50, 219, 223, 188, 77, 222, 32, 8, 13, 36, 103, 16, 112, 86, 0, 0]);
        assert_eq!((l.code_of(103), l.code_of(65), l.code_of(200)), (Some(79), Some(24), None));
    }

    #[test]
    fn reads_two_alphabets() {
        let l = made(2, &[(24, 2, &[0x6CA, 0x6EA, 0x71, 0x51]), (47, 2, &[0x6D6, 0x6F6, 0x3B, 0x3A])]);
        assert_eq!(typed(&l, &[(24, 0), (24, 1), (24, 1 << 13), (24, 2 << 13)]), "йЙqй");
        assert_eq!((l.virtual_key(24, 0), l.virtual_key(47, 0)), (81, 186));
    }

    #[test]
    fn knows_the_old_names_of_letters() {
        let all: String = [0x1B1, 0x3BF, 0x4B1, 0x5C7, 0x6C1, 0x7E1, 0x7F9, 0xCE0, 0xDA1, 0x13BD, 0x20AC, 0x0100_0920, 0xFFB5, 0xFFAF].into_iter().filter_map(text).collect();
        assert_eq!(all, "ąŋアاаαωאกœ€ठ5/");
        assert_eq!([0xFFE1, 0xFF51, 0, 0x7FF].map(text), [None; 4]);
        for t in [LATIN2, LATIN3, LATIN4, ARABIC, HEBREW, THAI, CYRILLIC, GREEK] { assert_eq!(t.chars().count(), 96); }
        for d in DEAD { assert_eq!(d.2.chars().count() % 2, 0); }
    }

    #[test]
    fn reads_the_held_keys() { assert_eq!([0, 1, 4, 8, 64, 5, 0x2002, 128].map(held), [0, 4, 2, 1, 8, 6, 0, 0]); }
}
