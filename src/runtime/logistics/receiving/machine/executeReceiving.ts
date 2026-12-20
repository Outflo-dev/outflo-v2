/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING
   File: src/runtime/logistics/receiving/machine/executeReceiving.ts
   Owner: executeReceiving
   ========================================================== */

import "server-only";

import { execFile } from "node:child_process";
import { resolve, join } from "node:path";
import { tmpdir } from "node:os";
import { mkdtemp, writeFile, rm } from "node:fs/promises";
import { readReceivingLog } from "../persistence/readReceivingLog";
import { commitReceivingLog } from "../persistence/commitReceivingLog";
import { parseEmission, sameEmission } from "../persistence/ReceivingEmission";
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
        process.env.NODE_ENV === "production" ? "release" : "debug",
        process.platform === "win32" ? "receiving.exe" : "receiving",
    );

    async function invoke(args: string[]): Promise<unknown> {
        const { stdout } = await execute(executable, args, {
            encoding: "utf8",
            timeout: 15_000,
            maxBuffer: 1024 * 1024,
            windowsHide: true,
        });
        return JSON.parse(stdout);
    }

    return inSequence(async () => {
        const workspace = await mkdtemp(join(tmpdir(), "outflo-receiving-"));

        try {
            const original = await readReceivingLog();
            const log = join(workspace, "receiving.bin");
            const input = join(workspace, "emissions.json");

            await writeFile(input, JSON.stringify(original), "utf8");

            const restored = await invoke(["restore", log, input]) as {
                count?: number;
                verification?: string;
            };

            if (
                restored.count !== original.length ||
                restored.verification !== "Match"
            ) {
                throw new Error("Machine reconstruction failed.");
            }

            switch (command.kind) {
                case "population":
                    return await invoke([
                        "json", log, access.timezone, access.locale,
                    ]);

                case "instrument":
                    if (!isIdentity(command.identity)) {
                        throw new Error("Invalid identity.");
                    }

                    return await invoke(["instrument", log, command.identity]);

                case "start":
                case "stop": {
                    if (
                        command.kind === "stop" &&
                        !isIdentity(command.identity)
                    ) {
                        throw new Error("Invalid identity.");
                    }

                    const args = command.kind === "start"
                        ? ["start-json", log]
                        : ["stop-json", log, command.identity];

                    const receipt = parseActionReceipt(
                        await invoke(args), command,
                    );

                    const exported = await invoke(["emissions", log]);

                    if (!Array.isArray(exported)) {
                        throw new Error("Invalid export.");
                    }

                    const emissions = exported.map(parseEmission);

                    if (
                        emissions.length !== original.length + 1 ||
                        !original.every((r, i) => sameEmission(r, emissions[i]))
                    ) {
                        throw new Error("Admission boundary mismatch.");
                    }

                    const admitted = emissions[emissions.length - 1];

                    if (admitted.identity !== receipt.identity) {
                        throw new Error("Identity mismatch.");
                    }

                    await commitReceivingLog(admitted);

                    return receipt;
                }
            }
        } catch (error) {
            console.error(
                "Receiving execution:",
                error instanceof Error ? error.message : "Unknown error",
            );

            throw new Error(
                command.kind === "start" || command.kind === "stop"
                    ? "Action not confirmed. Review records before retrying."
                    : "Receiving Machine read failed."
            );
        } finally {
            await rm(workspace, {
                recursive: true,
                force: true,
            }).catch(() => {});
        }
    });
}
