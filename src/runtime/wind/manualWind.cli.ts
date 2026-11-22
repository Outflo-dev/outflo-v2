import { machine } from "../../machine";
import { admitWind } from "./admitWind";

async function main() {
  // First actual runtime observation.
  const firstUnixMs = BigInt(Date.now());

  const firstEvidence = Buffer.from(JSON.stringify({
    kind: "wind-runtime-observation",
    observedUnixMs: firstUnixMs.toString(),
  }));

  console.log("=== WIND 0 ===");

  const first = await admitWind(
    firstEvidence,
    "wind:runtime-observation",
    firstUnixMs,
  );

  // The database supplied this timestamp during the
  // preceding Admission write, which has now succeeded.
  const secondUnixMsNumber = Date.parse(
    first.persisted.database_observed_at,
  );

  if (!Number.isSafeInteger(secondUnixMsNumber)) {
    throw new Error("Invalid database observation timestamp");
  }

  const secondUnixMs = BigInt(secondUnixMsNumber);

  // Preserve the actual response data returned by Supabase.
  // This is a serialized response snapshot, not raw HTTP bytes.
  const secondEvidence = Buffer.from(
    JSON.stringify(first.persisted),
  );

  console.log("=== WIND 1 ===");

  const second = await admitWind(
    secondEvidence,
    "wind:database-write-response",
    secondUnixMs,
  );

  const duration =
    machine.clock.measureTemporalDurationBetweenInstants(
      first.coordinate,
      second.coordinate,
    );

  console.log("=== MANUAL WIND COMPLETE ===");

  console.log(JSON.stringify({
    firstAdmissionId: first.persisted.admission_id,
    secondAdmissionId: second.persisted.admission_id,
    firstEmissionId: first.persisted.emission_id,
    secondEmissionId: second.persisted.emission_id,
    duration: machine.clock.serializeTemporalDuration128(duration),
    clockDefinition: "v1",
    complete: true,
  }, null, 2));
}

main().catch((error) => {
  console.error("MANUAL WIND FAILED:", error);
  process.exitCode = 1;
});
