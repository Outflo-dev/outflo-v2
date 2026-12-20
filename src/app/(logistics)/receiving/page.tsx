/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/app/(logistics)/receiving/page.tsx
   Scope: Receiving route entry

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
   Outflō — Receiving Route

   ========================================================== */

import ReceivingComposition from "@/compositions/logistics/receiving/ReceivingComposition";

export const dynamic = "force-dynamic";
export const runtime = "nodejs";

export default function ReceivingPage() {
    return <ReceivingComposition />;
}
