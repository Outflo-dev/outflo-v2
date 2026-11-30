import { advanceWind } from "./advanceWind";

function parseDuration(value: string): number {
  const match = /^([1-9]\d*)(s|m|h)$/.exec(value);

  if (!match) {
    throw new Error("Duration must be like 10s, 5m, or 1h.");
  }

  const multiplier = {
    s: 1000,
    m: 60000,
    h: 3600000,
  }[match[2] as "s" | "m" | "h"];

  const duration = Number(match[1]) * multiplier;

  if (!Number.isSafeInteger(duration) || duration <= 0) {
    throw new Error("Invalid duration.");
  }

  return duration;
}

async function main(): Promise<void> {
  const [action, initialAdmissionId, option, durationValue] =
    process.argv.slice(2);

  if (
    action !== "on" ||
    !initialAdmissionId ||
    (option !== undefined && option !== "--for") ||
    (option !== undefined && !durationValue) ||
    (option === undefined && durationValue !== undefined)
  ) {
    throw new Error(
      "Usage: runWind.cli.ts on <admission-id> [--for 10s]",
    );
  }

  const durationMs = durationValue
    ? parseDuration(durationValue)
    : null;

  const deadline = durationMs === null
    ? null
    : Date.now() + durationMs;

  let running = true;
  let completed = 0;
  let currentAdmissionId = initialAdmissionId;

  const stop = () => {
    running = false;
    console.log("\nWind stopping after current operation...");
  };

  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);

  console.log(JSON.stringify({
    wind: "ON",
    initialAdmissionId,
    duration: durationValue ?? "continuous",
  }, null, 2));

  try {
    while (
      running &&
      (deadline === null || Date.now() < deadline)
    ) {
      // The preceding completed Admission is the input.
      const result = await advanceWind(currentAdmissionId);

      // Only a fully confirmed operation advances the chain.
      currentAdmissionId = result.admissionId;
      completed++;

      console.log(JSON.stringify({
        wind: completed,
        predecessorAdmissionId: result.predecessorAdmissionId,
        emissionId: result.emissionId,
        admissionId: result.admissionId,
        databaseObservedAt: result.databaseObservedAt,
        emissionReadback: result.emissionReadback,
        admissionReadback: result.admissionReadback,
      }));
    }
  } finally {
    console.log(JSON.stringify({
      wind: "OFF",
      completed,
      lastConfirmedAdmissionId: currentAdmissionId,
    }, null, 2));
  }
}

main().catch((error) => {
  console.error("Wind stopped on error:", error);
  process.exitCode = 1;
});
