const WebSocket = require("ws");

async function main() {
  const targets = await fetch("http://127.0.0.1:9222/json")
    .then(r => r.json());

  const target = targets.find(t =>
    t.type === "page" && t.webSocketDebuggerUrl
  );

  if (!target) {
    throw new Error("No debuggable Chrome page found");
  }

  const ws = new WebSocket(target.webSocketDebuggerUrl);

  await new Promise((resolve, reject) => {
    ws.once("open", resolve);
    ws.once("error", reject);
  });

  let nextId = 0;
  const pending = new Map();
  const events = [];

  ws.on("message", raw => {
    const message = JSON.parse(raw.toString());

    if (message.id && pending.has(message.id)) {
      const { resolve, reject } = pending.get(message.id);
      pending.delete(message.id);

      if (message.error) reject(new Error(message.error.message));
      else resolve(message.result);
    }

    if (message.method === "Tracing.dataCollected") {
      events.push(...message.params.value);
    }

    if (message.method === "Tracing.tracingComplete") {
      complete?.();
    }
  });

  function send(method, params = {}) {
    return new Promise((resolve, reject) => {
      const id = ++nextId;
      pending.set(id, { resolve, reject });
      ws.send(JSON.stringify({ id, method, params }));
    });
  }

  let complete;

  try {
    await send("Tracing.start", {
      categories: "devtools.timeline,disabled-by-default-devtools.timeline",
      options: "record-as-much-as-possible",
      transferMode: "ReportEvents"
    });

    console.log("LIVE BROWSER TRACING STARTED");

    await send("Page.enable");

    await send("Page.navigate", {
      url: "data:text/html,<title>Outflo Browser Test</title><script>let x=0;for(let i=0;i<100000;i++)x+=i;</script>"
    });

    await new Promise(resolve => setTimeout(resolve, 2000));

    const finished = new Promise(resolve => {
      complete = resolve;
    });

    await send("Tracing.end");
    await finished;

    const tasks = events.filter(e => e.name === "RunTask");

    console.log(JSON.stringify({
      receivedEvents: events.length,
      runTasks: tasks.length,
      stampedRunTasks: tasks.filter(e =>
        Number.isSafeInteger(e.ts)
      ).length,
      firstRunTask: tasks[0] ?? null
    }, null, 2));
  } finally {
    ws.close();
  }
}

main().catch(error => {
  console.error("BROWSER OBSERVATION FAILED:", error);
  process.exitCode = 1;
});
