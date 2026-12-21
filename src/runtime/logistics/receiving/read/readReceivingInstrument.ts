/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/read/readReceivingInstrument.ts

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
   Outflō — Receiving Instrument Read

   ========================================================== */

import "server-only";

import { executeReceiving } from "../machine/executeReceiving";
import {
    isReceivingStatus,
    type ReceivingStatus,
} from "../model/ReceivingPopulation";

export type ReceivingInstrumentModel = {
    identity: string;
    status: ReceivingStatus;
    startCoordinate: string | null;
    asOfCoordinate: string;
    clock: string;
    elapsed: string;
    elapsedOutfloseconds: string;
    verification: "Match";
};

export async function readReceivingInstrument(
    identity: string,
): Promise<ReceivingInstrumentModel> {
    const value = await executeReceiving({ kind: "instrument", identity });

    if (!value || typeof value !== "object") {
        throw new Error("Invalid instrument.");
    }

    const view = value as Partial<ReceivingInstrumentModel>;

    if (
        view.identity !== identity ||
        !isReceivingStatus(view.status) ||
        !(view.startCoordinate === null ||
            (typeof view.startCoordinate === "string" &&
             /^-?\d+$/.test(view.startCoordinate))) ||
        typeof view.asOfCoordinate !== "string" ||
        !/^-?\d+$/.test(view.asOfCoordinate) ||
        typeof view.clock !== "string" ||
        !/^\d{2,}:\d{2}:\d{2}$/.test(view.clock) ||
        typeof view.elapsed !== "string" ||
        typeof view.elapsedOutfloseconds !== "string" ||
        !/^\d+$/.test(view.elapsedOutfloseconds) ||
        view.verification !== "Match"
    ) {
        throw new Error("Invalid instrument.");
    }

    return view as ReceivingInstrumentModel;
}
