/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/start/internal/ready/ReceivingReady.tsx
   Scope: Present the instrument before participation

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
   Outflō — Receiving Ready

   ========================================================== */

import ReceivingTruckIcon from "../../../internal/tile/ReceivingTruckIcon";
import ReceivingOrbit from "../../../occurrence/internal/instrument/ReceivingOrbit";

import styles from "./ReceivingReady.module.css";

export default function ReceivingReady() {
    return (
        <div className={styles.ready}>
            <ReceivingOrbit label="Ready">
                <ReceivingTruckIcon size={76} />
            </ReceivingOrbit>
        </div>
    );
}
