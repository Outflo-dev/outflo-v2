/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/model/ReceivingPopulation.ts
   Scope: Structured application contract for the Rust population

   PROVENANCE

   Stamped UTC:
     2026-12-20T16:00:01.659Z

   Outflō Temporal Coordinate:
     850314935165152660060158983977

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     System UTC observation, millisecond resolution
     Rust Machine — verified source-stamping batch

   OWNERSHIP
   Outflō — Receiving Population Model

   ========================================================== */

export type ReceivingRecord = {
    identity: string;
    stopIdentity: string | null;
    status: "OPEN" | "COMPLETED";
    start: string;
    stop: string | null;
    startCoordinate: string;
    stopCoordinate: string | null;
    elapsed: string | null;
    elapsedOutfloseconds: string | null;
};

export type ReceivingPopulationModel = {
    total: number;
    open: number;
    completed: number;
    timezone: string;
    locale: string;
    records: ReceivingRecord[];
    verification: "Match";
};

function isRecord(value: unknown): value is ReceivingRecord {
    if (!value || typeof value !== "object") return false;

    const r = value as Partial<ReceivingRecord>;

    if (
        typeof r.identity !== "string" ||
        !/^\d+$/.test(r.identity) ||
        typeof r.start !== "string" ||
        typeof r.startCoordinate !== "string" ||
        !/^-?\d+$/.test(r.startCoordinate)
    ) return false;

    if (r.status === "OPEN") {
        return r.stopIdentity === null &&
            r.stop === null &&
            r.stopCoordinate === null &&
            r.elapsed === null &&
            r.elapsedOutfloseconds === null;
    }

    return r.status === "COMPLETED" &&
        typeof r.stopIdentity === "string" &&
        /^\d+$/.test(r.stopIdentity) &&
        typeof r.stop === "string" &&
        typeof r.stopCoordinate === "string" &&
        /^-?\d+$/.test(r.stopCoordinate) &&
        typeof r.elapsed === "string" &&
        typeof r.elapsedOutfloseconds === "string" &&
        /^\d+$/.test(r.elapsedOutfloseconds);
}

export function parseReceivingPopulation(
    value: unknown,
): ReceivingPopulationModel {
    if (!value || typeof value !== "object") {
        throw new Error("Invalid Receiving population.");
    }

    const p = value as Partial<ReceivingPopulationModel>;

    if (
        p.verification !== "Match" ||
        typeof p.timezone !== "string" ||
        typeof p.locale !== "string" ||
        !Array.isArray(p.records) ||
        !p.records.every(isRecord) ||
        p.total !== p.records.length ||
        p.open !== p.records.filter(r => r.status === "OPEN").length ||
        p.completed !== p.records.filter(r => r.status === "COMPLETED").length
    ) {
        throw new Error("Invalid Receiving population.");
    }

    return p as ReceivingPopulationModel;
}
