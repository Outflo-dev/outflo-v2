/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/read/readReceivingInstrument.ts
   Scope: Recover transient verified elapsed time

   PROVENANCE

   Stamped UTC:
     2026-12-20T16:33:03.104Z

   Outflō Temporal Coordinate:
     850315709285384020367900991399

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     System UTC observation, millisecond resolution
     Rust Machine — verified source-stamping batch

   OWNERSHIP
   Outflō — Receiving Instrument Read

   ========================================================== */

import "server-only";

import { executeReceiving } from "../machine/executeReceiving";

export type ReceivingInstrumentModel = {
    identity: string;
    status: "OPEN" | "COMPLETED";
    startCoordinate: string;
    asOfCoordinate: string;
    elapsed: string;
    elapsedOutfloseconds: string;
    verification: "Match";
};

export async function readReceivingInstrument(
    identity: string,
): Promise<ReceivingInstrumentModel> {
    const response = await executeReceiving({
        kind: "instrument",
        identity,
    });

    if (!response || typeof response !== "object") {
        throw new Error("Invalid Receiving instrument.");
    }

    const view = response as Partial<ReceivingInstrumentModel>;

    if (
        view.identity !== identity ||
        (view.status !== "OPEN" && view.status !== "COMPLETED") ||
        typeof view.startCoordinate !== "string" ||
        !/^-?\d+$/.test(view.startCoordinate) ||
        typeof view.asOfCoordinate !== "string" ||
        !/^-?\d+$/.test(view.asOfCoordinate) ||
        typeof view.elapsed !== "string" ||
        typeof view.elapsedOutfloseconds !== "string" ||
        !/^\d+$/.test(view.elapsedOutfloseconds) ||
        view.verification !== "Match"
    ) {
        throw new Error("Invalid Receiving instrument.");
    }

    return view as ReceivingInstrumentModel;
}
