import { randomUUID } from "node:crypto";
import { isDeepStrictEqual } from "node:util";
import { createTrustedSupabaseClient } from "../../../lib/supabase/trusted/createTrustedSupabaseClient";

type ChromiumEmission = {
  method: string;
  params: Record<string, unknown>;
};

export async function admitBrowser(source: ChromiumEmission) {
  const receivedAt = new Date().toISOString();
  const emissionId = randomUUID();
  const db = createTrustedSupabaseClient();

  const emission = await db
    .from("emissions_browser_source_data")
    .insert({
      emission_id: emissionId,
      method: source.method,
      params: source.params,
    })
    .select("emission_id,emitted_at,method,params")
    .single();

  if (emission.error || !emission.data) {
    throw emission.error ?? new Error("Browser Emission failed");
  }

  const admission = await db
    .from("admissions_browser")
    .insert({
      received_at: receivedAt,
      source: "chromium",
      emission_id: emissionId,
    })
    .select("admission_id,received_at,source,emission_id")
    .single();

  if (admission.error || !admission.data) {
    throw admission.error ?? new Error("Browser Admission failed");
  }

  const admissionReadback = await db
    .from("admissions_browser")
    .select("admission_id,received_at,source,emission_id")
    .eq("admission_id", admission.data.admission_id)
    .single();

  const emissionReadback = await db
    .from("emissions_browser_source_data")
    .select("emission_id,emitted_at,method,params")
    .eq("emission_id", emissionId)
    .single();

  if (
    admissionReadback.error ||
    !admissionReadback.data ||
    !isDeepStrictEqual(admissionReadback.data, admission.data) ||
    emissionReadback.error ||
    !emissionReadback.data ||
    emissionReadback.data.emission_id !== emissionId ||
    emissionReadback.data.method !== source.method ||
    !emissionReadback.data.emitted_at ||
    !isDeepStrictEqual(emissionReadback.data.params, source.params)
  ) {
    throw new Error("Browser persistence readback failed");
  }

  return {
    admissionId: admission.data.admission_id,
    emissionId,
    receivedAt: admission.data.received_at,
    emittedAt: emissionReadback.data.emitted_at,
    persistence: "confirmed",
  };
}
