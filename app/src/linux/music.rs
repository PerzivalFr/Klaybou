use std::sync::Mutex;
use std::time::Duration;
use zbus::blocking::{connection::Builder, Connection};
use zbus::zvariant::OwnedValue;
use zbus::Result;

const PLAYER: &str = "org.mpris.MediaPlayer2.";
const PATIENCE: Duration = Duration::from_millis(500);
const MOST: usize = 16;

static LINE: Mutex<Option<Connection>> = Mutex::new(None);

pub fn playing() -> bool {
    let Ok(mut line) = LINE.try_lock() else { return false };
    if line.is_none() { *line = Builder::session().and_then(|b| b.method_timeout(PATIENCE).build()).ok(); }
    let Some(on) = line.as_ref().map(any_on) else { return false };
    if on.is_err() { *line = None; }
    on.unwrap_or(false)
}

pub fn any_on(line: &Connection) -> Result<bool> {
    let names: Vec<String> = line.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "ListNames", &())?.body().deserialize()?;
    let players: Vec<&String> = names.iter().filter(|n| n.starts_with(PLAYER)).take(MOST).collect();
    Ok(std::thread::scope(|s| {
        let asked: Vec<_> = players.iter().map(|p| s.spawn(|| is_on(line, p).unwrap_or(false))).collect();
        asked.into_iter().any(|a| a.join().unwrap_or(false))
    }))
}

fn is_on(line: &Connection, player: &str) -> Result<bool> {
    let status: OwnedValue = line.call_method(Some(player), "/org/mpris/MediaPlayer2", Some("org.freedesktop.DBus.Properties"), "Get", &("org.mpris.MediaPlayer2.Player", "PlaybackStatus"))?.body().deserialize()?;
    Ok(String::try_from(status)? == "Playing")
}
