/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/derivations/internal/summary/ReceivingDerivationSummary.tsx
   Scope: Present canonical population quantities

   PROVENANCE
   Stamped UTC:
     2026-12-21T00:48:18.328Z

   Outflō Temporal Coordinate:
     850327318568547470965451104953

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Derivation Summary

   ========================================================== */

import type {
    ClosedDerivations,
    TemporalValue,
} from "@/runtime/logistics/receiving/model/ReceivingDerivations";

import styles from "./ReceivingDerivationSummary.module.css";

type Props = {
    closed: ClosedDerivations;
    started?: number;
    spacing?: TemporalValue | null;
};

function Metric(
    { label, value }: {
        label: string;
        value: TemporalValue | null;
    }
) {
    return (
        <div className={styles.metric}>
            <dt>{label}</dt>
            <dd>{value?.elapsed ?? "—"}</dd>
            {value && (
                <details className={styles.exact}>
                    <summary>Outflōseconds</summary>
                    <span>{value.outfloseconds}</span>
                </details>
            )}
        </div>
    );
}

export default function ReceivingDerivationSummary({
    closed,
    started,
    spacing,
}: Props) {
    return (
        <section className={styles.card}>
            <div className={styles.counts}>
                {started !== undefined && (
                    <div>
                        <strong>{started}</strong>
                        <span>Started</span>
                    </div>
                )}
                <div>
                    <strong>{closed.closed}</strong>
                    <span>Closed</span>
                </div>
                <div>
                    <strong>{closed.sessions}</strong>
                    <span>Sessions</span>
                </div>
            </div>

            <dl className={styles.metrics}>
                <Metric label="Active receiving" value={closed.active} />
                <Metric label="Average per truck" value={closed.averageActive} />
                <Metric label="Shortest" value={closed.shortestActive} />
                <Metric label="Longest" value={closed.longestActive} />
                <Metric label="Paused" value={closed.paused} />
                <Metric label="Awaiting closure" value={closed.awaitingClose} />

                {started !== undefined && (
                    <Metric
                        label="Average between starts"
                        value={spacing ?? null}
                    />
                )}
            </dl>
        </section>
    );
}
