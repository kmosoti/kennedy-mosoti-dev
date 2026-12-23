#![forbid(unsafe_code)]

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::mpsc;
use tokio::time::timeout;

const FABRIC_VERSION: u32 = 2;
const FABRIC_REGISTRY: &str = "fabrico11y/2";
const MAX_FRAME_BYTES: usize = 65_536;
const MAX_REPLY_BYTES: usize = MAX_FRAME_BYTES + 8_192;
const CHANNEL_CAPACITY: usize = 64;
const IO_TIMEOUT: Duration = Duration::from_millis(500);
const RETRY_DELAYS: [Duration; 3] = [
    Duration::from_millis(50),
    Duration::from_millis(150),
    Duration::from_millis(300),
];

#[derive(Debug, Clone, Serialize)]
struct Identity<'a> {
    producer: &'a str,
    generation: &'a str,
    sequence: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TelemetryData {
    ServiceRequest {
        service: String,
        operation: String,
        duration_ns: u64,
        status: &'static str,
        trace_id: Option<String>,
    },
    Event {
        name: String,
        message: String,
    },
}

#[derive(Debug, Serialize)]
struct Envelope<'a> {
    version: u32,
    registry: &'a str,
    identity: Identity<'a>,
    timestamp_ns: u64,
    resource: &'a str,
    data: &'a TelemetryData,
}

pub fn now_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .min(u64::MAX as u128) as u64
}

pub fn encode_frame(
    producer: &str,
    generation: &str,
    sequence: u64,
    resource: &str,
    timestamp_ns: u64,
    data: &TelemetryData,
) -> Option<Vec<u8>> {
    let env = Envelope {
        version: FABRIC_VERSION,
        registry: FABRIC_REGISTRY,
        identity: Identity {
            producer,
            generation,
            sequence,
        },
        timestamp_ns,
        resource,
        data,
    };
    let json = serde_json::to_vec(&env).ok()?;
    if json.is_empty() || json.len() > MAX_FRAME_BYTES {
        return None;
    }
    let len = u32::try_from(json.len()).ok()?;
    let mut frame = Vec::with_capacity(4 + json.len());
    frame.extend_from_slice(&len.to_be_bytes());
    frame.extend_from_slice(&json);
    Some(frame)
}

fn read_generation_uuid() -> String {
    if let Ok(raw) = std::fs::read_to_string("/proc/sys/kernel/random/uuid") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() && trimmed.len() <= 128 {
            return trimmed.to_owned();
        }
    }
    let ts = now_ns();
    let pid = std::process::id();
    format!("mosoti-web-{pid:x}-{ts:x}")
}

pub struct SpindleSink {
    producer: String,
    generation: String,
    resource: String,
    sequence: AtomicU64,
    dropped: AtomicU64,
    tx: mpsc::Sender<Vec<u8>>,
}

impl SpindleSink {
    pub fn from_env(resource: String) -> Option<Arc<Self>> {
        let socket = std::env::var("SPINDLE_SOCKET").ok()?;
        let trimmed = socket.trim();
        if trimmed.is_empty() {
            return None;
        }
        Some(Self::new(PathBuf::from(trimmed), "mosoti-web", resource))
    }

    pub fn new(socket: PathBuf, producer: &str, resource: String) -> Arc<Self> {
        let (tx, rx) = mpsc::channel(CHANNEL_CAPACITY);
        let generation = read_generation_uuid();
        let sink = Arc::new(Self {
            producer: producer.to_owned(),
            generation,
            resource,
            sequence: AtomicU64::new(1),
            dropped: AtomicU64::new(0),
            tx,
        });
        tokio::spawn(delivery_worker(socket, rx));
        sink
    }

