use super::page::{Area, State, Tree, BUTTON};
use crate::fault::{Fault, Result};
use zbus::export::serde::Serialize;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use zbus::blocking::{connection::Builder, Connection};
use zbus::zvariant::{DynamicDeserialize, DynamicType, OwnedObjectPath, OwnedValue};

const ACCESSIBLE: &str = "org.a11y.atspi.Accessible";
const PATIENCE: Duration = Duration::from_secs(3);
const ENABLED: u32 = 8;
const CHECKED: u32 = 4;
const PRESSED: u32 = 20;
const MATCH_ALL: i32 = 1;
const MATCH_ANY: i32 = 2;
const IN_ORDER: u32 = 1;

type Rule<'a> = (Vec<i32>, i32, HashMap<&'a str, &'a str>, i32, Vec<i32>, i32, Vec<&'a str>, i32, bool);

#[derive(Clone, PartialEq, Debug)]
pub struct Node { bus: String, path: String }

pub struct Bus { line: Connection, windows: Vec<Node>, began: Instant }

fn fault(e: impl std::fmt::Display) -> Fault { Fault(e.to_string()) }

fn node(bus: &str, path: &str) -> Node { Node { bus: bus.into(), path: path.into() } }

fn ask<B: Serialize + DynamicType, R: for<'d> DynamicDeserialize<'d>>(line: &Connection, to: &Node, on: &str, method: &str, body: &B) -> Result<R> {
    let reply = line.call_method(Some(to.bus.as_str()), to.path.as_str(), Some(on), method, body).map_err(fault)?;
    reply.body().deserialize().map_err(fault)
}

fn nodes(found: Vec<(String, OwnedObjectPath)>) -> Vec<Node> { found.into_iter().map(|(bus, path)| node(&bus, path.as_str())).filter(|n| !n.is_null()).collect() }

fn children(line: &Connection, of: &Node) -> Result<Vec<Node>> { ask(line, of, ACCESSIBLE, "GetChildren", &()).map(nodes) }

pub fn bits(roles: &[u32]) -> Vec<i32> {
    let mut words = [0u32; 4];
    for role in roles { if let Some(word) = words.get_mut(*role as usize / 32) { *word |= 1 << (role % 32); } }
    words.map(|w| w as i32).to_vec()
}

pub fn state(words: &[u32]) -> State {
    let has = |bit: u32| words.first().is_some_and(|w| w & 1 << bit != 0);
    State { enabled: has(ENABLED), on: has(CHECKED) || has(PRESSED) }
}

impl Node { fn is_null(&self) -> bool { self.path.ends_with("/null") } }

impl Bus {
    pub fn reach() -> Result<Bus> {
        let session = Builder::session().map_err(fault)?.method_timeout(PATIENCE).build().map_err(fault)?;
        let address: String = ask(&session, &node("org.a11y.Bus", "/org/a11y/bus"), "org.a11y.Bus", "GetAddress", &())?;
        let line = Builder::address(address.as_str()).map_err(fault)?.method_timeout(PATIENCE).build().map_err(fault)?;
        Bus::over(line, |pid| std::fs::read_to_string(format!("/proc/{pid}/comm")).is_ok_and(|n| n.trim() == super::PROCESS))
    }

    pub fn over(line: Connection, claude: impl Fn(u32) -> bool) -> Result<Bus> {
        let mut windows = Vec::new();
        for app in children(&line, &node("org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root"))? {
            let pid = ask(&line, &node("org.freedesktop.DBus", "/org/freedesktop/DBus"), "org.freedesktop.DBus", "GetConnectionUnixProcessID", &app.bus);
            if pid.is_ok_and(&claude) { windows.extend(children(&line, &app).unwrap_or_default()); }
        }
        let bus = Bus { line, windows, began: Instant::now() };
        if bus.windows.iter().any(|w| bus.all(w, &[BUTTON]).is_ok_and(|b| !b.is_empty())) { Ok(bus) } else { Err(Fault("no accessible page".into())) }
    }

    fn property(&self, of: &Node, name: &str) -> Result<OwnedValue> { ask(&self.line, of, "org.freedesktop.DBus.Properties", "Get", &(ACCESSIBLE, name)) }
}

impl Tree for Bus {
    type Node = Node;

    fn windows(&self) -> Vec<Node> { self.windows.clone() }

    fn all(&self, inside: &Node, roles: &[u32]) -> Result<Vec<Node>> {
        let rule: Rule = (vec![0, 0], MATCH_ALL, HashMap::new(), MATCH_ALL, bits(roles), MATCH_ANY, Vec::new(), MATCH_ALL, false);
        ask(&self.line, inside, "org.a11y.atspi.Collection", "GetMatches", &(rule, IN_ORDER, 0i32, true)).map(nodes)
    }

    fn children(&self, of: &Node) -> Result<Vec<Node>> { children(&self.line, of) }

    fn parent(&self, of: &Node) -> Result<Option<Node>> {
        let (bus, path): (String, OwnedObjectPath) = self.property(of, "Parent")?.try_into().map_err(fault)?;
        Ok(Some(node(&bus, path.as_str())).filter(|n| !n.is_null()))
    }

    fn name(&self, of: &Node) -> Result<String> { self.property(of, "Name")?.try_into().map_err(fault) }

    fn attribute(&self, of: &Node, key: &str) -> Result<String> { ask::<_, HashMap<String, String>>(&self.line, of, ACCESSIBLE, "GetAttributes", &()).map(|mut all| all.remove(key).unwrap_or_default()) }

    fn state(&self, of: &Node) -> Result<State> { ask::<_, Vec<u32>>(&self.line, of, ACCESSIBLE, "GetState", &()).map(|w| state(&w)) }

    fn area(&self, of: &Node) -> Result<Area> {
        let ((left, top, wide, tall),): ((i32, i32, i32, i32),) = ask(&self.line, of, "org.a11y.atspi.Component", "GetExtents", &1u32)?;
        Ok(Area { left, top, right: left + wide, bottom: top + tall })
    }

    fn address(&self, link: &Node) -> Result<String> { ask(&self.line, link, "org.a11y.atspi.Hyperlink", "GetURI", &0i32) }

    fn location(&self, page: &Node) -> Result<String> { ask(&self.line, page, "org.a11y.atspi.Document", "GetAttributeValue", &"URI") }

    fn press(&self, node: &Node) -> Result<bool> { ask(&self.line, node, "org.a11y.atspi.Action", "DoAction", &0i32) }

    fn open(&self, link: &str) { crate::win::browse(link); }

    fn clock(&self) -> u64 { self.began.elapsed().as_millis() as u64 }

    fn rest(&self, ms: u64) { std::thread::sleep(Duration::from_millis(ms)); }
}
