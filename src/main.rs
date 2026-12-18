use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Read, Write},
    os::unix::net::UnixStream,
    path::Path,
    time::Duration,
};
use tracr::{
    browser::{Browser, Discovery, SourceSpec, Update},
    config::{self, Environment},
    domain::{RuntimeStatus as Status, SessionKey},
};

// Use Tracr's own Hyprland/Herdr activation and validation logic. Its public
// session_window API excludes the registrations used by the activity panel.
#[cfg(not(test))]
#[rustfmt::skip]
#[allow(dead_code)]
#[path = "../../Based.Tracr/src/session_focus.rs"]
mod session_focus;

struct AgentWindow {
    status: Option<Status>,
    token: String,
    stable_id: String,
}
type Windows = BTreeMap<SessionKey, AgentWindow>;

// Stable IDs belong to a single Hyprland instance. Never match across sessions.
fn window_id(reply: &Value, terminal: u64, instance: &str) -> Option<String> {
    let dest = &reply["Destination"]["Elsewhere"];
    if dest["terminal"] != terminal || dest["platform"]["version"] != 1 || instance.is_empty() {
        return None;
    }
    let payload: Value = serde_json::from_str(dest["platform"]["payload"].as_str()?).ok()?;
    let window = &payload["window"];
    if window["instance"] != instance {
        return None;
    }
    let id = window["stable_id"].as_str()?;
    (!id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| id.to_owned())
}

fn exchange(socket: &mut UnixStream, request: Value) -> io::Result<Value> {
    let bytes = serde_json::to_vec(&request)?;
    socket.write_all(&(bytes.len() as u32).to_be_bytes())?;
    socket.write_all(&bytes)?;
    let mut header = [0; 4];
    socket.read_exact(&mut header)?;
    let length = u32::from_be_bytes(header) as usize;
    if length > 4 * 1024 * 1024 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut data = vec![0; length];
    socket.read_exact(&mut data)?;
    Ok(serde_json::from_slice(&data)?)
}

// Tracr 0.8 terminal host, protocol v8. No view registration, active terminal or input.
fn connect() -> io::Result<UnixStream> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").ok_or(io::ErrorKind::NotFound)?;
    let mut socket = UnixStream::connect(Path::new(&dir).join("tracr/terminals.sock"))?;
    socket.set_read_timeout(Some(Duration::from_millis(350)))?;
    socket.set_write_timeout(Some(Duration::from_millis(350)))?;
    if exchange(&mut socket, json!({"Hello":8}))? != "Ok" {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(socket)
}

fn poll(socket: &mut UnixStream) -> io::Result<Value> {
    let mut reply = exchange(
        socket,
        json!({"Poll":{"preview":false,"active":null,"cursor":null,"rows":[],"exits":0,"swap_epoch":0}}),
    )?;
    Ok(reply["Poll"].take())
}

