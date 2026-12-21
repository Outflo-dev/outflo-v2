/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/internal/instrument/ReceivingStopControl.tsx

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
   Outflō — Receiving Stop Control

   ========================================================== */

"use client";

import { useActionState } from "react";
import { stopReceivingAction } from "../../actions/stopReceivingAction";
import styles from "./ReceivingStopControl.module.css";

export default function ReceivingStopControl(
    { identity }: { identity: string }
) {
    const [error, action, pending] = useActionState(
        stopReceivingAction.bind(null, identity),
        null,
    );

    return (
        <form action={action} className={styles.footer}>
            {error && (
                <p className={styles.feedback} role="alert">{error}</p>
            )}
            <button
                type="submit"
                className={styles.control}
                disabled={pending || error !== null}
            >
                {pending ? "Stopping…" : "Stop"}
            </button>
        </form>
    );
}
