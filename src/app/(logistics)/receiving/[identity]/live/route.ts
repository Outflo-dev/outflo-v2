/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/app/(logistics)/receiving/[identity]/live/route.ts
   Scope: Transport verified transient instrument readings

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
   Outflō — Receiving Live Route

   ========================================================== */

import { hasReceivingAccess } from "@/runtime/logistics/receiving/access/resolveReceivingAccess";

import { NextResponse } from "next/server";

import { readReceivingInstrument } from "@/runtime/logistics/receiving/read/readReceivingInstrument";

export const runtime = "nodejs";
export const dynamic = "force-dynamic";

type Context = {
    params: Promise<{ identity: string }>;
};

export async function GET(
    _request: Request,
    { params }: Context,
) {
    const headers = {
        "Cache-Control": "private, no-store",
    };

    if (!(await hasReceivingAccess())) {
        return new NextResponse(null, {
            status: 404,
            headers,
        });
    }

    try {
        const { identity } = await params;
        const reading = await readReceivingInstrument(identity);

        return NextResponse.json(reading, { headers });
    } catch {
        return NextResponse.json(
            { error: "Receiving instrument unavailable." },
            { status: 503, headers },
        );
    }
}
