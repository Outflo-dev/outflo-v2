/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/derivations/internal/volume/ReceivingHourlyVolume.tsx
   Scope: Present first-start counts by civil hour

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
   Outflō — Receiving Hourly Volume

   ========================================================== */

import styles from "./ReceivingHourlyVolume.module.css";

export default function ReceivingHourlyVolume(
    { hours }: { hours: number[] }
) {
    // Visual scaling only. The counts come from Rust.
    const scale = Math.max(1, ...hours);

    return (
        <section className={styles.card}>
            <h3>Receiving by hour</h3>

            <div className={styles.chart} aria-label="First starts by hour">
                {hours.map((count, hour) => (
                    <div
                        key={hour}
                        className={styles.column}
                        title={`${String(hour).padStart(2, "0")}:00 — ${count}`}
                        aria-label={`${hour}:00, ${count} trucks`}
                    >
                        <span className={styles.value}>
                            {count > 0 ? count : ""}
                        </span>
                        <div className={styles.track}>
                            <div
                                className={styles.bar}
                                style={{ height: `${count / scale * 100}%` }}
                            />
                        </div>
                    </div>
                ))}
            </div>

            <div className={styles.axis} aria-hidden="true">
                <span>00</span>
                <span>06</span>
                <span>12</span>
                <span>18</span>
                <span>23</span>
            </div>
        </section>
    );
}
