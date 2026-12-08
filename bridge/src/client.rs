use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

pub struct Client {
    reader: BufReader<UnixStream>,
    writer: UnixStream,
    next: u64,
}

impl Client {
    pub fn connect(home_dir: &Path, agent: Option<&str>) -> Result<Client> {
        let path = crate::socket_path(home_dir);
        let stream = UnixStream::connect(&path).context("the Presto app is not running")?;
        stream.set_read_timeout(Some(Duration::from_secs(180)))?;
        let writer = stream.try_clone()?;
        let mut c = Client {
            reader: BufReader::new(stream),
            writer,
            next: 1,
        };
        let mut hello = json!({ "op": "hello", "client": "cli" });
        if let Some(a) = agent {
            hello["agent"] = json!(a);
        }
        c.call(hello)?;
        Ok(c)
    }

    pub fn call(&mut self, mut req: Value) -> Result<Value> {
        let id = self.next;
        self.next += 1;
        req["id"] = json!(id);
        let mut line = serde_json::to_string(&req)?;
        line.push('\n');
        self.writer.write_all(line.as_bytes())?;
        loop {
            let mut buf = String::new();
            if self.reader.read_line(&mut buf)? == 0 {
                bail!("the Presto app closed the connection");
            }
            let v: Value = serde_json::from_str(&buf)?;
            if v.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if v.get("ok").and_then(Value::as_bool) == Some(true) {
                return Ok(v);
            }
            let code = v.get("code").and_then(Value::as_str).unwrap_or("error");
            let error = v.get("error").and_then(Value::as_str).unwrap_or("failed");
            bail!("{error} ({code})");
        }
    }
}
