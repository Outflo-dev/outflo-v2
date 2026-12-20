/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/access/resolveReceivingAccess.ts
   Scope: Resolve authorized Receiving access

   PROVENANCE

   Stamped UTC:
     2026-12-20T16:33:03.104Z

   Outflō Temporal Coordinate:
     850315709285384020367900991399

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     System UTC observation, millisecond resolution
     Rust Machine — verified source-stamping batch

   OWNERSHIP
   Outflō — Receiving Access

   ========================================================== */

import "server-only";

import { isAbsolute } from "node:path";
import { createClient } from "@/lib/supabase/server";

export async function resolveReceivingAccess() {
    if (process.env.NODE_ENV !== "development") {
        throw new Error("Receiving development boundary unavailable.");
    }

    const owner = process.env.OUTFLO_RECEIVING_GUIDE_ID;
    const log = process.env.OUTFLO_RECEIVING_LOG;

    if (!owner || !log || !isAbsolute(log)) {
        throw new Error("Receiving development configuration required.");
    }

    const supabase = await createClient();

    const { data: { user }, error } =
        await supabase.auth.getUser();

    if (error || !user || user.id !== owner) {
        throw new Error("Authorized Receiving Guide required.");
    }

    return {
        log,
        timezone: "America/New_York",
        locale: "en-US-u-ca-gregory-hc-h12",
    };
}
