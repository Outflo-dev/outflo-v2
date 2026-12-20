/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/ReceivingComposition.tsx
   Scope: Compose the Receiving experience

   PROVENANCE

   Stamped UTC:
     2026-12-20T16:00:01.659Z

   Outflō Temporal Coordinate:
     850314935165152660060158983977

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     System UTC observation, millisecond resolution
     Rust Machine — verified source-stamping batch

   OWNERSHIP
   Outflō — Receiving Composition

   ========================================================== */

import { hasReceivingAccess } from "@/runtime/logistics/receiving/access/resolveReceivingAccess";

import { notFound } from "next/navigation";

import { readReceivingPopulation } from "@/runtime/logistics/receiving/read/readReceivingPopulation";

import ReceivingPopulation from "./internal/population/ReceivingPopulation";

export default async function ReceivingComposition() {
    if (!(await hasReceivingAccess())) {
        notFound();
    }

    const population = await readReceivingPopulation();

    return <ReceivingPopulation population={population} />;
}
