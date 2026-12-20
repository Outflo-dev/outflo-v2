/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/app/(logistics)/receiving/[identity]/page.tsx
   Scope: Receiving occurrence route entry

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
   Outflō — Receiving Occurrence Route

   ========================================================== */

import ReceivingOccurrenceComposition from "@/compositions/logistics/receiving/occurrence/ReceivingOccurrenceComposition";

type Props = {
    params: Promise<{ identity: string }>;
};

export const dynamic = "force-dynamic";
export const runtime = "nodejs";

export default async function ReceivingOccurrencePage({
    params,
}: Props) {
    const { identity } = await params;

    return <ReceivingOccurrenceComposition identity={identity} />;
}
