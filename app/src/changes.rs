use crate::say::Say;

const AROUND: usize = 3;

pub fn between(before: &str, after: &str, say: &Say) -> Vec<String> {
    let (old, new) = (lines(before), lines(after));
    let mut start = 0;
    while start < old.len() && start < new.len() && old[start] == new[start] { start += 1; }
    let mut end = 0;
    while end < old.len() - start && end < new.len() - start && old[old.len() - 1 - end] == new[new.len() - 1 - end] { end += 1; }
    let same = |l: &String| format!("  {l}");
    let mut all: Vec<String> = old[..start].iter().map(same).collect();
    middle(&old[start..old.len() - end], &new[start..new.len() - end], &mut all);
    all.extend(old[old.len() - end..].iter().map(same));
    folded(all, say)
}

fn middle(old: &[String], new: &[String], made: &mut Vec<String>) {
    let (mut i, mut j) = (0, 0);
    if old.len() * new.len() <= 4_000_000 {
        let wide = new.len() + 1;
        let mut shared = vec![0u32; (old.len() + 1) * wide];
        for a in (0..old.len()).rev() {
            for b in (0..new.len()).rev() {
                shared[a * wide + b] = if old[a] == new[b] { shared[(a + 1) * wide + b + 1] + 1 } else { shared[(a + 1) * wide + b].max(shared[a * wide + b + 1]) };
            }
        }
        while i < old.len() && j < new.len() {
            if old[i] == new[j] { made.push(format!("  {}", old[i])); i += 1; j += 1; }
            else if shared[(i + 1) * wide + j] >= shared[i * wide + j + 1] { made.push(format!("- {}", old[i])); i += 1; }
            else { made.push(format!("+ {}", new[j])); j += 1; }
        }
    }
    made.extend(old[i..].iter().map(|l| format!("- {l}")));
    made.extend(new[j..].iter().map(|l| format!("+ {l}")));
}

fn folded(all: Vec<String>, say: &Say) -> Vec<String> {
    let mut kept = vec![false; all.len()];
    for (i, line) in all.iter().enumerate() {
        if !line.starts_with(' ') { for k in kept.iter_mut().take((i + AROUND + 1).min(all.len())).skip(i.saturating_sub(AROUND)) { *k = true; } }
    }
    let mut shown = Vec::new();
    let mut i = 0;
    while i < all.len() {
        if kept[i] { shown.push(all[i].clone()); i += 1; continue; }
        let from = i;
        while i < all.len() && !kept[i] { i += 1; }
        if i - from < 3 { shown.extend_from_slice(&all[from..i]); } else { shown.push(format!("= {}", say.with("{0} lignes inchangées", &[&(i - from).to_string()]))); }
    }
    shown
}

fn lines(text: &str) -> Vec<String> { if text.is_empty() { Vec::new() } else { text.replace("\r\n", "\n").split('\n').map(Into::into).collect() } }

pub fn on_disk(file: &str) -> String {
    let b = file.as_bytes();
    let rooted = if cfg!(windows) { b.len() > 2 && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/') && b[0].is_ascii_alphabetic() } else { file.starts_with('/') && !file.starts_with("//") };
    if !rooted { return String::new(); }
    match std::fs::metadata(file) { Ok(m) if m.is_file() && m.len() <= 400_000 => std::fs::read_to_string(file).unwrap_or_default().trim_start_matches('\u{feff}').into(), _ => String::new() }
}
