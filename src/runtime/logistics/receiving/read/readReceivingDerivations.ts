/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/read/readReceivingDerivations.ts
   Scope: Recover verified Machine relationships

   PROVENANCE
   Stamped UTC:
     2026-12-21T00:48:18.328Z

   Outflō Temporal Coordinate:
     850327318568547470965451104953

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Derivation Read

   ========================================================== */

import "server-only";

import { executeReceiving } from "../machine/executeReceiving";

import {
    parseReceivingDerivations,
    type ReceivingDerivations,
} from "../model/ReceivingDerivations";

export async function readReceivingDerivations():
    Promise<ReceivingDerivations>
{
    return parseReceivingDerivations(
        await executeReceiving({ kind: "derivations" }),
    );
}
