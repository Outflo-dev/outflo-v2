/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/actions/startReceivingAction.ts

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
   Outflō — Receiving Start Action

   ========================================================== */

"use server";

import { redirect } from "next/navigation";
import { revalidatePath } from "next/cache";
import { startReceiving } from "@/runtime/logistics/receiving/participation/startReceiving";

export async function startReceivingAction(
    identity: string,
    _previous: string | null,
    _form: FormData,
): Promise<string | null> {
    try {
        await startReceiving(identity);
    } catch {
        return "Start not confirmed. Return to Receiving and review the records.";
    }

    revalidatePath("/receiving");
    revalidatePath(`/receiving/${identity}`);
    redirect(`/receiving/${identity}`);
}
