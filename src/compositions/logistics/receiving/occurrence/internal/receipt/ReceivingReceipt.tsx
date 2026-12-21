/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/internal/receipt/ReceivingReceipt.tsx

   PROVENANCE
   Stamped UTC:
     2026-12-21T00:38:22.143Z

   Outflō Temporal Coordinate:
     850327085648193823226012882496

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Final Receipt

   ========================================================== */

import Link from "next/link";

import type { ReceivingRecord } from "@/runtime/logistics/receiving/model/ReceivingPopulation";

import ReceivingOrbit from "../instrument/ReceivingOrbit";
import controls from "../../../internal/controls/ReceivingPrimaryControl.module.css";
import styles from "./ReceivingReceipt.module.css";

export default function ReceivingReceipt(
    { record }: { record: ReceivingRecord }
) {
    return (
        <article className={styles.receipt}>
            <p className={styles.verified}>
                {record.legacy
                    ? "Historical record · Verified"
                    : "✓ Closed · Verified"}
            </p>

            {record.receiptIdentity && (
                <p className={styles.label}>
                    Receipt No. {record.receiptIdentity}
                </p>
            )}

            <ReceivingOrbit label="Active time" compact>
                {record.elapsed}
            </ReceivingOrbit>

            <dl className={styles.evidence}>
                <div className={styles.row}>
                    <dt>First start</dt>
                    <dd>{record.firstStart}</dd>
                </div>
                <div className={styles.row}>
                    <dt>Closed</dt>
                    <dd>{record.closed}</dd>
                </div>
            </dl>

            <section className={styles.evidence}>
                <p className={styles.label}>Receiving intervals</p>

                {record.intervals.map(session => (
                    <dl key={session.startIdentity} className={styles.identities}>
                        <div className={styles.row}>
                            <dt>Start</dt>
                            <dd>{session.start}</dd>
                        </div>
                        <div className={styles.row}>
                            <dt>Stop</dt>
                            <dd>{session.stop}</dd>
                        </div>
                        <div className={styles.row}>
                            <dt>Active time</dt>
                            <dd>{session.elapsed}</dd>
                        </div>
                    </dl>
                ))}
            </section>

            <details className={styles.evidence}>
                <summary>Machine records</summary>

                <p className={styles.label}>Occurrence identity</p>
                <p className={styles.coordinate}>{record.identity}</p>

                <p className={styles.label}>Admission identities</p>
                <p className={styles.coordinate}>
                    {record.eventIdentities.join(", ")}
                </p>

                <p className={styles.label}>Elapsed Outflōseconds</p>
                <p className={styles.coordinate}>
                    {record.elapsedOutfloseconds}
                </p>

                <p className={styles.label}>Created coordinate</p>
                <p className={styles.coordinate}>{record.createdCoordinate}</p>

                <p className={styles.label}>Closed coordinate</p>
                <p className={styles.coordinate}>{record.closedCoordinate}</p>

                {record.intervals.map(session => (
                    <div key={session.startIdentity}>
                        <p className={styles.label}>
                            Start admission {session.startIdentity}
                        </p>
                        <p className={styles.coordinate}>
                            {session.startCoordinate}
                        </p>
                        <p className={styles.label}>
                            Stop admission {session.stopIdentity}
                        </p>
                        <p className={styles.coordinate}>
                            {session.stopCoordinate}
                        </p>
                        <p className={styles.label}>Interval Outflōseconds</p>
                        <p className={styles.coordinate}>
                            {session.elapsedOutfloseconds}
                        </p>
                    </div>
                ))}

                <p className={styles.label}>
                    Source observation resolution: milliseconds
                </p>
            </details>

            <Link href="/receiving" className={controls.control}>
                Done
            </Link>
        </article>
    );
}
