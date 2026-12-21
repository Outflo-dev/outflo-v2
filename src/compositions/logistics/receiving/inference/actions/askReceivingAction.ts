/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/inference/actions/askReceivingAction.ts
   Scope: Transport an explicit Guide inference request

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
   Outflō — Receiving Inference Action

   ========================================================== */

"use server";

import { askReceiving } from "@/runtime/logistics/receiving/inference/askReceiving";

import type {
    ReceivingInferenceState,
} from "@/runtime/logistics/receiving/model/ReceivingInference";

export async function askReceivingAction(
    _previous: ReceivingInferenceState,
    data: FormData,
): Promise<ReceivingInferenceState> {
    const question = data.get("question");

    if (
        typeof question !== "string" ||
        !question.trim() ||
        question.length > 800
    ) {
        return {
            result: null,
            error: "Enter a receiving question.",
        };
    }

    if (/\b\d{6}\b/.test(question)) {
        return {
            result: null,
            error: "Please do not include ASN numbers.",
        };
    }

    try {
        return {
            result: await askReceiving(question),
            error: null,
        };
    } catch {
        return {
            result: null,
            error: "Outflō could not resolve that request. Please try again.",
        };
    }
}
