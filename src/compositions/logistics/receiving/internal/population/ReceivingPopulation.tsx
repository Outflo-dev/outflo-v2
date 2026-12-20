/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/internal/population/ReceivingPopulation.tsx
   Scope: Compose Receiving population and Start entry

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
   Outflō — Receiving Population Surface

   ========================================================== */

import Link from "next/link";

import type { ReceivingPopulationModel } from "@/runtime/logistics/receiving/model/ReceivingPopulation";

import ReceivingHeader from "../header/ReceivingHeader";
import ReceivingSummary from "../summary/ReceivingSummary";
import ReceivingTile from "../tile/ReceivingTile";

import surface from "../../ReceivingSurface.module.css";
import controls from "../../start/internal/controls/ReceivingStartControl.module.css";
import styles from "./ReceivingPopulation.module.css";

type Props = {
    population: ReceivingPopulationModel;
};

export default function ReceivingPopulation({
    population,
}: Props) {
    return (
        <section className={surface.surface}>
            <ReceivingHeader />

            <ReceivingSummary
                total={population.total}
                open={population.open}
                completed={population.completed}
            />

            <section
                className={styles.records}
                aria-label="Receiving records"
            >
                {population.records.length === 0 && (
                    <p className={styles.empty}>
                        No receiving records yet.
                    </p>
                )}

                {[...population.records].reverse().map(record => (
                    <ReceivingTile
                        key={record.identity}
                        record={record}
                    />
                ))}
            </section>

            <nav className={controls.footer}>
                <Link
                    href="/receiving/new"
                    className={controls.control}
                >
                    + New truck
                </Link>
            </nav>
        </section>
    );
}
