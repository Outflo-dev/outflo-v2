import { randomUUID } from "node:crypto";

import { machine } from "../../machine";

import {
  createTrustedSupabaseClient,
} from "../../lib/supabase/trusted/createTrustedSupabaseClient";

const db = createTrustedSupabaseClient();

type WindAdmission = {
  admission_id: string;
  emission_id: string;
  database_observed_at: string;
};

export async function admitWind(
  sourceBytes: Buffer,
  source: string,
  observedUnixMs: bigint,
) {
  const emissionId = randomUUID();

  const coordinate =
    machine.clock.resolveUnixMillisecondObservation128(
      observedUnixMs,
    );

  // Preserve this occurrence's original evidence.
  const emission = await db
    .from("emissions_wind_source_data")
    .insert({
      emission_id: emissionId,
      source_bytes: "\\x" + sourceBytes.toString("hex"),
    })
    .select("emission_id")
    .single();

  if (emission.error || emission.data?.emission_id !== emissionId) {
    throw emission.error ?? new Error("Emission persistence failed");
  }

  // Establish the occurrence on Machine Time.
  const admission = await db
    .from("admissions_wind")
    .insert({
      emission_id: emissionId,
      source,
      coordinate: coordinate.toString(),
      provided_timestamp: observedUnixMs.toString(),
    })
    .select("admission_id,emission_id,database_observed_at")
    .single();

  if (admission.error || !admission.data) {
    throw admission.error ?? new Error("Admission persistence failed");
  }

  const persisted = admission.data as WindAdmission;

  // Independently confirm the Admission fields.
  const admissionReadback = await db
    .from("admissions_wind")
    .select("admission_id")
    .eq("admission_id", persisted.admission_id)
    .eq("emission_id", emissionId)
    .eq("source", source)
    .eq("coordinate", coordinate.toString())
    .eq("provided_timestamp", observedUnixMs.toString())
    .single();

  if (
    admissionReadback.error ||
    admissionReadback.data?.admission_id !== persisted.admission_id
  ) {
    throw new Error("Exact Admission readback failed");
  }

  // Independently confirm the original Emission bytes.
  const emissionReadback = await db
    .from("emissions_wind_source_data")
    .select("source_bytes")
    .eq("emission_id", emissionId)
    .single();

  const stored = emissionReadback.data?.source_bytes;

  if (
    emissionReadback.error ||
    typeof stored !== "string" ||
    !stored.startsWith("\\x") ||
    !Buffer.from(stored.slice(2), "hex").equals(sourceBytes)
  ) {
    throw new Error("Exact Emission readback failed");
  }

  console.log(JSON.stringify({
    admissionId: persisted.admission_id,
    emissionId,
    coordinate: coordinate.toString(),
    databaseObservedAt: persisted.database_observed_at,
    persistence: "confirmed",
    exactEmissionReadback: true,
  }, null, 2));

  return {
    persisted,
    coordinate,
  };
}
