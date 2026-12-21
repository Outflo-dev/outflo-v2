/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/persistence/commitReceivingLog.ts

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
   Outflō — Receiving Atomic Persistence

   ========================================================== */

import "server-only";

import { createTrustedSupabaseClient } from
    "@/lib/supabase/trusted/createTrustedSupabaseClient";

import {
    TABLE, COLUMNS, encode, recoverRow, sameEmission,
    type MachineEmission,
} from "./ReceivingEmission";

import {
    TRUCK_TABLE, TRUCK_COLUMNS,
    recoverTruckEmission, sameTruckEmission,
    type TruckEmission,
} from "./ReceivingTruckEmission";

export async function commitReceivingLog(
    record: MachineEmission,
    truck: TruckEmission | null,
): Promise<void> {
    if (truck && truck.identity !== record.identity) {
        throw new Error("Truck emission identity mismatch.");
    }

    const client = createTrustedSupabaseClient();

    const { error } = await client.rpc("commit_receiving_v2", {
        p_admission_id: record.identity,
        p_provenance: encode(record.provenance),
        p_information: encode(record.information),
        p_truck_information: truck
            ? encode(truck.information)
            : null,
    });

    if (error) {
        throw new Error("Cloud admission not confirmed.");
    }

    const recovered = await client
        .from(TABLE)
        .select(COLUMNS)
        .eq("admission_id", record.identity)
        .single();

    if (
        recovered.error ||
        !recovered.data ||
        !sameEmission(record, recoverRow(recovered.data))
    ) {
        throw new Error("Cloud admission recovery mismatch.");
    }

    if (truck) {
        const emitted = await client
            .from(TRUCK_TABLE)
            .select(TRUCK_COLUMNS)
            .eq("emission_id", truck.identity)
            .single();

        if (
            emitted.error ||
            !emitted.data ||
            !sameTruckEmission(
                truck,
                recoverTruckEmission(emitted.data),
            )
        ) {
            throw new Error("Cloud truck emission recovery mismatch.");
        }
    }
}
