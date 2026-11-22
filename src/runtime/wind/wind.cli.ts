/*
 * OUTFLO — WIND
 *
 * One completed Admission supplies the evidence
 * for the next Admission.
 *
 * Machine owns canonical temporal mathematics.
 * Wind owns continuation.
 */

import { machine } from "../../machine";
import { admitWind } from "./admitWind";

type CompletedWind =
  Awaited<ReturnType<typeof admitWind>>;

function readDuration(args: string[]): number | null {
  if (args.length === 1 && args[0] === "--continuous") {
    return null;
  }

  if (args.length !== 2 || args[0] !== "--for") {
    throw new Error(
      "Usage: wind.cli.ts --for 5s | 1m | 1h | --continuous",
    );
  }

  const match = /^([1-9]\d*)(s|m|h)$/.exec(args[1]);

  if (!match) {
    throw new Error("Expected duration such as 5s, 1m, or 1h");
  }

  const multiplier = {
    s: 1000,
    m: 60000,
    h: 3600000,
  }[match[2] as "s" | "m" | "h"];

  const duration = Number(match[1]) * multiplier;

  if (
    !Number.isSafeInteger(duration) ||
    duration > 86400000
  ) {
    throw new Error("Duration must be at most 24 hours");
  }

  return duration;
}

async function main(): Promise<void> {
  const duration = readDuration(process.argv.slice(2));

  // Operational deadline only; not canonical Machine Time.
  const deadline =
    duration === null ? null : Date.now() + duration;

  let stopping = false;
  let completed = 0;
  let previous: CompletedWind | null = null;

  function requestStop() {
    stopping = true;
    console.log(
      "WIND STOP REQUESTED — finishing current operation.",
    );
  }

  process.on("SIGINT", requestStop);
  process.on("SIGTERM", requestStop);

  console.log("=== WIND STARTED ===");

  try {
    while (
      !stopping &&
      (deadline === null || Date.now() < deadline)
    ) {
      let observedUnixMs: bigint;
      let evidence: Buffer;
      let source: string;

      if (previous === null) {
        // Initial runtime observation.
        observedUnixMs = BigInt(Date.now());

        evidence = Buffer.from(JSON.stringify({
          kind: "wind-runtime-observation",
          observedUnixMs: observedUnixMs.toString(),
        }));

        source = "wind:runtime-observation";
      } else {
        // The preceding successful database write
        // supplies this operation's original evidence.
        const timestamp = Date.parse(
          previous.persisted.database_observed_at,
        );

        if (!Number.isSafeInteger(timestamp)) {
          throw new Error(
            "Invalid preceding database observation",
          );
        }

        observedUnixMs = BigInt(timestamp);

        evidence = Buffer.from(
          JSON.stringify(previous.persisted),
        );

        source = "wind:database-write-response";
      }

      const current = await admitWind(
        evidence,
        source,
        observedUnixMs,
      );

      const durationBetween =
        previous === null
          ? null
          : machine.clock.serializeTemporalDuration128(
              machine.clock.measureTemporalDurationBetweenInstants(
                previous.coordinate,
                current.coordinate,
              ),
            );

      completed++;

      console.log(JSON.stringify({
        wind: completed,
        predecessorAdmissionId:
          previous?.persisted.admission_id ?? null,
        admissionId: current.persisted.admission_id,
        emissionId: current.persisted.emission_id,
        databaseObservedAt:
          current.persisted.database_observed_at,
        durationFromPredecessor: durationBetween,
        persistence: "confirmed",
      }, null, 2));

      // The next iteration consumes this completed result.
      previous = current;
    }
  } finally {
    console.log("=== WIND STOPPED ===");

    console.log(JSON.stringify({
      completed,
      lastConfirmedAdmissionId:
        previous?.persisted.admission_id ?? null,
      lastConfirmedEmissionId:
        previous?.persisted.emission_id ?? null,
    }, null, 2));
  }
}

main().catch(error => {
  console.error("WIND FAILED:", error);
  process.exitCode = 1;
});
