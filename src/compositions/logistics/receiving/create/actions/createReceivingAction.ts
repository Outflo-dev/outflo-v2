/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/create/actions/createReceivingAction.ts

   PROVENANCE
   Stamped UTC:
     2026-12-21T01:10:00.568Z

   Outflō Temporal Coordinate:
     850327827333781977422685068926

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Creation Action

   ========================================================== */

"use server";

import { redirect } from "next/navigation";
import { revalidatePath } from "next/cache";
import { createReceiving } from "@/runtime/logistics/receiving/participation/createReceiving";

export async function createReceivingAction(
    _previous: string | null,
    form: FormData,
): Promise<string | null> {
    const asn = form.get("asn");
    const reference = form.get("reference");

    if (typeof asn !== "string" || !/^\d{6}$/.test(asn)) {
        return "Enter the six-digit ASN.";
    }

    if (
        typeof reference !== "string" ||
        !/^\d{3}-\d{2}$/.test(reference)
    ) {
        return "Enter a truck reference such as 110-01.";
    }

    try {
        await createReceiving(asn, reference);
    } catch {
        return "Creation not confirmed. Return to Receiving and review the records.";
    }

    revalidatePath("/receiving");
    redirect("/receiving");
}
