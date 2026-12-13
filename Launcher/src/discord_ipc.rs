use std::io::{self, Read, Write};

use serde_json::{Value, json};

const APPLICATION_ID: &str = "1581703983121170484";
const MAX_FRAME_SIZE: usize = 1024 * 1024;

#[cfg(windows)]
enum Transport {
    Pipe(std::fs::File),
}

#[cfg(unix)]
enum Transport {
    Socket(std::os::unix::net::UnixStream),
}

pub struct IpcClient {
    transport: Transport,
    next_nonce: u64,
}

impl IpcClient {
    pub fn connect() -> io::Result<Self> {
        let transport = connect_transport()?;
        let mut client = Self {
            transport,
            next_nonce: 1,
        };
        client.write_frame(0, &json!({"v": 1, "client_id": APPLICATION_ID}))?;
        let (opcode, response) = client.read_frame()?;
        if opcode != 1 || response.get("evt").and_then(Value::as_str) != Some("READY") {
            return Err(io::Error::other(format!(
                "Discord IPC handshake failed: {response}"
            )));
        }
        Ok(client)
    }

    pub fn set_activity(&mut self, activity: Option<Value>) -> io::Result<()> {
        let nonce = self.next_nonce.to_string();
        self.next_nonce += 1;
        let payload = json!({
            "cmd": "SET_ACTIVITY",
            "args": {"pid": std::process::id(), "activity": activity},
            "nonce": nonce,
        });
        self.write_frame(1, &payload)?;
        loop {
            let (opcode, response) = self.read_frame()?;
            if opcode == 3 {
                self.write_frame(4, &response)?;
                continue;
            }
            if opcode != 1 {
                continue;
            }
            if response.get("nonce").and_then(Value::as_str) == Some(nonce.as_str()) {
                return if response.get("evt").and_then(Value::as_str) == Some("ERROR") {
                    Err(io::Error::other(format!(
                        "Discord rejected activity: {response}"
                    )))
                } else {
                    Ok(())
                };
            }
        }
    }

    fn write_frame(&mut self, opcode: u32, payload: &Value) -> io::Result<()> {
        let bytes = serde_json::to_vec(payload).map_err(io::Error::other)?;
        let length = u32::try_from(bytes.len()).map_err(io::Error::other)?;
        let header = [opcode.to_le_bytes(), length.to_le_bytes()].concat();
        self.transport.write_all(&header)?;
        self.transport.write_all(&bytes)?;
        self.transport.flush()
    }

    fn read_frame(&mut self) -> io::Result<(u32, Value)> {
        let mut header = [0; 8];
        self.transport.read_exact(&mut header)?;
        let opcode = u32::from_le_bytes(header[..4].try_into().unwrap());
        let length = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
        if length > MAX_FRAME_SIZE {
            return Err(io::Error::other("Discord IPC frame is too large"));
        }
        let mut bytes = vec![0; length];
        self.transport.read_exact(&mut bytes)?;
        let value = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
        Ok((opcode, value))
    }
}

impl Transport {
    fn read_exact(&mut self, buf: &mut [u8]) -> io::Result<()> {
        match self {
            #[cfg(windows)]
            Self::Pipe(file) => file.read_exact(buf),
            #[cfg(unix)]
            Self::Socket(stream) => stream.read_exact(buf),
        }
    }
    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        match self {
            #[cfg(windows)]
            Self::Pipe(file) => file.write_all(buf),
            #[cfg(unix)]
            Self::Socket(stream) => stream.write_all(buf),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            #[cfg(windows)]
            Self::Pipe(file) => file.flush(),
            #[cfg(unix)]
            Self::Socket(stream) => stream.flush(),
        }
    }
}

#[cfg(windows)]
fn connect_transport() -> io::Result<Transport> {
    let mut last_error = None;
    for index in 0..10 {
        let path = format!(r"\\?\pipe\discord-ipc-{index}");
        match std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
        {
            Ok(pipe) => return Ok(Transport::Pipe(pipe)),
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error
        .unwrap_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Discord IPC pipe not found")))
}

#[cfg(unix)]
fn connect_transport() -> io::Result<Transport> {
    use std::{os::unix::net::UnixStream, path::PathBuf, time::Duration};
    let mut roots = Vec::new();
    for key in ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"] {
        if let Some(value) = std::env::var_os(key) {
            roots.push(PathBuf::from(value));
        }
    }
    roots.push(std::env::temp_dir());
    roots.sort();
    roots.dedup();
    let suffixes = [
        "",
        "app/com.discordapp.Discord/",
        "app/dev.vencord.Vesktop/",
        "snap.discord/",
        "discord/",
        "discord-canary/",
        "discordptb/",
    ];
    let mut last_error = None;
    for root in roots {
        for suffix in suffixes {
            for index in 0..10 {
                let path = root.join(suffix).join(format!("discord-ipc-{index}"));
                match UnixStream::connect(&path) {
                    Ok(stream) => {
                        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
                        return Ok(Transport::Socket(stream));
                    }
                    Err(error) => last_error = Some(error),
                }
            }
        }
    }
    Err(last_error
        .unwrap_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Discord IPC socket not found")))
}
