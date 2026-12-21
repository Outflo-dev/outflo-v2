/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/internal/instrument/ReceivingInstrumentControls.tsx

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
   Outflō — Receiving Instrument Control Composition

   ========================================================== */

import type { ReceivingRecord } from "@/runtime/logistics/receiving/model/ReceivingPopulation";

import ReceivingResumeControl from "./ReceivingResumeControl";
import ReceivingStopControl from "./ReceivingStopControl";
import ReceivingCloseControl from "./ReceivingCloseControl";

import styles from "./ReceivingInstrumentControls.module.css";

export default function ReceivingInstrumentControls(
    { record }: { record: ReceivingRecord }
) {
    if (record.status === "RECEIVING") {
        return <ReceivingStopControl identity={record.identity} />;
    }

    if (record.status === "CLOSED") return null;

    return (
        <div className={styles.controls}>
            <ReceivingResumeControl
                identity={record.identity}
                ready={record.status === "READY"}
            />

            {record.status === "STOPPED" && (
                <ReceivingCloseControl identity={record.identity} />
            )}
        </div>
    );
}
