/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/start/ReceivingStartComposition.tsx
   Scope: Compose the authorized Ready surface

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
   Outflō — Receiving Start Composition

   ========================================================== */

import { notFound } from "next/navigation";

import { resolveReceivingAccess } from "@/runtime/logistics/receiving/access/resolveReceivingAccess";

import ReceivingHeader from "../internal/header/ReceivingHeader";
import ReceivingReady from "./internal/ready/ReceivingReady";
import ReceivingStartControl from "./internal/controls/ReceivingStartControl";

import surface from "../ReceivingSurface.module.css";

export default async function ReceivingStartComposition() {
    if (process.env.NODE_ENV !== "development") {
        notFound();
    }

    await resolveReceivingAccess();

    return (
        <section className={surface.surface}>
            <ReceivingHeader
                title="New truck"
                subtitle={null}
                backHref="/receiving"
                backLabel="Back to Receiving"
            />

            <ReceivingReady />
            <ReceivingStartControl />
        </section>
    );
}
