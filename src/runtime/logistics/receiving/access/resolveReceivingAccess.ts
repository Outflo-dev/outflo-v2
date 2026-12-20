/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING
   File: src/runtime/logistics/receiving/access/resolveReceivingAccess.ts
   Owner: resolveReceivingAccess
   ========================================================== */

import "server-only";

import { createClient } from "@/lib/supabase/server";

export async function resolveReceivingAccess() {
    const owner = process.env.OUTFLO_RECEIVING_GUIDE_ID;

    if (!owner) throw new Error("Receiving Guide not configured.");

    const supabase = await createClient();
    const { data: { user }, error } = await supabase.auth.getUser();

    if (error || !user || user.id !== owner) {
        throw new Error("Authorized Receiving Guide required.");
    }

    return {
        timezone: "America/New_York",
        locale: "en-US-u-ca-gregory-hc-h12",
    };
}

export async function hasReceivingAccess(): Promise<boolean> {
    try {
        await resolveReceivingAccess();
        return true;
    } catch {
        return false;
    }
}
