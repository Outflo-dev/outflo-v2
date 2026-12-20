/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING
   File: src/runtime/logistics/receiving/persistence/readReceivingLog.ts
   Owner: readReceivingLog
   ========================================================== */

import "server-only";

import { createTrustedSupabaseClient } from "@/lib/supabase/trusted/createTrustedSupabaseClient";
import { TABLE, COLUMNS, recoverRow, type MachineEmission } from "./ReceivingEmission";

export async function readReceivingLog(): Promise<MachineEmission[]> {
    const client = createTrustedSupabaseClient();
    const records: MachineEmission[] = [];
    let after = "0";

    while (true) {
        const { data, error } = await client
            .from(TABLE)
            .select(COLUMNS)
            .gt("admission_id", after)
            .order("admission_id")
            .limit(500);

        if (error || !data) throw new Error("Cloud read failed.");
        if (!data.length) return records;

        const batch = data.map(recoverRow);
        records.push(...batch);

        const next = batch[batch.length - 1].identity;
        if (next === after) throw new Error("Cloud recovery stalled.");

        after = next;
    }
}
