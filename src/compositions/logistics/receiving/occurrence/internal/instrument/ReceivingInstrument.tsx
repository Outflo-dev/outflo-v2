/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/occurrence/internal/instrument/ReceivingInstrument.tsx
   Scope: Present verified transient Machine observations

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
   Outflō — Receiving Instrument Presentation

   ========================================================== */

"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";

import type { ReceivingRecord } from "@/runtime/logistics/receiving/model/ReceivingPopulation";
import type { ReceivingInstrumentModel } from "@/runtime/logistics/receiving/read/readReceivingInstrument";

import ReceivingOrbit from "./ReceivingOrbit";
import ReceivingStopControl from "./ReceivingStopControl";

import styles from "./ReceivingInstrument.module.css";

type Props = {
    record: ReceivingRecord;
};

export default function ReceivingInstrument({
    record,
}: Props) {
    const router = useRouter();

    const [reading, setReading] =
        useState<ReceivingInstrumentModel | null>(null);

    const [unavailable, setUnavailable] = useState(false);

    useEffect(() => {
        const controller = new AbortController();
        let timer: ReturnType<typeof setTimeout> | undefined;
        let completed = false;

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
                    throw new Error("Instrument unavailable.");
                }

                const next: ReceivingInstrumentModel =
                    await response.json();

                if (controller.signal.aborted) return;

                if (
                    next.identity !== record.identity ||
                    next.verification !== "Match"
                ) {
                    throw new Error("Invalid instrument reading.");
                }

                setReading(next);
                setUnavailable(false);

                if (next.status === "COMPLETED") {
                    completed = true;
                    router.refresh();
                }
            } catch {
                if (!controller.signal.aborted) {
                    setUnavailable(true);
                }
            } finally {
                if (!controller.signal.aborted && !completed) {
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
    }, [record.identity, router]);

    const completed = reading?.status === "COMPLETED";

    return (
        <>
            <p className={styles.status}>
                {completed ? "✓ Completed" : "● Receiving"}
            </p>

            <div className={styles.instrument}>
                <ReceivingOrbit label="Elapsed">
                    {reading?.elapsed ?? "—"}
                </ReceivingOrbit>

                <p className={styles.started}>
                    Started {record.start}
                </p>

                {unavailable && (
                    <p className={styles.feedback} role="status">
                        {reading
                            ? "Live read unavailable. Last verified reading shown."
                            : "Live read unavailable."}
                    </p>
                )}

                {completed && (
                    <p className={styles.feedback} role="status">
                        Recovering receipt…
                    </p>
                )}
            </div>

            {!completed && (
                <ReceivingStopControl identity={record.identity} />
            )}
        </>
    );
}
