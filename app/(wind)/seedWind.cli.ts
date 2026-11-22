import { randomUUID } from "node:crypto";

import {
  resolveUnixMillisecondObservation128,
} from "../../src/machine/resolution/observation/resolveUnixMillisecondObservation128";

import {
  createTrustedSupabaseClient,
} from "../../src/lib/supabase/trusted/createTrustedSupabaseClient";

async function main(): Promise<void> {
  // Observe the initial Wind operation.
  const observedUnixMs = BigInt(Date.now());

  const coordinate =
    resolveUnixMillisecondObservation128(observedUnixMs);

  // Wind originates this evidence.
  const source = "wind.runtime_acceptance.v1";

  const sourceBytes = Buffer.from(
    JSON.stringify({
      source,
      observed_unix_milliseconds: observedUnixMs.toString(),
    }),
    "utf8",
  );

  const emissionId = randomUUID();
  const db = createTrustedSupabaseClient();

  // Preserve Emission first: Admission references it.
  const emitted = await db
    .from("emissions_wind_source_data")
    .insert({
      emission_id: emissionId,
      source_bytes: "\\x" + sourceBytes.toString("hex"),
    })
    .select("emission_id")
    .single();

  if (emitted.error || emitted.data?.emission_id !== emissionId) {
    throw emitted.error ?? new Error("Emission insert failed");
  }

  // Admit the observed occurrence using Machine Time.
  const admitted = await db
    .from("admissions_wind")
    .insert({
      emission_id: emissionId,
      source,
      coordinate: coordinate.toString(),
      provided_timestamp: observedUnixMs.toString(),
    })
    .select(
      "admission_id,emission_id,coordinate,provided_timestamp,database_observed_at",
    )
    .single();

  if (admitted.error || !admitted.data) {
    throw admitted.error ?? new Error(
      "Admission insert failed; Emission may already be persisted",
    );
  }

  // Independently read both persisted records.
  const emissionReadback = await db
    .from("emissions_wind_source_data")
    .select("source_bytes")
    .eq("emission_id", emissionId)
    .single();

  const storedBytes = emissionReadback.data?.source_bytes;

  if (
    emissionReadback.error ||
    typeof storedBytes !== "string" ||
    !storedBytes.startsWith("\\x") ||
    !Buffer.from(storedBytes.slice(2), "hex").equals(sourceBytes)
  ) {
    throw new Error("Exact Emission readback failed");
  }

  const admissionReadback = await db
    .from("admissions_wind")
    .select("admission_id")
    .eq("admission_id", admitted.data.admission_id)
    .eq("emission_id", emissionId)
    .eq("coordinate", coordinate.toString())
    .eq("provided_timestamp", observedUnixMs.toString())
    .single();

  if (
    admissionReadback.error ||
    admissionReadback.data?.admission_id !== admitted.data.admission_id
  ) {
    throw new Error("Exact Admission readback failed");
  }

  console.log(JSON.stringify({
    emissionId,
    admissionId: admitted.data.admission_id,
    coordinate: coordinate.toString(),
    runtimeObservedUnixMs: observedUnixMs.toString(),
    databaseObservedAt: admitted.data.database_observed_at,
    emissionReadback: "exact",
    admissionReadback: "exact",
  }, null, 2));
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
