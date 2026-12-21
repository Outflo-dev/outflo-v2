/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/persistence/ReceivingTruckEmission.ts

   PROVENANCE
   Stamped UTC:
     2026-12-20T23:59:18.752Z

   Outflō Temporal Coordinate:
     850326170121200599763883047697

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Truck Emission Contract

   ========================================================== */

import "server-only";

import { encode } from "./ReceivingEmission";

export const TRUCK_TABLE = "emissions_logistics_receiving_truck";
export const TRUCK_COLUMNS = "identity:emission_id::text,information";

export type TruckEmission = {
    identity: string;
    information: number[];
};

export function parseTruckEmission(value: unknown): TruckEmission {
    if (!value || typeof value !== "object") {
        throw new Error("Invalid truck emission.");
    }

    const row = value as Partial<TruckEmission>;

    if (
        typeof row.identity !== "string" ||
        !/^[1-9][0-9]{0,19}$/.test(row.identity) ||
        !Array.isArray(row.information) ||
        row.information.length === 0 ||
        row.information.length > 1024 * 1024 ||
        !row.information.every(
            n => Number.isInteger(n) && n >= 0 && n <= 255
        )
    ) {
        throw new Error("Invalid truck emission.");
    }

    return {
        identity: row.identity,
        information: row.information,
    };
}

export function recoverTruckEmission(value: unknown): TruckEmission {
    if (!value || typeof value !== "object") {
        throw new Error("Invalid stored truck emission.");
    }

    const row = value as Record<string, unknown>;

    if (
        typeof row.information !== "string" ||
        !/^\\x(?:[0-9a-fA-F]{2})+$/.test(row.information)
    ) {
        throw new Error("Invalid truck emission bytes.");
    }

    return parseTruckEmission({
        identity: row.identity,
        information: Array.from(
            Buffer.from(row.information.slice(2), "hex")
        ),
    });
}

export function sameTruckEmission(
    first: TruckEmission,
    second: TruckEmission,
): boolean {
    return first.identity === second.identity &&
        encode(first.information) === encode(second.information);
}
