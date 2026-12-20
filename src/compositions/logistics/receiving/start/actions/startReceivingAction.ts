/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/start/actions/startReceivingAction.ts
   Scope: Orchestrate explicit Guide Start participation

   PROVENANCE

   Stamped UTC:
     2026-12-20T16:35:59.060Z

   Outflō Temporal Coordinate:
     850315778028699847571940998897

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     System UTC observation, millisecond resolution
     Rust Machine — verified source-stamping batch

   OWNERSHIP
   Outflō — Receiving Start Action

   ========================================================== */

"use server";

import { redirect } from "next/navigation";
import { revalidatePath } from "next/cache";

import { startReceiving } from "@/runtime/logistics/receiving/participation/startReceiving";

export async function startReceivingAction(
    _previous: string | null,
    _formData: FormData,
): Promise<string | null> {
    let identity: string;

    try {
        const receipt = await startReceiving();
        identity = receipt.startIdentity;
    } catch {
        return "Start could not be confirmed. Return to Receiving and review the records before trying again.";
    }

    revalidatePath("/receiving");
    redirect(`/receiving/${identity}`);
}
