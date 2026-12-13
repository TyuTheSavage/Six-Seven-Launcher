use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use crate::discord_ipc::IpcClient;
use serde_json::{Value, json};

const LARGE_ASSET: &str = "launcher_big";
pub const DISPLAY_VERSION: &str = "4.30";
#[cfg(target_os = "linux")]
const EDITION: &str = "Linux Edition · ";
#[cfg(not(target_os = "linux"))]
const EDITION: &str = "";

enum Mode {
    Idle,
    Game {
        runtime: String,
        build: String,
        console: String,
        started_at_ms: i64,
    },
}
enum Message {
    Set(Mode),
    Stop,
}
pub struct Presence {
    sender: Sender<Message>,
}

impl Presence {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        let _ = thread::Builder::new()
            .name("discord-rich-presence".into())
            .spawn(move || worker(receiver));
        let this = Self { sender };
        this.idle();
        this
    }
    pub fn idle(&self) {
        let _ = self.sender.send(Message::Set(Mode::Idle));
    }
    pub fn game(&self, runtime: &str, build: &str, console: &str) {
        let started_at_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or_default();
        let _ = self.sender.send(Message::Set(Mode::Game {
            runtime: runtime.to_owned(),
            build: build.to_owned(),
            console: console.to_owned(),
            started_at_ms,
        }));
    }
}
impl Drop for Presence {
    fn drop(&mut self) {
        let _ = self.sender.send(Message::Stop);
    }
}

fn worker(receiver: Receiver<Message>) {
    let mut mode = Mode::Idle;
    let mut client: Option<IpcClient> = None;
    let mut last_connect: Option<Instant> = None;
    loop {
        if client.is_none() && last_connect.is_none_or(|t| t.elapsed() >= Duration::from_secs(5)) {
            last_connect = Some(Instant::now());
            if let Ok(mut candidate) = IpcClient::connect() {
                if candidate.set_activity(Some(make_activity(&mode))).is_ok() {
                    client = Some(candidate);
                }
            }
        }
        let timeout = if client.is_some() {
            Duration::from_secs(15)
        } else {
            Duration::from_secs(1)
        };
        match receiver.recv_timeout(timeout) {
            Ok(Message::Set(next)) => {
                mode = next;
                if let Some(active) = client.as_mut() {
                    if active.set_activity(Some(make_activity(&mode))).is_err() {
                        client = None;
                    }
                }
            }
            Ok(Message::Stop) | Err(RecvTimeoutError::Disconnected) => {
                if let Some(active) = client.as_mut() {
                    let _ = active.set_activity(None);
                }
                break;
            }
            Err(RecvTimeoutError::Timeout) => {
                if let Some(active) = client.as_mut() {
                    if active.set_activity(Some(make_activity(&mode))).is_err() {
                        client = None;
                    }
                }
            }
        }
    }
}

fn make_activity(mode: &Mode) -> Value {
    match mode {
        Mode::Idle => {
            json!({"name":"Six-Seven Launcher","type":0,"details":format!("Version {DISPLAY_VERSION}"),"state":format!("{EDITION}Ready to launch"),"assets":{"large_image":LARGE_ASSET,"large_text":"Six-Seven Launcher"}})
        }
        Mode::Game {
            runtime,
            build,
            console,
            started_at_ms,
        } => {
            let mut assets =
                json!({"large_image":LARGE_ASSET,"large_text":"GTA VI · Six-Seven Launcher"});
            if let Some(key) = small_asset(runtime) {
                assets["small_image"] = json!(key);
                assets["small_text"] = json!(format!("{runtime} · {build}"));
            }
            json!({"name":"GTA VI","type":0,"details":format!("{runtime} · {build}"),"state":format!("{EDITION}{console}"),"timestamps":{"start":started_at_ms},"assets":assets})
        }
    }
}
fn small_asset(runtime: &str) -> Option<&'static str> {
    if runtime.starts_with("NVIDIA") {
        Some("nvidia")
    } else if runtime.starts_with("AMD") {
        Some("amd")
    } else if runtime.starts_with("Intel") {
        Some("intel")
    } else {
        None
    }
}
