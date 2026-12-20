/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/internal/summary/ReceivingSummary.tsx
   Scope: Present derived population quantities

   PROVENANCE

   Stamped UTC:
     2026-12-20T16:00:01.659Z

   Outflō Temporal Coordinate:
     850314935165152660060158983977

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     System UTC observation, millisecond resolution
     Rust Machine — verified source-stamping batch

   OWNERSHIP
   Outflō — Receiving Summary

   ========================================================== */

import styles from "./ReceivingSummary.module.css";

type Props = {
    total: number;
    open: number;
    completed: number;
};

export default function ReceivingSummary({
    total,
    open,
    completed,
}: Props) {
    return (
        <dl className={styles.summary}>
            <div>
                <dt>Total</dt>
                <dd>{total}</dd>
            </div>

            <div>
                <dt>Open</dt>
                <dd>{open}</dd>
            </div>

            <div>
                <dt>Completed</dt>
                <dd>{completed}</dd>
            </div>
        </dl>
    );
}
