import WebSocket from "ws";
import { admitBrowser } from "../../runtime/browser/admission/admitBrowser";

type ChromiumEmission = {
  method: string;
  params: Record<string, unknown>;
};

async function main() {
  const response = await fetch("http://127.0.0.1:9222/json");
  if (!response.ok) throw new Error("Chrome discovery failed");

  const targets = await response.json() as Array<{
    type: string;
    webSocketDebuggerUrl?: string;
  }>;

  const target = targets.find(
    t => t.type === "page" && t.webSocketDebuggerUrl
  );

  if (!target?.webSocketDebuggerUrl) {
    throw new Error("No debuggable Chrome page");
  }

  const ws = new WebSocket(target.webSocketDebuggerUrl);

  await new Promise<void>((resolve, reject) => {
    ws.once("open", () => resolve());
    ws.once("error", reject);
  });

  let nextId = 0;

  const pending = new Map<number, {
    resolve: (value: unknown) => void;
    reject: (error: Error) => void;
  }>();

  const emissions: ChromiumEmission[] = [];
  let tracingComplete: (() => void) | undefined;

  ws.on("message", raw => {
    const message = JSON.parse(raw.toString());

    if (typeof message.id === "number") {
      const request = pending.get(message.id);

      if (request) {
        pending.delete(message.id);

        if (message.error) {
          request.reject(new Error(message.error.message));
        } else {
          request.resolve(message.result);
        }
      }
    }

    if (message.method === "Tracing.dataCollected") {
      emissions.push({
        method: message.method,
        params: message.params,
      });
    }

    if (message.method === "Tracing.tracingComplete") {
      tracingComplete?.();
    }
  });

  function send(method: string, params = {}): Promise<unknown> {
    return new Promise((resolve, reject) => {
      const id = ++nextId;
      pending.set(id, { resolve, reject });
      ws.send(JSON.stringify({ id, method, params }));
    });
  }

  try {
    await send("Tracing.start", {
      categories: "devtools.timeline,disabled-by-default-devtools.timeline",
      options: "record-as-much-as-possible",
      transferMode: "ReportEvents",
    });

    await send("Page.enable");

    await send("Page.navigate", {
      url: "data:text/html,<title>Outflo Browser Test</title><script>let x=0;for(let i=0;i<100000;i++)x+=i;</script>",
    });

    await new Promise(resolve => setTimeout(resolve, 60000));

    const finished = new Promise<void>(resolve => {
      tracingComplete = resolve;
    });

    await send("Tracing.end");
    await finished;

    if (emissions.length === 0) {
      throw new Error("No Chromium emissions received");
    }

    let admitted = 0;
    let nativeEvents = 0;

    for (const emission of emissions) {
      const value = emission.params.value;

      if (!Array.isArray(value)) {
        throw new Error("Invalid Chromium trace message");
      }

      const result = await admitBrowser(emission);

      if (result.persistence !== "confirmed") {
        throw new Error("Browser persistence not confirmed");
      }

      admitted++;
      nativeEvents += value.length;
    }

    console.log("BROWSER INGESTION:", JSON.stringify({
      receivedMessages: emissions.length,
      admittedMessages: admitted,
      nativeEvents,
      persistence: "confirmed",
    }, null, 2));
  } finally {
    ws.close();
  }
}

main().catch(error => {
  console.error("BROWSER INGESTION FAILED:", error);
  process.exitCode = 1;
});
