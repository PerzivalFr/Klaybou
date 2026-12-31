use std::collections::HashMap;

pub struct Say { pub tongue: &'static str, words: HashMap<&'static str, &'static str> }

pub const LANGUAGES: [(&str, &str); 11] = [("fr", "Français"), ("en", "English"), ("de", "Deutsch"), ("es", "Español"), ("it", "Italiano"), ("pt", "Português"), ("id", "Indonesia"), ("hi", "हिन्दी"), ("ja", "日本語"), ("ko", "한국어"), ("zh", "中文")];

const TONGUES: [(&str, &str); 10] = [
    ("en", include_str!("../lang/en.txt")),
    ("de", include_str!("../../lang/de.txt")), ("es", include_str!("../../lang/es.txt")), ("it", include_str!("../../lang/it.txt")),
    ("pt", include_str!("../../lang/pt.txt")), ("id", include_str!("../../lang/id.txt")), ("hi", include_str!("../../lang/hi.txt")),
    ("ja", include_str!("../../lang/ja.txt")), ("ko", include_str!("../../lang/ko.txt")), ("zh", include_str!("../../lang/zh.txt")),
];

fn of_computer() -> &'static str {
    let mut name = [0u16; 85];
    let length = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut name) };
    let code = String::from_utf16_lossy(&name[..(length.max(1) - 1) as usize]);
    LANGUAGES.iter().map(|l| l.0).find(|l| code.split('-').next() == Some(l)).unwrap_or("en")
}

impl Say {
    pub fn new(language: &str) -> Say {
        let tongue = LANGUAGES.iter().map(|l| l.0).find(|l| *l == language).unwrap_or_else(of_computer);
        let read = |code: &str| TONGUES.iter().find(|t| t.0 == code).map(|t| t.1).unwrap_or("").trim_start_matches('\u{feff}').lines().filter_map(|l| l.split_once('\t'));
        let mut words = HashMap::new();
        if tongue != "fr" { words.extend(read("en")); words.extend(read(tongue)); }
        Say { tongue, words }
    }

    pub fn it<'a>(&self, french: &'a str) -> &'a str where 'static: 'a { self.words.get(french).copied().unwrap_or(french) }

    pub fn with(&self, french: &str, parts: &[&str]) -> String { parts.iter().enumerate().fold(self.it(french).to_string(), |t, (i, p)| t.replace(&format!("{{{i}}}"), p)) }
}
