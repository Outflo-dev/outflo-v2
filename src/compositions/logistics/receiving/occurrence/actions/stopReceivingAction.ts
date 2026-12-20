/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/actions/stopReceivingAction.ts
   Scope: Orchestrate explicit Guide Stop participation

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
   Outflō — Receiving Stop Action

   ========================================================== */

"use server";

import { redirect } from "next/navigation";
import { revalidatePath } from "next/cache";

import { stopReceiving } from "@/runtime/logistics/receiving/participation/stopReceiving";

export async function stopReceivingAction(
    identity: string,
    _previous: string | null,
    _formData: FormData,
): Promise<string | null> {
    let startIdentity: string;

    try {
        const receipt = await stopReceiving(identity);
        startIdentity = receipt.startIdentity;
    } catch {
        return "Stop could not be confirmed. Return to Receiving and review this occurrence before trying again.";
    }

    revalidatePath("/receiving");
    revalidatePath(`/receiving/${startIdentity}`);

    redirect(`/receiving/${startIdentity}`);
}
