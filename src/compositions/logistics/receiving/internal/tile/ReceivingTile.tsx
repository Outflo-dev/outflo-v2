/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/internal/tile/ReceivingTile.tsx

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
   Outflō — Receiving Tile

   ========================================================== */

import Link from "next/link";

import type { ReceivingRecord } from "@/runtime/logistics/receiving/model/ReceivingPopulation";
import { receivingStatusLabel } from "@/runtime/logistics/receiving/model/ReceivingPopulation";

import ReceivingTruckIcon from "./ReceivingTruckIcon";
import styles from "./ReceivingTile.module.css";

export default function ReceivingTile(
    { record }: { record: ReceivingRecord }
) {
    return (
        <Link className={styles.tile} href={`/receiving/${record.identity}`}>
            <div className={styles.icon} aria-hidden="true">
                <ReceivingTruckIcon size={36} />
            </div>

            <div className={styles.content}>
                <div className={styles.heading}>
                    <h2>{record.title}</h2>

                    <span className={styles.status}>
                        {record.status === "CLOSED"
                            ? "✓ "
                            : record.status === "RECEIVING" ? "● " : ""}
                        {receivingStatusLabel(record.status)}
                    </span>
                </div>

                <p className={styles.start}>
                    {record.closed ?? record.firstStart ?? record.created}
                </p>

                <div className={styles.elapsed}>{record.clock}</div>

                {record.receiptIdentity && (
                    <p className={styles.start}>
                        Receipt No. {record.receiptIdentity}
                    </p>
                )}
            </div>
        </Link>
    );
}