    pub fn emit(&self, data: TelemetryData) {
        let seq = self.sequence.fetch_add(1, Ordering::Relaxed);
        let Some(frame) = encode_frame(
            &self.producer,
            &self.generation,
            seq,
            &self.resource,
            now_ns(),
            &data,
        ) else {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return;
        };
        if self.tx.try_send(frame).is_err() {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn service_request(
        &self,
        service: &str,
        operation: &str,
        duration_ns: u64,
        ok: bool,
        trace_id: Option<String>,
    ) {
        self.emit(TelemetryData::ServiceRequest {
            service: service.to_owned(),
            operation: operation.to_owned(),
            duration_ns,
            status: if ok { "ok" } else { "error" },
            trace_id,
        });
    }

    pub fn event(&self, name: &str, message: String) {
        self.emit(TelemetryData::Event {
            name: name.to_owned(),
            message,
        });
    }

    pub fn dropped_count(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }
}

async fn delivery_worker(socket: PathBuf, mut rx: mpsc::Receiver<Vec<u8>>) {
    while let Some(frame) = rx.recv().await {
        let mut delivered = send_once(&socket, &frame).await.is_ok();
        if !delivered {
            for delay in RETRY_DELAYS {
                tokio::time::sleep(delay).await;
                if send_once(&socket, &frame).await.is_ok() {
                    delivered = true;
                    break;
                }
            }
        }
        let _ = delivered;
    }
}

async fn send_once(socket: &Path, frame: &[u8]) -> Result<(), ()> {
    timeout(IO_TIMEOUT, async {
        let mut stream = UnixStream::connect(socket).await.map_err(|_| ())?;
        stream.write_all(frame).await.map_err(|_| ())?;
        stream.flush().await.map_err(|_| ())?;
        let mut len_buf = [0u8; 4];
        stream.read_exact(&mut len_buf).await.map_err(|_| ())?;
        let reply_len = u32::from_be_bytes(len_buf) as usize;
        if reply_len == 0 || reply_len > MAX_REPLY_BYTES {
            return Err(());
        }
        let mut reply_buf = vec![0u8; reply_len];
        stream.read_exact(&mut reply_buf).await.map_err(|_| ())?;
        let val: serde_json::Value = serde_json::from_slice(&reply_buf).map_err(|_| ())?;
        if val.get("result").and_then(|v| v.as_str()) == Some("receipt") {
            Ok(())
        } else {
            Err(())
        }
    })
    .await
    .map_err(|_| ())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::UnixListener;

    #[test]
    fn encodes_valid_v2_frames() {
        let sr = TelemetryData::ServiceRequest {
            service: "mosoti-web".into(),
            operation: "GET /".into(),
            duration_ns: 42_000,
            status: "ok",
            trace_id: Some("0123456789abcdef".into()),
        };
        let frame = encode_frame("mosoti-web", "gen-1", 1, "host/test", 123, &sr).unwrap();
        let len = u32::from_be_bytes([frame[0], frame[1], frame[2], frame[3]]) as usize;
        assert_eq!(len, frame.len() - 4);
        let val: serde_json::Value = serde_json::from_slice(&frame[4..]).unwrap();
        assert_eq!(val["version"], 2);
        assert_eq!(val["registry"], "fabrico11y/2");
        assert_eq!(val["identity"]["producer"], "mosoti-web");
        assert_eq!(val["identity"]["sequence"], 1);
        assert_eq!(val["data"]["kind"], "service_request");
        assert_eq!(val["data"]["status"], "ok");

        let ev = TelemetryData::Event {
            name: "mosoti.resume".into(),
            message: "outcome=ok".into(),
        };
        let ev_frame = encode_frame("mosoti-web", "gen-1", 2, "host/test", 124, &ev).unwrap();
        let ev_val: serde_json::Value = serde_json::from_slice(&ev_frame[4..]).unwrap();
        assert_eq!(ev_val["data"]["kind"], "event");
        assert_eq!(ev_val["data"]["name"], "mosoti.resume");
    }

    #[tokio::test]
    async fn delivers_framed_observation_over_uds() {
        let base = if std::path::Path::new("/data/tmp").is_dir() {
            PathBuf::from("/data/tmp")
        } else {
            let home = std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            home.join(".mosoti-web-ci-tmp")
        };
        let dir = base.join(format!(
            "mosoti-spindle-test-{}-{}",
            std::process::id(),
            now_ns()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let sock_path = dir.join("spindle.sock");
        let listener = UnixListener::bind(&sock_path).unwrap();

        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut len_buf = [0u8; 4];
            stream.read_exact(&mut len_buf).await.unwrap();
            let body_len = u32::from_be_bytes(len_buf) as usize;
            let mut body = vec![0u8; body_len];
            stream.read_exact(&mut body).await.unwrap();
            let reply = br#"{"result":"receipt","receipt":{"id":1}}"#;
            let rlen = (reply.len() as u32).to_be_bytes();
            stream.write_all(&rlen).await.unwrap();
            stream.write_all(reply).await.unwrap();
            stream.flush().await.unwrap();
            body
        });

        let sink = SpindleSink::new(sock_path.clone(), "mosoti-web", "host/unit".into());
        sink.service_request("mosoti-web", "GET /", 1000, true, Some("abcd1234".into()));

        let received = timeout(Duration::from_secs(2), server)
            .await
            .unwrap()
            .unwrap();
        let val: serde_json::Value = serde_json::from_slice(&received).unwrap();
        assert_eq!(val["version"], 2);
        assert_eq!(val["registry"], "fabrico11y/2");
        assert_eq!(val["data"]["kind"], "service_request");
        assert_eq!(val["data"]["trace_id"], "abcd1234");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
