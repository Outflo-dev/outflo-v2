/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/ReceivingOccurrenceComposition.tsx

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
   Outflō — Receiving Occurrence Composition

   ========================================================== */

import { notFound } from "next/navigation";
import { hasReceivingAccess } from "@/runtime/logistics/receiving/access/resolveReceivingAccess";
import { readReceivingOccurrence } from "@/runtime/logistics/receiving/read/readReceivingOccurrence";

import ReceivingHeader from "../internal/header/ReceivingHeader";
import ReceivingInstrument from "./internal/instrument/ReceivingInstrument";
import ReceivingReceipt from "./internal/receipt/ReceivingReceipt";

import surface from "../ReceivingSurface.module.css";

export default async function ReceivingOccurrenceComposition(
    { identity }: { identity: string }
) {
    if (!(await hasReceivingAccess())) notFound();

    const record = await readReceivingOccurrence(identity);
    if (!record) notFound();

    const closed = record.status === "CLOSED";

    return (
        <section className={surface.surface}>
            <ReceivingHeader
                title={closed ? "Receipt" : record.title}
                subtitle={closed ? record.title : null}
                backHref="/receiving"
                backLabel="Back to Receiving"
            />

            {closed
                ? <ReceivingReceipt record={record} />
                : <ReceivingInstrument
                    key={`${record.identity}:${record.status}:${record.eventIdentities.length}`}
                    record={record}
                />}
        </section>
    );
}