// This observer owns no view, so every displayed controller appears in
// focus_elsewhere, including whichever window currently has keyboard focus.
fn displayed(snapshot: &Value) -> impl Iterator<Item = &Value> {
    let ids: BTreeSet<_> = snapshot["focus_elsewhere"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .collect();
    snapshot["terminals"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(move |t| {
            t["closing"] != true
                && t["preview"] != true
                && t["id"].as_u64().is_some_and(|id| ids.contains(&id))
        })
}

fn identity(t: &Value) -> Option<(SessionKey, String)> {
    let key = if t["title_thread"].is_null() {
        &t["key"]
    } else {
        &t["title_thread"]["prefix"]
    };
    let key: SessionKey = serde_json::from_value(key.clone()).ok()?;
    let id = t["id"].as_u64()?;
    // Keep the original title prefix so a click can be checked without loading history.
    let token = serde_json::to_string(&(id, &key)).ok()?;
    Some((key, token))
}

fn hosted(names: &mut BTreeMap<SessionKey, String>) -> io::Result<Windows> {
    let instance = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").unwrap_or_default();
    let mut socket = connect()?;
    let snapshot = poll(&mut socket)?;
    let mut result = Windows::new();
    for t in displayed(&snapshot) {
        let Some((mut key, token)) = identity(t) else {
            continue;
        };
        let status = serde_json::from_value::<Status>(t["codex_activity"].clone()).ok();
        if key.native_id.len() != 36 {
            let mut matches = names.keys().filter(|k| {
                k.native_id.len() == 36
                    && k.provider == key.provider
                    && k.source_id == key.source_id
                    && k.native_id.starts_with(&key.native_id)
            });
            if let Some(k) = matches.next()
                && matches.next().is_none()
            {
                key = k.clone();
            }
        }
        if let Some(title) = t["title"].as_str() {
            names.entry(key.clone()).or_insert_with(|| title.to_owned());
        }
        let Some(id) = t["id"].as_u64() else { continue };
        let reply = exchange(&mut socket, json!({"LookupDestination":id}))?;
        if let Some(stable_id) = window_id(&reply, id, &instance) {
            result.insert(
                key,
                AgentWindow {
                    status,
                    token,
                    stable_id,
                },
            );
        }
    }
    Ok(result)
}

#[cfg(not(test))]
fn focus(token: &str) -> Result<(), Box<dyn std::error::Error>> {
    let (id, _): (u64, SessionKey) = serde_json::from_str(token)?;
    let mut socket = connect()?;
    let reply = exchange(&mut socket, json!({"LookupDestination":id}))?;
    let dest = &reply["Destination"]["Elsewhere"];
    if dest["terminal"] != id {
        return Err("Window closed".into());
    }
    let platform = serde_json::from_value(dest["platform"].clone())?;
    let snapshot = poll(&mut socket)?;
    if !displayed(&snapshot)
        .filter_map(identity)
        .any(|(_, current)| current == token)
    {
        return Err("Tracr conversation changed".into());
    }
    session_focus::focus_if(&platform, || {
        exchange(&mut socket, json!({"RevalidateDestination":dest}))
            .is_ok_and(|r| r["Validated"] == true)
    })?;
    Ok(())
}

fn unseen(path: &Path) -> rusqlite::Result<BTreeSet<SessionKey>> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(Duration::from_millis(80))?;
    let mut stmt = db.prepare("SELECT provider,source,session FROM turns WHERE unseen=1")?;
    stmt.query_map([], |row| {
        Ok(SessionKey {
            provider: tracr::domain::ProviderId(row.get(0)?),
            source_id: tracr::domain::SourceId(row.get(1)?),
            native_id: row.get(2)?,
        })
    })?
    .collect()
}

fn label(s: Status, unseen: bool) -> Option<&'static str> {
    match s {
        Status::Unknown | Status::Unloaded => None,
        Status::Idle if unseen => Some("Finished"),
        _ => s.label(),
    }
}

