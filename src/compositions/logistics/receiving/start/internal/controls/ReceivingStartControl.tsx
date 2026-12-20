/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/start/internal/controls/ReceivingStartControl.tsx
   Scope: Present explicit Start participation control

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
   Outflō — Receiving Start Control

   ========================================================== */

"use client";

import { useActionState } from "react";

import { startReceivingAction } from "../../actions/startReceivingAction";

import styles from "./ReceivingStartControl.module.css";

export default function ReceivingStartControl() {
    const [error, action, pending] = useActionState(
        startReceivingAction,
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
                {pending ? "Starting…" : "Start"}
            </button>
        </form>
    );
}
