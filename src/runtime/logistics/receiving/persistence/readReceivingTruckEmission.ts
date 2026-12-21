/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/persistence/readReceivingTruckEmission.ts

   PROVENANCE
   Stamped UTC:
     2026-12-20T23:59:18.752Z

   Outflō Temporal Coordinate:
     850326170121200599763883047697

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Truck Emission Recovery

   ========================================================== */

import "server-only";

import { createTrustedSupabaseClient } from
    "@/lib/supabase/trusted/createTrustedSupabaseClient";

import {
    TRUCK_TABLE,
    TRUCK_COLUMNS,
    recoverTruckEmission,
    type TruckEmission,
} from "./ReceivingTruckEmission";

export async function readReceivingTruckEmissions(
    through: string,
): Promise<TruckEmission[]> {
    const client = createTrustedSupabaseClient();
    const records: TruckEmission[] = [];

    let after = "0";

    while (true) {
        const { data, error } = await client
            .from(TRUCK_TABLE)
            .select(TRUCK_COLUMNS)
            .gt("emission_id", after)
            .lte("emission_id", through)
            .order("emission_id")
            .limit(500);

        if (error || !data) {
            throw new Error("Truck emission recovery failed.");
        }

        if (!data.length) return records;

        const batch = data.map(recoverTruckEmission);
        records.push(...batch);

        after = batch[batch.length - 1].identity;
    }
}
