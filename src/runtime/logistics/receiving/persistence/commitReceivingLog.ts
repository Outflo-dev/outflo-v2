/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING
   File: src/runtime/logistics/receiving/persistence/commitReceivingLog.ts
   Owner: commitReceivingLog
   ========================================================== */

import "server-only";

import { createTrustedSupabaseClient } from "@/lib/supabase/trusted/createTrustedSupabaseClient";
import {
    TABLE, COLUMNS, encode, recoverRow, sameEmission,
    type MachineEmission,
} from "./ReceivingEmission";

export async function commitReceivingLog(
    record: MachineEmission,
): Promise<void> {
    const client = createTrustedSupabaseClient();

    const { error } = await client.from(TABLE).insert({
        admission_id: record.identity,
        provenance: encode(record.provenance),
        information: encode(record.information),
    });

    if (error) throw new Error("Cloud admission not confirmed.");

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
        throw new Error("Cloud recovery mismatch.");
    }
}
