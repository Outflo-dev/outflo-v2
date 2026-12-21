/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/app/(logistics)/receiving/new/page.tsx

   PROVENANCE
   Stamped UTC:
     2026-12-21T00:10:25.358Z

   Outflō Temporal Coordinate:
     850326430553961007531599370178

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Creation Route

   ========================================================== */

import ReceivingCreateComposition from "@/compositions/logistics/receiving/create/ReceivingCreateComposition";

export const dynamic = "force-dynamic";
export const runtime = "nodejs";

export default function ReceivingNewPage() {
    return <ReceivingCreateComposition />;
}
