/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/derivations/ReceivingDerivationsComposition.tsx
   Scope: Compose the Receiving derivation experience

   PROVENANCE
   Stamped UTC:
     2026-12-21T00:48:18.328Z

   Outflō Temporal Coordinate:
     850327318568547470965451104953

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Derivations Composition

   ========================================================== */

import { notFound } from "next/navigation";

import { hasReceivingAccess } from "@/runtime/logistics/receiving/access/resolveReceivingAccess";
import { readReceivingDerivations } from "@/runtime/logistics/receiving/read/readReceivingDerivations";

import ReceivingHeader from "../internal/header/ReceivingHeader";
import ReceivingNavigation from "../internal/navigation/ReceivingNavigation";
import ReceivingDerivationSummary from "./internal/summary/ReceivingDerivationSummary";
import ReceivingHourlyVolume from "./internal/volume/ReceivingHourlyVolume";

import surface from "../ReceivingSurface.module.css";
import styles from "./ReceivingDerivationsComposition.module.css";

export default async function ReceivingDerivationsComposition() {
    if (!(await hasReceivingAccess())) notFound();

    const data = await readReceivingDerivations();
    const today = data.days.find(day => day.day === data.today);

    if (!today) throw new Error("Today's derivation is missing.");

    return (
        <section className={surface.surface}>
            <ReceivingHeader
                title="Derivations"
                subtitle={data.today}
                backHref="/receiving"
                backLabel="Back to Receiving"
            />

            <ReceivingNavigation current="derivations" />

            <div className={styles.content}>
                <p className={styles.status}>
                    {data.receiving} receiving · {data.stopped} stopped · {data.ready} ready
                </p>

                <h2>Today</h2>

                <ReceivingDerivationSummary
                    closed={today.closed}
                    started={today.started}
                    spacing={today.averageStartSpacing}
                />

                <ReceivingHourlyVolume hours={today.startHours} />

                <h2>All time</h2>

                <ReceivingDerivationSummary closed={data.allTime} />

                {data.days.filter(d => d.day !== data.today).map(day => (
                    <details className={styles.day} key={day.day}>
                        <summary>
                            {day.day} · {day.closed.closed} closed
                        </summary>

                        <ReceivingDerivationSummary
                            closed={day.closed}
                            started={day.started}
                            spacing={day.averageStartSpacing}
                        />

                        <ReceivingHourlyVolume hours={day.startHours} />
                    </details>
                ))}

                <p className={styles.note}>
                    Completed-truck durations are grouped by closure day.
                    Hourly volume and start spacing use first receiving
                    starts. Start spacing is not dock idle time.
                </p>

                <p className={styles.note}>
                    Verified · {data.asOf}
                </p>
            </div>
        </section>
    );
}
