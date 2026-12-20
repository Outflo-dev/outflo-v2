/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/internal/tile/ReceivingTile.tsx
   Scope: Present and navigate to one Receiving occurrence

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
   Outflō — Receiving Tile

   ========================================================== */

import Link from "next/link";

import type { ReceivingRecord } from "@/runtime/logistics/receiving/model/ReceivingPopulation";

import ReceivingTruckIcon from "./ReceivingTruckIcon";
import styles from "./ReceivingTile.module.css";

type Props = {
    record: ReceivingRecord;
};

export default function ReceivingTile({ record }: Props) {
    const open = record.status === "OPEN";

    return (
        <Link
            href={`/receiving/${record.identity}`}
            className={styles.tile}
        >
            <div className={styles.icon}>
                <ReceivingTruckIcon />
            </div>

            <div className={styles.content}>
                <div className={styles.heading}>
                    <h2>Truck #{record.identity}</h2>

                    <span className={styles.status}>
                        {open ? "○ Open" : "✓ Completed"}
                    </span>
                </div>

                <p className={styles.start}>{record.start}</p>

                {record.elapsed !== null && (
                    <div className={styles.elapsed}>
                        {record.elapsed}
                    </div>
                )}
            </div>
        </Link>
    );
}
