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
        self.write_frame(1, &json!({"cmd":"SET_ACTIVITY","args":{"pid":std::process::id(),"activity":activity},"nonce":nonce}))?;
        loop {
            let (opcode, response) = self.read_frame()?;
            if opcode == 3 {
                self.write_frame(4, &response)?;
                continue;
            }
            if opcode == 1 && response.get("nonce").and_then(Value::as_str) == Some(nonce.as_str())
            {
                if response.get("evt").and_then(Value::as_str) == Some("ERROR") {
                    return Err(io::Error::other(format!(
                        "Discord rejected activity: {response}"
                    )));
                }
                return Ok(());
            }
        }
    }

    fn write_frame(&mut self, opcode: u32, payload: &Value) -> io::Result<()> {
        let bytes = serde_json::to_vec(payload).map_err(io::Error::other)?;
        let length = u32::try_from(bytes.len()).map_err(io::Error::other)?;
        self.transport
            .write_all(&[opcode.to_le_bytes(), length.to_le_bytes()].concat())?;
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
        Ok((
            opcode,
            serde_json::from_slice(&bytes).map_err(io::Error::other)?,
        ))
    }
}

impl Transport {
    fn read_exact(&mut self, b: &mut [u8]) -> io::Result<()> {
        match self {
            #[cfg(windows)]
            Self::Pipe(s) => s.read_exact(b),
            #[cfg(unix)]
            Self::Socket(s) => s.read_exact(b),
        }
    }
    fn write_all(&mut self, b: &[u8]) -> io::Result<()> {
        match self {
            #[cfg(windows)]
            Self::Pipe(s) => s.write_all(b),
            #[cfg(unix)]
            Self::Socket(s) => s.write_all(b),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            #[cfg(windows)]
            Self::Pipe(s) => s.flush(),
            #[cfg(unix)]
            Self::Socket(s) => s.flush(),
        }
    }
}

#[cfg(windows)]
fn connect_transport() -> io::Result<Transport> {
    let mut last = None;
    for i in 0..10 {
        let path = format!(r"\\?\pipe\discord-ipc-{i}");
        match std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
        {
            Ok(pipe) => return Ok(Transport::Pipe(pipe)),
            Err(e) => last = Some(e),
        }
    }
    Err(last
        .unwrap_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Discord IPC pipe not found")))
}

#[cfg(unix)]
fn connect_transport() -> io::Result<Transport> {
    use std::{os::unix::net::UnixStream, path::PathBuf, time::Duration};
    let mut roots = Vec::new();
    for key in ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"] {
        if let Some(v) = std::env::var_os(key) {
            roots.push(PathBuf::from(v));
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
    let mut last = None;
    for root in roots {
        for suffix in suffixes {
            for i in 0..10 {
                match UnixStream::connect(root.join(suffix).join(format!("discord-ipc-{i}"))) {
                    Ok(stream) => {
                        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
                        return Ok(Transport::Socket(stream));
                    }
                    Err(e) => last = Some(e),
                }
            }
        }
    }
    Err(last
        .unwrap_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Discord IPC socket not found")))
}
