/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/internal/population/ReceivingPopulation.tsx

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
   Outflō — Receiving Population Surface

   ========================================================== */

import Link from "next/link";

import type {
    ReceivingPopulationModel,
    ReceivingRecord,
} from "@/runtime/logistics/receiving/model/ReceivingPopulation";

import ReceivingHeader from "../header/ReceivingHeader";
import ReceivingSummary from "../summary/ReceivingSummary";
import ReceivingTile from "../tile/ReceivingTile";
import ReceivingDay from "../day/ReceivingDay";

import surface from "../../ReceivingSurface.module.css";
import controls from "../controls/ReceivingPrimaryControl.module.css";
import styles from "./ReceivingPopulation.module.css";

export default function ReceivingPopulation(
    { population }: { population: ReceivingPopulationModel }
) {
    const byId = new Map(
        population.records.map(record => [record.identity, record]),
    );

    function selected(identities: string[]): ReceivingRecord[] {
        return identities.map(identity => {
            const record = byId.get(identity);

            if (!record) {
                throw new Error("Population selection mismatch.");
            }

            return record;
        });
    }

    return (
        <section className={surface.surface}>
            <ReceivingHeader title="Receiving" subtitle={population.today} />

            <ReceivingSummary
                open={population.open}
                completed={population.closedToday}
            />

            <section className={styles.records}>
                <h2 className={styles.heading}>Open trucks</h2>

                {population.openRecords.length === 0 && (
                    <p className={styles.empty}>No open trucks.</p>
                )}

                {selected(population.openRecords).map(record => (
                    <ReceivingTile key={record.identity} record={record} />
                ))}

                {population.closedDays.map(day => (
                    <ReceivingDay
                        key={day.day}
                        day={day.day}
                        records={selected(day.identities)}
                        today={population.today}
                    />
                ))}
            </section>

            <nav className={controls.footer}>
                <Link href="/receiving/new" className={controls.control}>
                    + New truck
                </Link>
            </nav>
        </section>
    );
}
