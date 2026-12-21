/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/internal/instrument/ReceivingResumeControl.tsx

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
   Outflō — Receiving Start and Resume Control

   ========================================================== */

"use client";

import { useActionState } from "react";
import { startReceivingAction } from "../../actions/startReceivingAction";
import controls from "../../../internal/controls/ReceivingPrimaryControl.module.css";

export default function ReceivingResumeControl(
    { identity, ready }: { identity: string; ready: boolean }
) {
    const [error, action, pending] = useActionState(
        startReceivingAction.bind(null, identity),
        null,
    );

    return (
        <form action={action}>
            {error && (
                <p className={controls.feedback} role="alert">{error}</p>
            )}
            <button
                className={controls.control}
                type="submit"
                disabled={pending || error !== null}
            >
                {pending ? "Starting…" : ready ? "Start" : "Resume"}
            </button>
        </form>
    );
}
