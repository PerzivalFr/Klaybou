use crate::ask::Request;
use crate::codex::home;
use crate::say::Say;
use crate::sessions::read_shared;
use serde_json::{Map, Value};
use std::sync::{Arc, RwLock};

const EVENT: &str = "PermissionRequest";
const MARK: &str = "codex-hook";

#[derive(Clone)]
pub struct Held { pub thread: String, pub folder: String, pub request: Request, pub since: f64 }

pub fn waiting() -> Vec<Held> { Vec::new() }
pub fn take_fresh() -> bool { false }
pub fn decide(_id: &str, _allow: bool) -> bool { false }
pub fn release(_id: &str) {}
pub fn listen(_allowed: Arc<RwLock<crate::settings::Settings>>, _ring: impl Fn() + Send + Sync + Clone + 'static) {}
pub fn installed() -> bool { false }
pub fn install() -> bool { false }
pub fn send(_thread: &str, _message: &str, say: &Say) -> Option<String> { Some(say.it("Le message n'est pas parti. Réessaie.").into()) }
pub fn trust() -> String { String::new() }

fn without_ours(mut all: Map<String, Value>) -> Option<Map<String, Value>> {
    let events = all.get_mut("hooks")?.as_object_mut()?;
    let groups = events.get_mut(EVENT)?.as_array_mut()?;
    let before = groups.len();
    groups.retain(|g| !g.to_string().contains(MARK));
    if groups.len() == before { return None; }
    if groups.is_empty() { events.remove(EVENT); }
    if events.is_empty() { all.remove("hooks"); }
    Some(all)
}

pub fn remove() -> bool {
    let Ok(file) = home().join("hooks.json").canonicalize() else { return true };
    let Some(Value::Object(all)) = read_shared(&file, 0).ok().and_then(|t| serde_json::from_str(&t).ok()) else { return false };
    let Some(kept) = without_ours(all) else { return true };
    if kept.is_empty() { return std::fs::remove_file(file).is_ok(); }
    let fresh = file.with_extension("json.klaybou");
    let Ok(text) = serde_json::to_string_pretty(&kept) else { return false };
    let written = std::fs::write(&fresh, text + "\n").and_then(|_| std::fs::set_permissions(&fresh, std::fs::metadata(&file)?.permissions())).and_then(|_| std::fs::rename(&fresh, &file)).is_ok();
    if !written { let _ = std::fs::remove_file(&fresh); }
    written
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn removes_only_our_own_hook() {
        let map = |v: Value| match v { Value::Object(m) => m, _ => unreachable!() };
        let (ours, theirs) = (json!({ "hooks": [{ "command": "'/home/a/klaybou' --codex-hook" }] }), json!({ "hooks": [{ "command": "autre" }] }));
        assert_eq!(without_ours(map(json!({ "a": 1, "hooks": { EVENT: [ours, theirs], "Stop": [] } }))), Some(map(json!({ "a": 1, "hooks": { EVENT: [theirs], "Stop": [] } }))));
        assert_eq!(without_ours(map(json!({ "hooks": { EVENT: [ours] } }))), Some(Map::new()));
        assert_eq!(without_ours(map(json!({ "hooks": { EVENT: [theirs] } }))), None);
    }
}
