/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/runtime/logistics/receiving/machine/executeReceiving.ts
   Scope: Authorized execution and transport contract with Rust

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
   Outflō — Receiving Machine Execution

   ========================================================== */

import "server-only";

import { execFile } from "node:child_process";
import { resolve } from "node:path";
import { promisify } from "node:util";

import { resolveReceivingAccess } from "../access/resolveReceivingAccess";

type ParticipationCommand =
    | { kind: "start" }
    | { kind: "stop"; identity: string };

type ReadCommand =
    | { kind: "population" }
    | { kind: "instrument"; identity: string };

type ReceivingCommand =
    | ParticipationCommand
    | ReadCommand;

export type ReceivingActionReceipt = {
    identity: string;
    startIdentity: string;
    status: "OPEN" | "COMPLETED";
    observation: string;
    persistence: "PASS";
};

const execute = promisify(execFile);

let pending: Promise<void> = Promise.resolve();

function inSequence<T>(
    operation: () => Promise<T>,
): Promise<T> {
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
        throw new Error("Invalid Receiving participation response.");
    }

    const receipt = value as Partial<ReceivingActionReceipt>;

    if (
        !isIdentity(receipt.identity) ||
        !isIdentity(receipt.startIdentity) ||
        typeof receipt.observation !== "string" ||
        !/^-?\d+$/.test(receipt.observation) ||
        receipt.persistence !== "PASS"
    ) {
        throw new Error("Invalid Receiving participation response.");
    }

    if (command.kind === "start") {
        if (
            receipt.status !== "OPEN" ||
            receipt.identity !== receipt.startIdentity
        ) {
            throw new Error("Invalid Receiving Start response.");
        }
    } else {
        if (
            receipt.status !== "COMPLETED" ||
            receipt.startIdentity !== command.identity ||
            receipt.identity === receipt.startIdentity
        ) {
            throw new Error("Invalid Receiving Stop response.");
        }
    }

    return receipt as ReceivingActionReceipt;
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
        "debug",
        process.platform === "win32"
            ? "receiving.exe"
            : "receiving",
    );

    let args: string[];

    switch (command.kind) {
        case "population":
            args = [
                "json",
                access.log,
                access.timezone,
                access.locale,
            ];
            break;

        case "start":
            args = ["start-json", access.log];
            break;

        case "stop":
        case "instrument":
            if (!isIdentity(command.identity)) {
                throw new Error("Invalid Receiving identity.");
            }

            args = [
                command.kind === "stop"
                    ? "stop-json"
                    : "instrument",
                access.log,
                command.identity,
            ];
            break;
    }

    return inSequence(async () => {
        try {
            const { stdout } = await execute(
                executable,
                args,
                {
                    encoding: "utf8",
                    timeout: 15_000,
                    maxBuffer: 1024 * 1024,
                    windowsHide: true,
                },
            );

            const response: unknown = JSON.parse(stdout);

            if (
                command.kind === "start" ||
                command.kind === "stop"
            ) {
                return parseActionReceipt(response, command);
            }

            return response;
        } catch {
            throw new Error(
                command.kind === "start" || command.kind === "stop"
                    ? "Receiving action could not be confirmed. Refresh records before retrying."
                    : "Receiving Machine read failed."
            );
        }
    });
}
