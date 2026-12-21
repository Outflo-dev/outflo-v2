/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/internal/day/ReceivingDay.tsx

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
   Outflō — Receiving Civil Day Composition

   ========================================================== */

import type { ReceivingRecord } from "@/runtime/logistics/receiving/model/ReceivingPopulation";

import ReceivingTile from "../tile/ReceivingTile";
import styles from "./ReceivingDay.module.css";

export default function ReceivingDay(
    { day, records, today }: {
        day: string;
        records: ReceivingRecord[];
        today: string;
    }
) {
    return (
        <section className={styles.day}>
            <h2>{day === today ? "Closed today" : day}</h2>

            {records.map(record => (
                <ReceivingTile key={record.identity} record={record} />
            ))}
        </section>
    );
}
