/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/participation/createReceiving.ts

   PROVENANCE
   Stamped UTC:
     2026-12-20T23:59:18.752Z

   Outflō Temporal Coordinate:
     850326170121200599763883047697

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Creation Participation

   ========================================================== */

import "server-only";

import { executeReceiving } from "../machine/executeReceiving";

export async function createReceiving(
    asn: string,
    reference: string,
) {
    // Validate the external reference, but do not persist it
    // or transport it into Machine execution.
    if (!/^\d{6}$/.test(asn)) {
        throw new Error("ASN must contain six digits.");
    }

    return executeReceiving({ kind: "create", reference });
}
