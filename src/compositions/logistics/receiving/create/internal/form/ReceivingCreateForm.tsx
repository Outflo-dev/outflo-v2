/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/create/internal/form/ReceivingCreateForm.tsx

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
   Outflō — Receiving Creation Form

   ========================================================== */

"use client";

import { useActionState } from "react";
import { createReceivingAction } from "../../actions/createReceivingAction";
import controls from "../../../internal/controls/ReceivingPrimaryControl.module.css";
import styles from "./ReceivingCreateForm.module.css";

export default function ReceivingCreateForm() {
    const [error, action, pending] =
        useActionState(createReceivingAction, null);

    return (
        <form action={action} className={styles.form}>
            <div className={styles.fields}>
                <label htmlFor="receiving-asn">ASN</label>
                <input
                    id="receiving-asn"
                    name="asn"
                    inputMode="numeric"
                    type="text"
                    pattern="[0-9]{6}"
                    maxLength={6}
                    required
                    placeholder="000000"
                    autoComplete="off"
                    spellCheck={false}
                    disabled={pending}
                />

                <label htmlFor="receiving-reference">Truck number</label>
                <input
                    id="receiving-reference"
                    name="reference"
                    type="text"
                    pattern="[0-9]{3}-[0-9]{2}"
                    maxLength={6}
                    required
                    placeholder="110-01"
                    autoComplete="off"
                    spellCheck={false}
                    disabled={pending}
                />

                <p className={styles.note}>
                    ASN is discarded after entry.
                </p>
            </div>

            <div className={controls.footer}>
                {error && (
                    <p role="alert" className={controls.feedback}>{error}</p>
                )}

                <button
                    className={controls.control}
                    type="submit"
                    disabled={pending || error !== null}
                >
                    {pending ? "Creating…" : "Create truck"}
                </button>
            </div>
        </form>
    );
}
