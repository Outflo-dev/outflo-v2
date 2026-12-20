/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/internal/instrument/ReceivingStopControl.tsx
   Scope: Present explicit Stop participation control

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
   Outflō — Receiving Stop Control

   ========================================================== */

"use client";

import { useActionState } from "react";

import { stopReceivingAction } from "../../actions/stopReceivingAction";

import styles from "./ReceivingStopControl.module.css";

type Props = {
    identity: string;
};

export default function ReceivingStopControl({
    identity,
}: Props) {
    const [error, action, pending] = useActionState(
        stopReceivingAction.bind(null, identity),
        null,
    );

    return (
        <form action={action} className={styles.footer}>
            {error && (
                <p role="alert" className={styles.feedback}>
                    {error}
                </p>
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
