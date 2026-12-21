/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/participation/startReceiving.ts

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
   Outflō — Receiving Start Participation

   ========================================================== */

import "server-only";

import { executeReceiving } from "../machine/executeReceiving";

export async function startReceiving(identity: string) {
    return executeReceiving({ kind: "start", identity });
}
