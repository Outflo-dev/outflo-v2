/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/internal/instrument/ReceivingCloseControl.tsx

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
   Outflō — Receiving Closure Control

   ========================================================== */

"use client";

import { useActionState, useState } from "react";
import { closeReceivingAction } from "../../actions/closeReceivingAction";
import controls from "../../../internal/controls/ReceivingPrimaryControl.module.css";
import styles from "./ReceivingCloseControl.module.css";

export default function ReceivingCloseControl(
    { identity }: { identity: string }
) {
    const [confirming, setConfirming] = useState(false);

    const [error, action, pending] = useActionState(
        closeReceivingAction.bind(null, identity),
        null,
    );

    if (!confirming) {
        return (
            <button
                type="button"
                className={styles.close}
                onClick={() => setConfirming(true)}
            >
                Close truck
            </button>
        );
    }

    return (
        <form action={action} className={styles.panel}>
            <h2>Close truck?</h2>
            <p>This finalizes the receiving record. It cannot be reopened.</p>

            {error && (
                <p className={controls.feedback} role="alert">{error}</p>
            )}

            <div className={styles.actions}>
                <button
                    type="button"
                    className={styles.close}
                    disabled={pending}
                    onClick={() => setConfirming(false)}
                >
                    Cancel
                </button>

                <button
                    className={controls.control}
                    type="submit"
                    disabled={pending || error !== null}
                >
                    {pending ? "Closing…" : "Close truck"}
                </button>
            </div>
        </form>
    );
}
