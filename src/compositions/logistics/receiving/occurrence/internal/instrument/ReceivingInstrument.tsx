/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/internal/instrument/ReceivingInstrument.tsx

   PROVENANCE
   Stamped UTC:
     2026-12-21T00:38:22.143Z

   Outflō Temporal Coordinate:
     850327085648193823226012882496

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Instrument Presentation

   ========================================================== */

"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";

import type { ReceivingRecord } from "@/runtime/logistics/receiving/model/ReceivingPopulation";
import { receivingStatusLabel } from "@/runtime/logistics/receiving/model/ReceivingPopulation";
import type { ReceivingInstrumentModel } from "@/runtime/logistics/receiving/read/readReceivingInstrument";

import ReceivingTruckIcon from "../../../internal/tile/ReceivingTruckIcon";
import ReceivingOrbit from "./ReceivingOrbit";
import ReceivingInstrumentControls from "./ReceivingInstrumentControls";

import styles from "./ReceivingInstrument.module.css";

export default function ReceivingInstrument(
    { record }: { record: ReceivingRecord }
) {
    const router = useRouter();

    const [reading, setReading] =
        useState<ReceivingInstrumentModel | null>(null);

    const [unavailable, setUnavailable] = useState(false);

    useEffect(() => {
        if (record.status !== "RECEIVING") return;

        const controller = new AbortController();
        let timer: ReturnType<typeof setTimeout> | undefined;
        let changed = false;

        async function observe() {
            try {
                const response = await fetch(
                    `/receiving/${record.identity}/live`,
                    {
                        cache: "no-store",
                        signal: controller.signal,
                    },
                );

                if (!response.ok) {
                    throw new Error("Instrument unavailable");
                }

                const next: ReceivingInstrumentModel =
                    await response.json();

                if (controller.signal.aborted) return;

                if (
                    next.identity !== record.identity ||
                    next.verification !== "Match"
                ) {
                    throw new Error("Invalid reading");
                }

                setReading(next);
                setUnavailable(false);

                if (next.status !== record.status) {
                    changed = true;
                    router.refresh();
                }
            } catch {
                if (!controller.signal.aborted) {
                    setUnavailable(true);
                }
            } finally {
                if (!controller.signal.aborted && !changed) {
                    timer = setTimeout(observe, 1000);
                }
            }
        }

        void observe();

        return () => {
            controller.abort();

            if (timer !== undefined) {
                clearTimeout(timer);
            }
        };
    }, [record.identity, record.status, router]);

    const status = reading?.status ?? record.status;
    const changed = status !== record.status;

    return (
        <>
            <p className={styles.status}>
                {status === "STOPPED"
                    ? "Stopped · truck open"
                    : status === "RECEIVING"
                        ? "● Receiving"
                        : receivingStatusLabel(status)}
            </p>

            <div className={styles.instrument}>
                <ReceivingOrbit
                    label={status === "READY" ? "Ready" : "Active time"}
                >
                    {status === "READY"
                        ? <ReceivingTruckIcon size={76} />
                        : reading?.elapsed ?? record.elapsed}
                </ReceivingOrbit>

                <p className={styles.started}>
                    {status === "READY"
                        ? "Ready to receive"
                        : status === "STOPPED"
                            ? "Ready to resume"
                            : record.firstStart
                                ? `Started ${record.firstStart}`
                                : null}
                </p>

                {unavailable && (
                    <p className={styles.feedback} role="status">
                        Live read unavailable. Last verified reading shown.
                    </p>
                )}

                {changed && (
                    <p className={styles.feedback} role="status">
                        Recovering updated record…
                    </p>
                )}
            </div>

            {!changed && <ReceivingInstrumentControls record={record} />}
        </>
    );
}
