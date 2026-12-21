/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/internal/summary/ReceivingSummary.tsx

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
   Outflō — Receiving Summary

   ========================================================== */

import styles from "./ReceivingSummary.module.css";

export default function ReceivingSummary(
    { open, completed }: { open: number; completed: number }
) {
    return (
        <dl className={styles.summary}>
            <div>
                <dt>Open</dt>
                <dd>{open}</dd>
            </div>
            <div>
                <dt>Closed today</dt>
                <dd>{completed}</dd>
            </div>
        </dl>
    );
}
