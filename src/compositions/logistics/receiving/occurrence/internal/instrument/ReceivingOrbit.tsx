/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/internal/instrument/ReceivingOrbit.tsx
   Scope: Compose the Receiving instrument orbit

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
   Outflō — Receiving Orbit

   ========================================================== */

import type { ReactNode } from "react";

import styles from "./ReceivingOrbit.module.css";

type Props = {
    children: ReactNode;
    label: string;
    compact?: boolean;
};

export default function ReceivingOrbit({
    children,
    label,
    compact = false,
}: Props) {
    return (
        <div
            className={[
                styles.orbit,
                compact ? styles.compact : "",
            ].filter(Boolean).join(" ")}
        >
            <div className={styles.value}>
                {children}
            </div>

            <span className={styles.label}>
                {label}
            </span>
        </div>
    );
}
