/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/machine/executeReceiving.ts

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
   Outflō — Receiving Machine Execution

   ========================================================== */

import "server-only";

import { execFile } from "node:child_process";
import { resolve, join } from "node:path";
import { tmpdir } from "node:os";
import { mkdtemp, writeFile, rm } from "node:fs/promises";
import { promisify } from "node:util";

import { resolveReceivingAccess } from "../access/resolveReceivingAccess";
import { readReceivingLog } from "../persistence/readReceivingLog";
import { commitReceivingLog } from "../persistence/commitReceivingLog";
import { parseEmission, sameEmission } from "../persistence/ReceivingEmission";

import {
    parseTruckEmission,
    type TruckEmission,
} from "../persistence/ReceivingTruckEmission";

import {
    readReceivingTruckEmissions,
} from "../persistence/readReceivingTruckEmission";

type ParticipationCommand =
    | { kind: "create"; reference: string }
    | { kind: "start" | "stop" | "close"; identity: string };

type ReadCommand =
    | { kind: "population" }
    | { kind: "derivations" }
    | { kind: "instrument"; identity: string };

type ReceivingCommand = ParticipationCommand | ReadCommand;

export type ReceivingActionReceipt = {
    identity: string;
    occurrenceIdentity: string;
    status: "READY" | "RECEIVING" | "STOPPED" | "CLOSED";
    observation: string;
    persistence: "PASS";
    truckEmission: TruckEmission | null;
};

const execute = promisify(execFile);

let pending: Promise<void> = Promise.resolve();

function inSequence<T>(operation: () => Promise<T>): Promise<T> {
    const result = pending.then(operation);

    pending = result.then(
        () => undefined,
        () => undefined,
    );

    return result;
}

function isIdentity(value: unknown): value is string {
    return typeof value === "string" &&
        /^[1-9][0-9]{0,19}$/.test(value);
}

function parseActionReceipt(
    value: unknown,
    command: ParticipationCommand,
): ReceivingActionReceipt {
    if (!value || typeof value !== "object") {
        throw new Error("Invalid action receipt.");
    }

    const r = value as Partial<ReceivingActionReceipt>;

    if (
        !isIdentity(r.identity) ||
        !isIdentity(r.occurrenceIdentity) ||
        typeof r.observation !== "string" ||
        !/^-?\d+$/.test(r.observation) ||
        r.persistence !== "PASS"
    ) {
        throw new Error("Invalid action receipt.");
    }

    if (command.kind === "create") {
        if (
            r.identity !== r.occurrenceIdentity ||
            r.status !== "READY"
        ) {
            throw new Error("Invalid creation receipt.");
        }
    } else {
        if (
            r.occurrenceIdentity !== command.identity ||
            r.identity === r.occurrenceIdentity
        ) {
            throw new Error("Invalid occurrence relationship.");
        }

        if (
            (command.kind === "start" && r.status !== "RECEIVING") ||
            (command.kind === "stop" &&
                r.status !== "STOPPED" && r.status !== "CLOSED") ||
            (command.kind === "close" && r.status !== "CLOSED")
        ) {
            throw new Error("Invalid participation state.");
        }
    }

    const truck = r.truckEmission === null
        ? null
        : parseTruckEmission(r.truckEmission);

    if (
        (command.kind === "close") !== (truck !== null) ||
        (truck && truck.identity !== r.identity)
    ) {
        throw new Error("Invalid finalized truck emission.");
    }

    return {
        ...r,
        truckEmission: truck,
    } as ReceivingActionReceipt;
}

export function executeReceiving(
    command: ParticipationCommand,
): Promise<ReceivingActionReceipt>;

export function executeReceiving(
    command: ReadCommand,
): Promise<unknown>;

export async function executeReceiving(
    command: ReceivingCommand,
): Promise<unknown> {
    const access = await resolveReceivingAccess();

    const executable = resolve(
        process.cwd(),
        "receiving",
        "target",
        process.env.NODE_ENV === "production" ? "release" : "debug",
        process.platform === "win32" ? "receiving.exe" : "receiving",
    );

    async function invoke(args: string[]): Promise<unknown> {
        const { stdout } = await execute(executable, args, {
            encoding: "utf8",
            timeout: 15_000,
            maxBuffer: 8 * 1024 * 1024,
            windowsHide: true,
        });

        return JSON.parse(stdout);
    }

    return inSequence(async () => {
        const workspace = await mkdtemp(
            join(tmpdir(), "outflo-receiving-")
        );

        try {
            const original = await readReceivingLog();

            const trucks = await readReceivingTruckEmissions(
                original[original.length - 1]?.identity ?? "0"
            );

            const log = join(workspace, "receiving.bin");
            const input = join(workspace, "admissions.json");
            const emitted = join(workspace, "truck-emissions.json");

            await writeFile(input, JSON.stringify(original), "utf8");
            await writeFile(emitted, JSON.stringify(trucks), "utf8");

            const restored = await invoke([
                "restore", log, input,
            ]) as { count?: number; verification?: string };

            if (
                restored.count !== original.length ||
                restored.verification !== "Match"
            ) {
                throw new Error("Machine reconstruction failed.");
            }

            await invoke(["verify-truck-emissions", log, emitted]);

            switch (command.kind) {
                case "population":
                    return await invoke([
                        "json", log, access.timezone, access.locale,
                    ]);

                case "derivations":
                    return await invoke([
                        "derivations", log, access.timezone, access.locale,
                    ]);

                case "instrument":
                    if (!isIdentity(command.identity)) {
                        throw new Error("Invalid identity.");
                    }

                    return await invoke([
                        "instrument", log, command.identity,
                    ]);

                case "create":
                case "start":
                case "stop":
                case "close": {
                    let args: string[];

                    if (command.kind === "create") {
                        if (!/^\d{3}-\d{2}$/.test(command.reference)) {
                            throw new Error("Invalid truck reference.");
                        }

                        args = ["create-json", log, command.reference];
                    } else {
                        if (!isIdentity(command.identity)) {
                            throw new Error("Invalid occurrence identity.");
                        }

                        args = [
                            `${command.kind}-json`,
                            log,
                            command.identity,
                        ];
                    }

                    const receipt = parseActionReceipt(
                        await invoke(args), command,
                    );

                    const exported = await invoke(["emissions", log]);

                    if (!Array.isArray(exported)) {
                        throw new Error("Invalid Machine export.");
                    }

                    const admissions = exported.map(parseEmission);

                    if (
                        admissions.length !== original.length + 1 ||
                        !original.every(
                            (record, index) =>
                                sameEmission(record, admissions[index])
                        )
                    ) {
                        throw new Error("Admission boundary mismatch.");
                    }

                    const admitted = admissions[admissions.length - 1];

                    if (admitted.identity !== receipt.identity) {
                        throw new Error("Admission identity mismatch.");
                    }

                    const nextTrucks = receipt.truckEmission
                        ? [...trucks, receipt.truckEmission]
                        : trucks;

                    await writeFile(
                        emitted,
                        JSON.stringify(nextTrucks),
                        "utf8",
                    );

                    await invoke([
                        "verify-truck-emissions", log, emitted,
                    ]);

                    await commitReceivingLog(
                        admitted,
                        receipt.truckEmission,
                    );

                    return receipt;
                }
            }
        } catch (error) {
            console.error(
                "Receiving execution:",
                error instanceof Error ? error.message : "Unknown error",
            );

            throw new Error(
                "Receiving operation not confirmed. Refresh records."
            );
        } finally {
            await rm(workspace, {
                recursive: true,
                force: true,
            }).catch(() => {});
        }
    });
}
