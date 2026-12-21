/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/app/(logistics)/receiving/inference/page.tsx
   Scope: Enter Receiving inference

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
   Outflō — Receiving Inference Route

   ========================================================== */

import ReceivingInferenceComposition from "@/compositions/logistics/receiving/inference/ReceivingInferenceComposition";

export const dynamic = "force-dynamic";
export const runtime = "nodejs";

export default function Page() {
    return <ReceivingInferenceComposition />;
}
