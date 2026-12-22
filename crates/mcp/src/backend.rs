//! Where a tool call ends up: this process's own session, or a running DiaCraft app.
//!
//! Both answer the control channel's method names (`docs/control-protocol.md`), so a tool is written once:
//!
//! - [`Backend::Headless`] holds a [`Session`], boxed (it is far larger than the control client, and clippy's `large_enum_variant` refuses an enum
//!   that holds it inline). It answers `engine.execute`, `engine.commands` and `document.inspect` itself. The `ui.*` methods need a window, and it has none.
//! - [`Backend::Remote`] holds a [`ControlClient`], one connection to the app's loopback port.
//!
//! The one rule that matters about the app is who it is: another craft app may be listening on the port the
//! documentation names, and a command meant for DiaCraft must never run in it. [`ControlClient`] asks `ui.inspect`
//! before it sends anything else, on every connection it opens, and speaks only to a program that answers
//! `{"app": "diacraft"}`.

use std::io::{self, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

use diacraft_engine::{Session, shown};
use serde_json::{Map, Value, json};

use crate::protocol::{Next, read_line};

/// Where the app's control channel is, by the documentation: the loopback, port 7997.
pub const DEFAULT_ADDR: &str = "127.0.0.1:7997";

/// The most characters of a name or an address a message repeats.
const MOST_NAME: usize = 64;


/// What a tool call is run on.
pub enum Backend {
    /// This process's own session, with no window.
    Headless(Box<Session>),
    /// A running DiaCraft app.
    Remote(ControlClient),
}

/// Why there is no connection to DiaCraft.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConnectError {
    /// Nothing answered the way a control channel does: nothing listens there, or it did not answer in time or in
    /// JSON lines.
    #[error("cannot reach a DiaCraft control channel: {0}")]
    Refused(String),
    /// Something answered, and it is not DiaCraft. `app` is what it says it is (`unknown` when it says nothing
    /// usable), escaped. It was sent the question who it is and nothing else.
    #[error("not DiaCraft: the program that answers there says it is `{app}`; nothing was sent to it but the question who it is")]
    NotDiacraft { app: String },
}

struct Deadline {
    stream: TcpStream,
    until: Instant,
            .checked_duration_since(Instant::now())
/// A time `within` from now. A span too long to add is a day.
fn after(within: Duration) -> Instant {
    let now = Instant::now();
fn write_by(stream: &mut TcpStream, bytes: &[u8], until: Instant) -> io::Result<()> {
        let left = until.checked_duration_since(Instant::now()).filter(|left| !left.is_zero()).ok_or_else(too_slow)?;
struct Conn {
    reader: BufReader<Deadline>,
    writer: TcpStream,
    fn roundtrip(&mut self, request: &[u8], within: Duration, max: usize) -> io::Result<Value> {
        let until = after(within);
        write_by(&mut self.writer, request, until)?;
    fn is_usable(&self) -> bool {
fn open(addr: &str, config: &ClientConfig) -> Result<Conn, ConnectError> {
    let mut conn = Conn { reader: BufReader::new(Deadline { stream, until: Instant::now() }), writer };
    addr: String,
        let conn = open(addr, &config)?;
        // Request 1 was the question who answers.
        Ok(ControlClient { addr: addr.to_owned(), config, conn: Some(conn), next_id: 2 })
        self.conn = Some(open(&self.addr, &self.config)?);
impl Backend {
    /// A headless backend with no document open.
    pub fn headless() -> Backend {
        let mut session = Session::new();
        // My Shapes is the folder the window's is, by the same rules: nothing is read or made there until a tool asks.
        session.set_my_shapes_store(diacraft_engine::prefs::open_my_shapes_from_env().0);
        Backend::Headless(Box::new(session))
    }

    /// Whether a window is attached, so that `ui.*` methods work.
    pub fn has_app(&self) -> bool {
        matches!(self, Backend::Remote(_))
    }

    /// A short description for the person and for the client: `headless` and the folders its files are kept to (the roots in force on the thread that asks: the server loop's),
    /// or where the app is, whose own roots `ui_inspect` tells (`automation`).
    pub fn describe(&self) -> String {
        match self {
            Backend::Headless(_) => match diacraft_engine::file_access::current() {
                Some(roots) => format!("headless (no window); files are kept to the folders granted: {}", roots.describe()),
                None => "headless (no window); files are not limited to any folder".to_owned(),
            },
            Backend::Remote(client) => {
                format!("the DiaCraft app at {} (the folders it may read and write are in ui_inspect, automation)", shown(client.addr(), MOST_NAME))
            }
        }
    }

    /// Calls a control-channel method: `Ok` is its `result`, `Err` the reason it did not work.
    pub fn call(&mut self, method: &str, params: &Value) -> Result<Value, String> {
        match self {
            Backend::Remote(client) => client.call(method, params),
            Backend::Headless(session) => headless_call(session, method, params),
        }
    }
}

/// What a headless backend does with a method. Like the app, it takes a fixed set of keys for each. The params are only
/// borrowed, never copied: they may be as big as a line.
fn headless_call(session: &mut Session, method: &str, params: &Value) -> Result<Value, String> {
    let nothing = Map::new();
    let keys = match params {
        Value::Null => &nothing,
        Value::Object(map) => map,
        _ => return Err(format!("`{}`: params must be an object", shown(method, MOST_NAME))),
    };
    let only = |allowed: &[&str]| match keys.keys().find(|k| !allowed.contains(&k.as_str())) {
        None => Ok(()),
        Some(key) => Err(format!(
            "unknown key `{}`; `{method}` takes: {}",
            shown(key, MOST_NAME),
            if allowed.is_empty() { "nothing".to_owned() } else { allowed.join(", ") }
        )),
    };
    match method {
        "engine.execute" => {
            only(&["command", "params"])?;
            let Some(Value::String(command)) = keys.get("command") else {
                return Err("`engine.execute` needs a text `command`: the id of the command to run".to_owned());
            };
            let no_params = Value::Object(Map::new());
            let command_params = match keys.get("params") {
                None | Some(Value::Null) => &no_params,
                Some(object @ Value::Object(_)) => object,
                Some(_) => return Err("`engine.execute`: `params` must be an object".to_owned()),
            };
            session.execute(command, command_params).map_err(|e| e.to_string())
        }
        "engine.commands" => {
            only(&[])?;
            serde_json::to_value(session.commands()).map_err(|e| format!("cannot encode the command list: {e}"))
        }
        "document.inspect" => session.execute("document.inspect", params).map_err(|e| e.to_string()),
        m if m.starts_with("ui.") => Err(format!("`{}` needs the app: a headless session has no window", shown(m, MOST_NAME))),
        other => Err(format!(
            "unknown method `{}`; a headless session answers engine.execute, engine.commands and document.inspect",
            shown(other, MOST_NAME)
        )),
    }
}

/// The app's address if it is DiaCraft and answers; a headless session, with the reason, if not. This is the
/// default of `diacraft-cli mcp`: it asks once, and never drives anything else.
pub fn connect_or_headless(addr: &str) -> (Backend, Option<ConnectError>) {
    match ControlClient::connect(addr) {
        Ok(client) => (Backend::Remote(client), None),
        Err(why) => (Backend::headless(), Some(why)),
    }
}

