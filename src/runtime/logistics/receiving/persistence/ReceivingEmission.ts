/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING
   File: src/runtime/logistics/receiving/persistence/ReceivingEmission.ts
   Owner: ReceivingEmission
   ========================================================== */

import "server-only";

export const TABLE = "admission_logistics_receiving";
export const COLUMNS =
    "identity:admission_id::text,provenance,information";

export type MachineEmission = {
    identity: string;
    provenance: number[];
    information: number[];
};

function bytes(value: unknown): value is number[] {
    return Array.isArray(value) &&
        value.length <= 4096 &&
        value.every(n => Number.isInteger(n) && n >= 0 && n <= 255);
}

export function parseEmission(value: unknown): MachineEmission {
    if (!value || typeof value !== "object") {
        throw new Error("Invalid emission.");
    }

    const r = value as Partial<MachineEmission>;

    if (
        typeof r.identity !== "string" ||
        !/^[1-9][0-9]{0,19}$/.test(r.identity) ||
        !bytes(r.provenance) ||
        !bytes(r.information)
    ) {
        throw new Error("Invalid emission.");
    }

    return {
        identity: r.identity,
        provenance: r.provenance,
        information: r.information,
    };
}

export function encode(bytes: number[]): string {
    return "\\x" + Buffer.from(bytes).toString("hex");
}

function decode(value: unknown): number[] {
    if (
        typeof value !== "string" ||
        !/^\\x(?:[0-9a-fA-F]{2})*$/.test(value)
    ) {
        throw new Error("Invalid stored bytes.");
    }

    return Array.from(Buffer.from(value.slice(2), "hex"));
}

export function recoverRow(value: unknown): MachineEmission {
    if (!value || typeof value !== "object") {
        throw new Error("Invalid row.");
    }

    const row = value as Record<string, unknown>;

    return parseEmission({
        identity: row.identity,
        provenance: decode(row.provenance),
        information: decode(row.information),
    });
}

export function sameEmission(
    a: MachineEmission,
    b: MachineEmission,
): boolean {
    return a.identity === b.identity &&
        encode(a.provenance) === encode(b.provenance) &&
        encode(a.information) === encode(b.information);
}
