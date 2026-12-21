/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/inference/ReceivingInferenceComposition.tsx
   Scope: Compose the Receiving inference surface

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
   Outflō — Receiving Inference Composition

   ========================================================== */

import { notFound } from "next/navigation";
import { hasReceivingAccess } from "@/runtime/logistics/receiving/access/resolveReceivingAccess";

import ReceivingHeader from "../internal/header/ReceivingHeader";
import ReceivingNavigation from "../internal/navigation/ReceivingNavigation";
import ReceivingInferenceForm from "./internal/form/ReceivingInferenceForm";

import surface from "../ReceivingSurface.module.css";

export default async function ReceivingInferenceComposition() {
    if (!(await hasReceivingAccess())) notFound();

    return (
        <section className={surface.surface}>
            <ReceivingHeader
                title="Inference"
                subtitle="Receiving"
                backHref="/receiving"
                backLabel="Back to Receiving"
            />

            <ReceivingNavigation current="inference" />
            <ReceivingInferenceForm />
        </section>
    );
}
