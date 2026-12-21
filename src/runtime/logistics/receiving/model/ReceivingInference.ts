/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/model/ReceivingInference.ts
   Scope: Own the transient inference result contract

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
   Outflō — Receiving Inference Model

   ========================================================== */

export type ReceivingFact = {
    id: string;
    label: string;
    value: string;
};

export type ReceivingInferenceResult = {
    question: string;
    answer: string;
    evidence: ReceivingFact[];
    asOf: string;
    asOfCoordinate: string;
    provider: string;
    model: string;
};

export type ReceivingInferenceState = {
    result: ReceivingInferenceResult | null;
    error: string | null;
};
