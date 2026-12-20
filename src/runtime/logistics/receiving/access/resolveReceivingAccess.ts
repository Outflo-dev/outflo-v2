/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/access/resolveReceivingAccess.ts
   Scope: Authenticated Receiving participation

   PROVENANCE

   Stamped UTC:
     2026-12-20T19:28:09.820Z

   Outflō Temporal Coordinate:
     850319814098498064435295177587

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Access

   ========================================================== */

import "server-only";

import { createClient } from "@/lib/supabase/server";

export async function resolveReceivingAccess() {
    const supabase = await createClient();
    const { data: { user }, error } = await supabase.auth.getUser();

    if (error || !user) {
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
