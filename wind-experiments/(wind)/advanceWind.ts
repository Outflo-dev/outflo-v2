import { randomUUID } from "node:crypto";

import {
  resolveUnixMillisecondObservation128,
} from "../../src/machine/resolution/observation/resolveUnixMillisecondObservation128";

import {
  createTrustedSupabaseClient,
} from "../../src/lib/supabase/trusted/createTrustedSupabaseClient";

export async function advanceWind(previousAdmissionId: string) {
  if (
    !/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(
      previousAdmissionId,
    )
  ) {
    throw new Error("A valid predecessor Admission ID is required.");
  }

  const db = createTrustedSupabaseClient();

  // Read evidence of the preceding Admission write.
  const previous = await db
    .from("admissions_wind")
    .select(
      "admission_id,emission_id,source,provided_timestamp,database_observed_at",
    )
    .eq("admission_id", previousAdmissionId)
    .single();

  if (previous.error || !previous.data) {
    throw previous.error ?? new Error("Predecessor not found.");
  }

  const databaseTimestamp = previous.data.database_observed_at;

  if (typeof databaseTimestamp !== "string") {
    throw new Error("Predecessor database timestamp missing.");
  }

  const unixMs = Date.parse(databaseTimestamp);

  if (!Number.isSafeInteger(unixMs)) {
    throw new Error("Database timestamp cannot be resolved safely.");
  }

  // Machine owns the temporal coordinate.
  // Original microsecond timestamp is preserved in evidence.
  const coordinate =
    resolveUnixMillisecondObservation128(BigInt(unixMs));

  const source = "wind.database_write_observed.v1";
  const emissionId = randomUUID();

  // Preserve the selected database response as received by
  // this runtime, before adding Wind's new identities.
  const sourceBytes = Buffer.from(
    JSON.stringify(previous.data),
    "utf8",
  );

  const emitted = await db
    .from("emissions_wind_source_data")
    .insert({
      emission_id: emissionId,
      source_bytes: "\\x" + sourceBytes.toString("hex"),
    })
    .select("emission_id")
    .single();

  if (emitted.error || emitted.data?.emission_id !== emissionId) {
    throw emitted.error ?? new Error("Emission persistence failed.");
  }

  const admitted = await db
    .from("admissions_wind")
    .insert({
      emission_id: emissionId,
      source,
      coordinate: coordinate.toString(),
      provided_timestamp: databaseTimestamp,
    })
    .select(
      "admission_id,emission_id,coordinate,provided_timestamp,database_observed_at",
    )
    .single();

  if (admitted.error || !admitted.data) {
    throw admitted.error ?? new Error(
      "Admission failed; inspect persistence before retrying.",
    );
  }

  // Verify preserved Emission bytes.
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
    throw new Error("Exact Emission readback failed.");
  }

  // Verify the persisted Admission without converting
  // its 128-bit coordinate into a JavaScript Number.
  const admissionReadback = await db
    .from("admissions_wind")
    .select("admission_id,database_observed_at")
    .eq("admission_id", admitted.data.admission_id)
    .eq("emission_id", emissionId)
    .eq("coordinate", coordinate.toString())
    .eq("provided_timestamp", databaseTimestamp)
    .single();

  if (
    admissionReadback.error ||
    admissionReadback.data?.admission_id !== admitted.data.admission_id ||
    admissionReadback.data?.database_observed_at !==
      admitted.data.database_observed_at
  ) {
    throw new Error("Exact Admission readback failed.");
  }

  return {
    predecessorAdmissionId: previousAdmissionId,
    predecessorDatabaseTimestamp: databaseTimestamp,
    emissionId,
    admissionId: admitted.data.admission_id,
    coordinate: coordinate.toString(),
    databaseObservedAt: admitted.data.database_observed_at,
    emissionReadback: "exact",
    admissionReadback: "exact",
  };
}
