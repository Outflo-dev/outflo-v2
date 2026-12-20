/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/internal/receipt/ReceivingReceipt.tsx
   Scope: Present the verified completed occurrence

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
   Outflō — Receiving Receipt

   ========================================================== */

import type { ReceivingRecord } from "@/runtime/logistics/receiving/model/ReceivingPopulation";

import ReceivingOrbit from "../instrument/ReceivingOrbit";

import styles from "./ReceivingReceipt.module.css";

type Props = {
    record: ReceivingRecord;
};

export default function ReceivingReceipt({
    record,
}: Props) {
    return (
        <article className={styles.receipt}>
            <p className={styles.verified}>✓ Verified</p>

            <ReceivingOrbit label="Elapsed" compact>
                {record.elapsed}
            </ReceivingOrbit>

            <dl className={styles.evidence}>
                <div className={styles.row}>
                    <dt>Start</dt>
                    <dd>{record.start}</dd>
                </div>

                <div className={styles.row}>
                    <dt>Stop</dt>
                    <dd>{record.stop}</dd>
                </div>
            </dl>

            <div className={styles.evidence}>
                <p className={styles.label}>Elapsed Outflōseconds</p>

                <p className={styles.coordinate}>
                    {record.elapsedOutfloseconds}
                </p>

                <dl className={styles.identities}>
                    <div className={styles.row}>
                        <dt>Start emission</dt>
                        <dd>{record.identity}</dd>
                    </div>

                    <div className={styles.row}>
                        <dt>Stop emission</dt>
                        <dd>{record.stopIdentity}</dd>
                    </div>
                </dl>

                <details className={styles.details}>
                    <summary>Temporal coordinates</summary>

                    <p className={styles.label}>Start</p>
                    <p className={styles.coordinate}>
                        {record.startCoordinate}
                    </p>

                    <p className={styles.label}>Stop</p>
                    <p className={styles.coordinate}>
                        {record.stopCoordinate}
                    </p>

                    <p className={styles.label}>
                        Source observation resolution: milliseconds
                    </p>
                </details>
            </div>
        </article>
    );
}
