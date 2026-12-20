/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/internal/header/ReceivingHeader.tsx
   Scope: Receiving surface identity and navigation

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
   Outflō — Receiving Header

   ========================================================== */

import BackNavigationAction from "@/components/system/primitives/actions/navigation/BackNavigationAction";

import styles from "./ReceivingHeader.module.css";

type Props = {
    title?: string;
    subtitle?: string | null;
    backHref?: string;
    backLabel?: string;
};

export default function ReceivingHeader({
    title = "Receiving",
    subtitle = "All records",
    backHref = "/home",
    backLabel = "Back to Home",
}: Props) {
    return (
        <header className={styles.header}>
            <nav className={styles.back}>
                <BackNavigationAction
                    href={backHref}
                    label={backLabel}
                />
            </nav>

            <h1>{title}</h1>

            {subtitle !== null && <p>{subtitle}</p>}
        </header>
    );
}
