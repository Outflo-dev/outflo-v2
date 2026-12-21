/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/inference/createReceivingGround.ts
   Scope: Scope inference to derived receiving facts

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
   Outflō — Receiving Inference Ground

   ========================================================== */

import type {
    ReceivingDerivations,
    ClosedDerivations,
    TemporalValue,
    ReceivingDayDerivations,
} from "../model/ReceivingDerivations";

import type { ReceivingFact } from "../model/ReceivingInference";

export function createReceivingGround(
    data: ReceivingDerivations,
): ReceivingFact[] {
    const facts: ReceivingFact[] = [];

    function fact(id: string, label: string, value: string | number) {
        facts.push({ id, label, value: String(value) });
    }

    function time(
        id: string,
        label: string,
        value: TemporalValue | null,
    ) {
        fact(id, label, value?.elapsed ?? "Insufficient observations");

        if (value) {
            fact(
                `${id}.outfloseconds`,
                `${label} in Outflōseconds`,
                value.outfloseconds,
            );
        }
    }

    function closed(
        id: string,
        label: string,
        values: ClosedDerivations,
    ) {
        fact(`${id}.closed`, `${label}: trucks closed`, values.closed);
        fact(`${id}.sessions`, `${label}: receiving sessions`, values.sessions);

        time(`${id}.active`, `${label}: active time`, values.active);
        time(`${id}.paused`, `${label}: paused time`, values.paused);
        time(`${id}.awaitingClose`, `${label}: awaiting closure`, values.awaitingClose);
        time(`${id}.average`, `${label}: average active time`, values.averageActive);
        time(`${id}.shortest`, `${label}: shortest active time`, values.shortestActive);
        time(`${id}.longest`, `${label}: longest active time`, values.longestActive);
    }

    function daily(id: string, label: string, value: ReceivingDayDerivations) {
        fact(`${id}.date`, `${label}: date`, value.day);
        fact(`${id}.started`, `${label}: trucks started`, value.started);

        closed(id, label, value.closed);

        time(
            `${id}.spacing`,
            `${label}: average time between first starts`,
            value.averageStartSpacing,
        );

        value.startHours.forEach((count, hour) => {
            if (count > 0) {
                const hh = String(hour).padStart(2, "0");

                fact(
                    `${id}.hour.${hh}`,
                    `${label}: trucks first started during ${hh}:00`,
                    count,
                );
            }
        });
    }

    fact("system.total", "Total truck occurrences", data.total);
    fact("system.open", "Currently open trucks", data.open);
    fact("system.ready", "Ready trucks", data.ready);
    fact("system.receiving", "Currently receiving trucks", data.receiving);
    fact("system.stopped", "Stopped but not closed trucks", data.stopped);
    fact("system.timezone", "Civil timezone", data.timezone);

    closed("all", "All completed occurrences", data.allTime);

    const today = data.days.find(d => d.day === data.today);

    if (today) daily("today", "Today", today);

    // Bound historical context, not the underlying population.
    // All-time aggregates remain available.
    const historical = data.days
        .filter(d => d.day !== data.today)
        .slice(0, 31);

    for (const d of historical) {
        daily(`day.${d.day}`, d.day, d);
    }

    return facts;
}
