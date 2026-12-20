/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/read/readReceivingPopulation.ts
   Scope: Recover the verified Receiving population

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
   Outflō — Receiving Population Read

   ========================================================== */

import "server-only";

import { executeReceiving } from "../machine/executeReceiving";

import {
    parseReceivingPopulation,
    type ReceivingPopulationModel,
} from "../model/ReceivingPopulation";

export async function readReceivingPopulation():
    Promise<ReceivingPopulationModel>
{
    const response = await executeReceiving({
        kind: "population",
    });

    return parseReceivingPopulation(response);
}
