/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/actions/closeReceivingAction.ts

   PROVENANCE
   Stamped UTC:
     2026-12-21T00:10:25.358Z

   Outflō Temporal Coordinate:
     850326430553961007531599370178

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Close Action

   ========================================================== */

"use server";

import { redirect } from "next/navigation";
import { revalidatePath } from "next/cache";
import { closeReceiving } from "@/runtime/logistics/receiving/participation/closeReceiving";

export async function closeReceivingAction(
    identity: string,
    _previous: string | null,
    _form: FormData,
): Promise<string | null> {
    try {
        await closeReceiving(identity);
    } catch {
        return "Close not confirmed. Return to Receiving and review the records.";
    }

    revalidatePath("/receiving");
    revalidatePath(`/receiving/${identity}`);
    redirect(`/receiving/${identity}`);
}
