/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/ReceivingOccurrenceComposition.tsx
   Scope: Compose an open instrument or completed receipt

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
   Outflō — Receiving Occurrence Composition

   ========================================================== */

import { hasReceivingAccess } from "@/runtime/logistics/receiving/access/resolveReceivingAccess";

import { notFound } from "next/navigation";

import { readReceivingOccurrence } from "@/runtime/logistics/receiving/read/readReceivingOccurrence";

import ReceivingHeader from "../internal/header/ReceivingHeader";
import ReceivingInstrument from "./internal/instrument/ReceivingInstrument";
import ReceivingReceipt from "./internal/receipt/ReceivingReceipt";

import surface from "../ReceivingSurface.module.css";

type Props = {
    identity: string;
};

export default async function ReceivingOccurrenceComposition({
    identity,
}: Props) {
    if (!(await hasReceivingAccess())) {
        notFound();
    }

    const record = await readReceivingOccurrence(identity);

    if (!record) {
        notFound();
    }

    const open = record.status === "OPEN";

    return (
        <section className={surface.surface}>
            <ReceivingHeader
                title={open ? `Truck #${record.identity}` : "Receipt"}
                subtitle={open ? null : `Truck #${record.identity}`}
                backHref="/receiving"
                backLabel="Back to Receiving"
            />

            {open
                ? <ReceivingInstrument key={record.identity} record={record} />
                : <ReceivingReceipt record={record} />
            }
        </section>
    );
}
