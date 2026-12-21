/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/model/ReceivingDerivations.ts
   Scope: Validate the Machine derivation contract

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
   Outflō — Receiving Derivations Model

   ========================================================== */

export type TemporalValue = {
    elapsed: string;
    outfloseconds: string;
};

export type ClosedDerivations = {
    closed: number;
    sessions: number;
    active: TemporalValue;
    paused: TemporalValue;
    awaitingClose: TemporalValue;
    averageActive: TemporalValue | null;
    shortestActive: TemporalValue | null;
    longestActive: TemporalValue | null;
    identities: string[];
};

export type ReceivingDayDerivations = {
    day: string;
    started: number;
    startedIdentities: string[];
    startHours: number[];
    startSpacingSamples: number;
    averageStartSpacing: TemporalValue | null;
    closed: ClosedDerivations;
};

export type ReceivingDerivations = {
    today: string;
    timezone: string;
    asOf: string;
    asOfCoordinate: string;
    total: number;
    open: number;
    ready: number;
    receiving: number;
    stopped: number;
    allTime: ClosedDerivations;
    days: ReceivingDayDerivations[];
    verification: "Match";
};

function invalid(): never {
    throw new Error("Invalid Receiving derivation.");
}

function object(value: unknown): Record<string, unknown> {
    if (!value || typeof value !== "object" || Array.isArray(value)) {
        invalid();
    }

    return value as Record<string, unknown>;
}

function count(value: unknown): number {
    if (
        typeof value !== "number" ||
        !Number.isSafeInteger(value) ||
        value < 0
    ) invalid();

    return value;
}

function text(value: unknown): string {
    if (typeof value !== "string" || !value.trim()) invalid();
    return value;
}

function day(value: unknown): string {
    const result = text(value);
    if (!/^\d{4}-\d{2}-\d{2}$/.test(result)) invalid();
    return result;
}

function identities(value: unknown): string[] {
    if (
        !Array.isArray(value) ||
        !value.every(v => typeof v === "string" && /^[1-9]\d*$/.test(v))
    ) invalid();

    return value as string[];
}

function temporal(value: unknown): TemporalValue {
    const v = object(value);
    const outfloseconds = text(v.outfloseconds);

    if (!/^\d+$/.test(outfloseconds)) invalid();

    return {
        elapsed: text(v.elapsed),
        outfloseconds,
    };
}

function optionalTemporal(value: unknown): TemporalValue | null {
    return value === null ? null : temporal(value);
}

function closed(value: unknown): ClosedDerivations {
    const v = object(value);

    const result: ClosedDerivations = {
        closed: count(v.closed),
        sessions: count(v.sessions),
        active: temporal(v.active),
        paused: temporal(v.paused),
        awaitingClose: temporal(v.awaitingClose),
        averageActive: optionalTemporal(v.averageActive),
        shortestActive: optionalTemporal(v.shortestActive),
        longestActive: optionalTemporal(v.longestActive),
        identities: identities(v.identities),
    };

    if (result.closed !== result.identities.length) invalid();

    return result;
}

export function parseReceivingDerivations(
    value: unknown,
): ReceivingDerivations {
    const v = object(value);

    if (v.verification !== "Match" || !Array.isArray(v.days)) {
        invalid();
    }

    const days = v.days.map((value): ReceivingDayDerivations => {
        const d = object(value);

        if (!Array.isArray(d.startHours) || d.startHours.length !== 24) {
            invalid();
        }

        const result: ReceivingDayDerivations = {
            day: day(d.day),
            started: count(d.started),
            startedIdentities: identities(d.startedIdentities),
            startHours: d.startHours.map(count),
            startSpacingSamples: count(d.startSpacingSamples),
            averageStartSpacing: optionalTemporal(d.averageStartSpacing),
            closed: closed(d.closed),
        };

        if (
            result.started !== result.startedIdentities.length ||
            result.startHours.reduce((sum, n) => sum + n, 0) !== result.started
        ) invalid();

        return result;
    });

    const result: ReceivingDerivations = {
        today: day(v.today),
        timezone: text(v.timezone),
        asOf: text(v.asOf),
        asOfCoordinate: text(v.asOfCoordinate),
        total: count(v.total),
        open: count(v.open),
        ready: count(v.ready),
        receiving: count(v.receiving),
        stopped: count(v.stopped),
        allTime: closed(v.allTime),
        days,
        verification: "Match",
    };

    if (
        !/^-?\d+$/.test(result.asOfCoordinate) ||
        result.open !== result.ready + result.receiving + result.stopped ||
        result.total !== result.open + result.allTime.closed ||
        !days.some(d => d.day === result.today)
    ) invalid();

    return result;
}
