import net from "node:net";

const socketPath = process.env.PRESTO_FAKE_SOCKET;
let pending = Buffer.alloc(0);
let sock = null;
let closed = false;

function write(obj) {
  const body = Buffer.from(JSON.stringify(obj));
  const len = Buffer.alloc(4);
  len.writeUInt32LE(body.length);
  process.stdout.write(Buffer.concat([len, body]));
}

function onBrowser(msg) {
  if (closed) return write({ id: msg.id ?? null, ok: false, code: "app-closed", error: "Open the Presto app to use your vault in this browser." });
  sock.write(JSON.stringify(msg) + "\n");
}

const queue = [];
sock = net.connect(socketPath);
sock.on("connect", () => queue.splice(0).forEach(onBrowser));
sock.on("error", () => {
  closed = true;
  queue.splice(0).forEach(onBrowser);
});
let lines = "";
sock.on("data", (d) => {
  lines += d.toString("utf8");
  let i;
  while ((i = lines.indexOf("\n")) >= 0) {
    const line = lines.slice(0, i);
    lines = lines.slice(i + 1);
    if (line.trim()) write(JSON.parse(line));
  }
});
sock.on("close", () => {
  if (!closed) process.exit(0);
});

process.stdin.on("data", (chunk) => {
  pending = Buffer.concat([pending, chunk]);
  while (pending.length >= 4) {
    const n = pending.readUInt32LE(0);
    if (pending.length < 4 + n) break;
    const msg = JSON.parse(pending.subarray(4, 4 + n).toString("utf8"));
    pending = pending.subarray(4 + n);
    if (sock.connecting) queue.push(msg);
    else onBrowser(msg);
  }
});
process.stdin.on("end", () => process.exit(0));
