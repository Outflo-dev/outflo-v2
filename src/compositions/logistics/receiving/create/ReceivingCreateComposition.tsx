/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/create/ReceivingCreateComposition.tsx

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
   Outflō — Receiving Creation Composition

   ========================================================== */

import { notFound } from "next/navigation";
import { hasReceivingAccess } from "@/runtime/logistics/receiving/access/resolveReceivingAccess";

import ReceivingHeader from "../internal/header/ReceivingHeader";
import ReceivingCreateForm from "./internal/form/ReceivingCreateForm";
import surface from "../ReceivingSurface.module.css";

export default async function ReceivingCreateComposition() {
    if (!(await hasReceivingAccess())) notFound();

    return (
        <section className={surface.surface}>
            <ReceivingHeader
                title="New truck"
                subtitle={null}
                backHref="/receiving"
                backLabel="Back to Receiving"
            />
            <ReceivingCreateForm />
        </section>
    );
}
