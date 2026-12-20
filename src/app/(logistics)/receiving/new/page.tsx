/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/app/(logistics)/receiving/new/page.tsx
   Scope: Receiving Start route entry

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
   Outflō — Receiving Start Route

   ========================================================== */

import ReceivingStartComposition from "@/compositions/logistics/receiving/start/ReceivingStartComposition";

export const dynamic = "force-dynamic";
export const runtime = "nodejs";

export default function ReceivingStartPage() {
    return <ReceivingStartComposition />;
}
