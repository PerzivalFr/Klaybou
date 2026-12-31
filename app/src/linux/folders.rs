use std::path::{Component, Path, PathBuf};

pub fn pictures(written: &str, home: &Path) -> Option<PathBuf> {
    let value = written.lines().filter_map(|l| l.trim().strip_prefix("XDG_PICTURES_DIR")?.trim_start().strip_prefix('=')).next_back()?.trim();
    let quoted = value.strip_prefix('"')?.strip_suffix('"')?;
    let mut text = String::new();
    let mut letters = quoted.chars();
    while let Some(c) = letters.next() { text.push(if c == '\\' { letters.next()? } else { c }); }
    let place = match text.strip_prefix("$HOME") { Some(rest) if rest.is_empty() || rest.starts_with('/') => home.join(rest.trim_start_matches('/')), _ => PathBuf::from(text) };
    place.is_absolute().then_some(place)
}

pub fn escaped(path: &[u8]) -> String {
    path.iter().map(|b| if b.is_ascii_alphanumeric() || b"/-_.~".contains(b) { (*b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub fn ticket(path: &[u8], when: (i32, i32, i32, i32, i32, i32)) -> String {
    format!("[Trash Info]\nPath={}\nDeletionDate={:04}-{:02}-{:02}T{:02}:{:02}:{:02}\n", escaped(path), when.0, when.1, when.2, when.3, when.4, when.5)
}

pub fn numbered(name: &str, try_: usize) -> String {
    if try_ == 0 { return name.into(); }
    match name.rsplit_once('.').filter(|p| !p.0.is_empty()) { Some((start, end)) => format!("{start}.{}.{end}", try_ + 1), None => format!("{name}.{}", try_ + 1) }
}

pub fn flat(text: &str, most: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().take_while(|u| *u != 0).take(most).collect();
    String::from_utf16_lossy(&units).replace("\r\n", " ").replace(['\r', '\n', '\t'], " ")
}

pub fn sober(path: &Path) -> bool { path.is_absolute() && path.file_name().is_some() && !path.components().any(|c| c == Component::ParentDir) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_pictures() {
        let home = Path::new(if cfg!(windows) { "C:/home/x" } else { "/home/x" });
        let read = |line: &str| pictures(&format!("# XDG_PICTURES_DIR=\"$HOME/Non\"\nXDG_MUSIC_DIR=\"$HOME/Musique\"\n{line}\n"), home);
        assert_eq!(read("XDG_PICTURES_DIR=\"$HOME/Images\""), Some(home.join("Images")));
        assert_eq!(read("  XDG_PICTURES_DIR=\"$HOME/Mes \\\"photos\\\"\""), Some(home.join("Mes \"photos\"")));
        assert_eq!(read("XDG_PICTURES_DIR=\"$HOME/\""), Some(home.to_path_buf()));
        assert_eq!([read(""), read("XDG_PICTURES_DIR=Images"), read("XDG_PICTURES_DIR=\"Images\""), read("XDG_PICTURES_DIR=\"$HOMES/a\"")], [None, None, None, None]);
    }

    #[test]
    fn writes_the_ticket() {
        assert_eq!(ticket("/home/x/été 1%.txt".as_bytes(), (2026, 12, 31, 1, 2, 3)), "[Trash Info]\nPath=/home/x/%C3%A9t%C3%A9%201%25.txt\nDeletionDate=2026-12-31T01:02:03\n");
        assert_eq!([numbered("a.txt", 0), numbered("a.txt", 1), numbered("dossier", 2), numbered(".rc", 1)], ["a.txt", "a.2.txt", "dossier.3", ".rc.2"]);
    }

    #[test]
    fn keeps_one_line() { assert_eq!((flat("a\r\nb\tc\nd", 99), flat("abcdef", 3)), ("a b c d".into(), "abc".into())); }
}
