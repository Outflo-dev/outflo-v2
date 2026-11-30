import { advanceWind } from "./advanceWind";

async function main(): Promise<void> {
  const previousAdmissionId = process.argv[2];

  if (!previousAdmissionId) {
    throw new Error("Predecessor Admission ID required.");
  }

  const result = await advanceWind(previousAdmissionId);

  console.log(JSON.stringify(result, null, 2));
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
