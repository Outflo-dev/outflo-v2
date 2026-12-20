/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/participation/stopReceiving.ts
   Scope: Execute authorized Stop participation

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
   Outflō — Receiving Stop Participation

   ========================================================== */

import "server-only";

import {
    executeReceiving,
    type ReceivingActionReceipt,
} from "../machine/executeReceiving";

export async function stopReceiving(
    identity: string,
): Promise<ReceivingActionReceipt> {
    return executeReceiving({
        kind: "stop",
        identity,
    });
}
