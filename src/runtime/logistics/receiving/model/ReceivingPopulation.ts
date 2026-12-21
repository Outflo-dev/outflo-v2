/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/model/ReceivingPopulation.ts

   PROVENANCE
   Stamped UTC:
     2026-12-21T00:08:05.280Z

   Outflō Temporal Coordinate:
     850326375827630592864935453231

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Population Contract

   ========================================================== */

export type ReceivingStatus =
    "READY" | "RECEIVING" | "STOPPED" | "CLOSED";

export type ReceivingInterval = {
    startIdentity: string;
    stopIdentity: string;
    start: string;
    stop: string;
    startCoordinate: string;
    stopCoordinate: string;
    elapsed: string;
    elapsedOutfloseconds: string;
};

export type ReceivingRecord = {
    identity: string;
    ordinal: number;
    title: string;
    reference: string | null;
    legacy: boolean;
    status: ReceivingStatus;
    created: string;
    firstStart: string | null;
    closed: string | null;
    closedDay: string | null;
    receiptIdentity: string | null;
    clock: string;
    elapsed: string;
    elapsedOutfloseconds: string;
    createdCoordinate: string;
    closedCoordinate: string | null;
    intervals: ReceivingInterval[];
    eventIdentities: string[];
};

export type ReceivingDay = {
    day: string;
    identities: string[];
};

export type ReceivingPopulationModel = {
    total: number;
    open: number;
    completed: number;
    closedToday: number;
    today: string;
    timezone: string;
    locale: string;
    records: ReceivingRecord[];
    openRecords: string[];
    closedDays: ReceivingDay[];
    verification: "Match";
};

export function isReceivingStatus(
    value: unknown,
): value is ReceivingStatus {
    return value === "READY" || value === "RECEIVING" ||
        value === "STOPPED" || value === "CLOSED";
}

export function receivingStatusLabel(status: ReceivingStatus): string {
    switch (status) {
        case "READY": return "Ready";
        case "RECEIVING": return "Receiving";
        case "STOPPED": return "Stopped";
        case "CLOSED": return "Closed";
    }
}

const id = (v: unknown): v is string =>
    typeof v === "string" && /^[1-9][0-9]{0,19}$/.test(v);

const numberText = (v: unknown): v is string =>
    typeof v === "string" && /^-?\d+$/.test(v);

const duration = (v: unknown): v is string =>
    typeof v === "string" && /^\d+$/.test(v);

const day = (v: unknown): v is string =>
    typeof v === "string" && /^\d{4}-\d{2}-\d{2}$/.test(v);

const text = (v: unknown): v is string => typeof v === "string";

function isInterval(value: unknown): value is ReceivingInterval {
    if (!value || typeof value !== "object") return false;

    const r = value as Partial<ReceivingInterval>;

    return id(r.startIdentity) &&
        id(r.stopIdentity) &&
        text(r.start) &&
        text(r.stop) &&
        numberText(r.startCoordinate) &&
        numberText(r.stopCoordinate) &&
        text(r.elapsed) &&
        duration(r.elapsedOutfloseconds);
}

function isRecord(value: unknown): value is ReceivingRecord {
    if (!value || typeof value !== "object") return false;

    const r = value as Partial<ReceivingRecord>;

    if (
        !id(r.identity) ||
        typeof r.ordinal !== "number" ||
        !Number.isInteger(r.ordinal) ||
        r.ordinal < 1 ||
        !text(r.title) ||
        typeof r.legacy !== "boolean" ||
        !(r.reference === null ||
            (text(r.reference) && /^\d{3}-\d{2}$/.test(r.reference))) ||
        r.legacy !== (r.reference === null) ||
        !isReceivingStatus(r.status) ||
        !text(r.created) ||
        !(r.firstStart === null || text(r.firstStart)) ||
        !text(r.clock) ||
        !/^\d{2,}:\d{2}:\d{2}$/.test(r.clock) ||
        !text(r.elapsed) ||
        !duration(r.elapsedOutfloseconds) ||
        !numberText(r.createdCoordinate) ||
        !Array.isArray(r.intervals) ||
        !r.intervals.every(isInterval) ||
        !Array.isArray(r.eventIdentities) ||
        !r.eventIdentities.every(id) ||
        r.eventIdentities[0] !== r.identity
    ) return false;

    if (r.status === "CLOSED") {
        return text(r.closed) &&
            day(r.closedDay) &&
            numberText(r.closedCoordinate) &&
            r.intervals.length > 0 &&
            (r.legacy
                ? r.receiptIdentity === null
                : id(r.receiptIdentity) &&
                  r.receiptIdentity ===
                    r.eventIdentities[r.eventIdentities.length - 1]);
    }

    return r.closed === null &&
        r.closedDay === null &&
        r.closedCoordinate === null &&
        r.receiptIdentity === null;
}

export function parseReceivingPopulation(
    value: unknown,
): ReceivingPopulationModel {
    if (!value || typeof value !== "object") {
        throw new Error("Invalid population.");
    }

    const p = value as Partial<ReceivingPopulationModel>;

    if (
        p.verification !== "Match" ||
        !text(p.timezone) ||
        !text(p.locale) ||
        !day(p.today) ||
        !Array.isArray(p.records) ||
        !p.records.every(isRecord) ||
        !Array.isArray(p.openRecords) ||
        !p.openRecords.every(id) ||
        !Array.isArray(p.closedDays) ||
        !p.closedDays.every(d =>
            d && day(d.day) &&
            Array.isArray(d.identities) &&
            d.identities.every(id)
        ) ||
        p.total !== p.records.length ||
        p.open !== p.records.filter(r => r.status !== "CLOSED").length ||
        p.completed !== p.records.filter(r => r.status === "CLOSED").length ||
        p.closedToday !== p.records.filter(r => r.closedDay === p.today).length
    ) {
        throw new Error("Invalid population.");
    }

    const byId = new Map(p.records.map(r => [r.identity, r]));

    const selected = [
        ...p.openRecords,
        ...p.closedDays.flatMap(d => d.identities),
    ];

    if (
        byId.size !== p.records.length ||
        selected.length !== p.records.length ||
        new Set(selected).size !== selected.length ||
        p.openRecords.some(i =>
            !byId.has(i) || byId.get(i)?.status === "CLOSED"
        ) ||
        p.closedDays.some(d =>
            d.identities.some(i => byId.get(i)?.closedDay !== d.day)
        )
    ) {
        throw new Error("Invalid population relationship.");
    }

    return p as ReceivingPopulationModel;
}