// WidgetButton tooltips can interpret rich text. Never pass through markup.
fn plain(title: &str) -> String {
    title
        .chars()
        .filter(|c| !c.is_control())
        .take(80)
        .map(|c| match c {
            '<' => '‹',
            '>' => '›',
            '&' => '＆',
            _ => c,
        })
        .collect()
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(not(test))]
    if std::env::args().nth(1).as_deref() == Some("--focus") {
        return focus(&std::env::args().nth(2).ok_or("Missing window identity")?);
    }
    let cfg = config::resolve(&Environment::capture()?, None, &[])?;
    let db = cfg.state_dir.join("session-completions.sqlite3");
    let specs = cfg
        .codex_sources
        .into_iter()
        .map(|source| SourceSpec::Codex {
            binary: "codex".into(),
            source,
        })
        .collect();
    let mut browser = Browser::new(specs);
    let mut discovery = Discovery::new();
    discovery.enable_live();
    discovery.refresh(&mut browser);
    let mut live = BTreeMap::new();
    let mut standalone = BTreeMap::new();
    let mut names = BTreeMap::new();
    let mut tick = tokio::time::interval(Duration::from_secs(1));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut last = String::new();
    loop {
        tokio::select! {
            Some(update)=discovery.rx.recv()=> match update {
                Update::Live{source,statuses,titles,..}=>{live.insert(source,statuses);names.extend(titles);}
                Update::StandaloneLive{source,threads,..}=>{
                    let mut states=BTreeMap::new();
                    for (key,(status,summary)) in threads {
                        if let Some(s)=summary { names.insert(key.clone(),s.title); }
                        states.insert(key,status);
                    }
                    standalone.insert(source,states);
                }
                Update::Page{sessions,..}=>for s in sessions {names.entry(s.key).or_insert(s.title);},
                _=>{}
            },
            _=tick.tick()=>{
                // Same precedence as Browser::runtime_status, one entry per session.
                let windows = hosted(&mut names).unwrap_or_default();
                let finished = unseen(&db).unwrap_or_default();
                let items: Vec<_> = windows.iter().filter_map(|(key,window)| {
                    let s = live.values().find_map(|group| group.get(key).copied())
                        .or(window.status)
                        .or_else(|| standalone.values().find_map(|group| group.get(key).copied()))?;
                    let status=label(s,finished.contains(key))?;
                    let title=names.get(key).unwrap_or(&key.native_id);
                    Some(json!({"status":status,"title":plain(title),"target":window.token,"window":window.stable_id}))
                }).collect();
                let line=serde_json::to_string(&items)?;
                if line!=last {writeln!(io::stdout(),"{line}")?; last=line;}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_displayed_controllers_are_clickable() {
        let mut snapshot = json!({"focus_elsewhere":[2,3,4],"terminals":[
            {"id":1},{"id":2,"key":{"provider":"codex","source_id":"home","native_id":"a"}},
            {"id":3,"closing":true},{"id":4,"preview":true}
        ]});
        let targets: Vec<_> = displayed(&snapshot).collect();
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0]["id"], 2);
        let token = identity(targets[0]).unwrap().1;
        snapshot["terminals"][1]["key"]["native_id"] = json!("b");
        assert_ne!(identity(&snapshot["terminals"][1]).unwrap().1, token);
        snapshot["focus_elsewhere"] = Value::Null;
        assert_eq!(displayed(&snapshot).count(), 0);
    }
    #[test]
    fn window_binding_requires_matching_instance_and_terminal() {
        let payload = json!({"window":{"instance":"local","stable_id":"180000ab"}}).to_string();
        let reply = json!({"Destination":{"Elsewhere":{"terminal":7,"platform":{"version":1,"payload":payload}}}});
        assert_eq!(window_id(&reply, 7, "local").as_deref(), Some("180000ab"));
        assert_eq!(window_id(&reply, 8, "local"), None);
        assert_eq!(window_id(&reply, 7, "other"), None);
        assert_eq!(window_id(&Value::Null, 7, "local"), None);
    }
    #[test]
    fn tooltip_is_plain() {
        assert_eq!(plain("<img src='x'>\n&amp;"), "‹img src='x'›＆amp;");
        assert_eq!(plain(&"x".repeat(200)).len(), 80);
    }
    #[test]
    fn states() {
        for s in [Status::Unloaded, Status::Unknown] {
            assert_eq!(label(s, true), None)
        }
        for (s, name) in [
            (Status::Running, "Running"),
            (Status::Error, "Error"),
            (Status::Idle, "Idle"),
        ] {
            assert_eq!(label(s, false), Some(name));
        }
        assert_eq!(label(Status::Idle, true), Some("Finished"));
        for (approval, input, name) in [
            (false, false, "Waiting"),
            (true, false, "Waiting for approval"),
            (false, true, "Waiting for input"),
            (true, true, "Waiting for approval/input"),
        ] {
            assert_eq!(label(Status::Waiting { approval, input }, true), Some(name));
        }
    }
}
