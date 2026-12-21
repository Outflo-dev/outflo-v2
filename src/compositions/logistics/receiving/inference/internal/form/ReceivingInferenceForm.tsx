/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/inference/internal/form/ReceivingInferenceForm.tsx
   Scope: Present a transient Receiving conversation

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
   Outflō — Receiving Inference Form

   ========================================================== */

"use client";

import { useActionState, useState } from "react";

import type {
    ReceivingInferenceState,
} from "@/runtime/logistics/receiving/model/ReceivingInference";

import { askReceivingAction } from "../../actions/askReceivingAction";
import styles from "./ReceivingInferenceForm.module.css";

const initialState: ReceivingInferenceState = {
    result: null,
    error: null,
};

const questions = [
    "How did receiving go today?",
    "What are our average receiving times?",
    "How much time have we spent paused?",
    "When were trucks started today?",
];

export default function ReceivingInferenceForm() {
    const [question, setQuestion] = useState("");

    const [state, action, pending] = useActionState(
        askReceivingAction,
        initialState,
    );

    return (
        <div className={styles.experience}>
            <div className={styles.mark} aria-hidden="true">
                <span />
            </div>

            <h2>Talk to Outflō</h2>

            <div className={styles.suggestions}>
                {questions.map(text => (
                    <button
                        type="button"
                        key={text}
                        onClick={() => setQuestion(text)}
                        disabled={pending}
                    >
                        {text}
                    </button>
                ))}
            </div>

            <form action={action} className={styles.form}>
                <label htmlFor="receiving-question">Ask about receiving</label>

                <textarea
                    id="receiving-question"
                    name="question"
                    value={question}
                    onChange={event => setQuestion(event.target.value)}
                    maxLength={800}
                    required
                    rows={3}
                    disabled={pending}
                    placeholder="Ask about trucks and time…"
                />

                <p className={styles.note}>
                    Only receiving statistics are supplied as context.
                    Do not include ASNs or private shipment details.
                </p>

                <button
                    type="submit"
                    className={styles.submit}
                    disabled={pending || !question.trim()}
                >
                    {pending ? "Resolving…" : "Ask Outflō"}
                </button>
            </form>

            {state.error && (
                <p role="alert" className={styles.error}>
                    {state.error}
                </p>
            )}

            {state.result && (
                <article className={styles.answer} aria-live="polite">
                    <p className={styles.question}>
                        {state.result.question}
                    </p>

                    <p className={styles.reply}>
                        {state.result.answer}
                    </p>

                    {state.result.evidence.length > 0 && (
                        <details className={styles.evidence}>
                            <summary>Machine evidence</summary>

                            <dl>
                                {state.result.evidence.map(fact => (
                                    <div key={fact.id}>
                                        <dt>{fact.label}</dt>
                                        <dd>{fact.value}</dd>
                                    </div>
                                ))}
                            </dl>
                        </details>
                    )}

                    <p className={styles.note}>
                        Inference · {state.result.provider} · {state.result.model}
                    </p>

                    <p className={styles.note}>
                        Records observed {state.result.asOf}
                    </p>

                    <details className={styles.evidence}>
                        <summary>Observation coordinate</summary>
                        <p className={styles.coordinate}>
                            {state.result.asOfCoordinate}
                        </p>
                    </details>
                </article>
            )}
        </div>
    );
}
