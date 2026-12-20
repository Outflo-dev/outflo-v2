/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/read/readReceivingOccurrence.ts
   Scope: Resolve one occurrence from the verified population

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
   Outflō — Receiving Occurrence Read

   ========================================================== */

import "server-only";

import type { ReceivingRecord } from "../model/ReceivingPopulation";
import { readReceivingPopulation } from "./readReceivingPopulation";

export async function readReceivingOccurrence(
    identity: string,
): Promise<ReceivingRecord | null> {
    const population = await readReceivingPopulation();

    return population.records.find(
        record => record.identity === identity,
    ) ?? null;
}
