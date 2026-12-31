use crate::limits::{claude_gauge, Gauge};
use crate::sessions::now;
use crate::uia::{Node, Uia};
use crate::{claude_app, win};
use std::time::Duration;
use windows::Win32::UI::Accessibility::{UIA_ButtonControlTypeId, UIA_ProgressBarControlTypeId, UIA_CONTROLTYPE_ID};

const MONTHS: [&str; 10] = ["mensuel", "month", "monat", "mensual", "mensile", "mensal", "bulan", "मासिक", "月", "월"];

#[derive(Default)]
struct Eye { kept: Option<Node> }

impl Eye {
    fn look<T>(&mut self, uia: &Uia, window: win::Handle, kind: UIA_CONTROLTYPE_ID, tell: impl Fn(&Node) -> Option<T>) -> Option<T> {
        if window == 0 { return None; }
        if self.kept.as_ref().and_then(|n| uia.again(n).ok()).is_none_or(|n| tell(&n).is_none()) { self.kept = uia.all(&uia.window(window).ok()?, Some(kind), false).ok()?.into_iter().find(|n| tell(n).is_some()); }
        let node = self.kept.as_ref()?;
        node.scroll_into_view();
        std::thread::sleep(Duration::from_millis(300));
        tell(&uia.again(node).ok()?)
    }
}

fn vibe_window() -> win::Handle { win::windows_of(&win::pids("vibe"), true).into_iter().find(|h| win::class(*h) == "Chrome_WidgetWin_1" && win::resizable(*h)).unwrap_or(0) }

fn monthly(node: &Node) -> Option<f64> { let name = node.name.to_lowercase(); if name.contains('%') && MONTHS.iter().any(|m| name.contains(m)) { node.progress() } else { None } }

pub struct Eyes { uia: Option<Uia>, claude: Eye, vibe: Eye }

impl Eyes {
    pub fn new() -> Eyes { Eyes { uia: Uia::new().ok(), claude: Eye::default(), vibe: Eye::default() } }

    pub fn rest(&mut self) { self.claude = Eye::default(); }

    pub fn claude(&mut self) -> Option<Gauge> { self.claude.look(self.uia.as_ref()?, claude_app::main_window(), UIA_ButtonControlTypeId, |n| claude_gauge(&n.name, now())) }

    pub fn vibe(&mut self) -> Option<f64> { self.vibe.look(self.uia.as_ref()?, vibe_window(), UIA_ProgressBarControlTypeId, monthly) }
}
