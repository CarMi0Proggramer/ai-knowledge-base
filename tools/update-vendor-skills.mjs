import path from "node:path";
import { fileURLToPath } from "node:url";
import { UpdateStatus, updateVendoredSkills } from "./lib/vendor-update.mjs";

const knowledgeBaseRoot = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  "..",
);
const SHORT_HASH_LENGTH = 7;

function parseArguments(argumentList) {
  const options = { checkOnly: false, onlyName: null };

  for (
    let argumentIndex = 0;
    argumentIndex < argumentList.length;
    argumentIndex++
  ) {
    const argument = argumentList[argumentIndex];

    if (argument === "--check") {
      options.checkOnly = true;
    } else if (argument === "--only") {
      options.onlyName = argumentList[++argumentIndex] ?? null;
      if (options.onlyName === null) {
        throw new Error("--only needs a skill name");
      }
    } else {
      throw new Error(`Unknown argument: ${argument}`);
    }
  }

  return options;
}

function describeResult(result) {
  const shortHash = (hash) => hash?.slice(0, SHORT_HASH_LENGTH);
  if (result.status === UpdateStatus.UpToDate) {
    return `${result.name}: up to date (${shortHash(result.from)})`;
  }

  if (result.status === UpdateStatus.Outdated) {
    return `${result.name}: outdated ${shortHash(result.from)} -> ${shortHash(result.to)}`;
  }

  if (result.status === UpdateStatus.Updated) {
    return `${result.name}: updated ${shortHash(result.from)} -> ${shortHash(result.to)}`;
  }

  return `${result.name}: FAILED - ${result.error}`;
}

let options;
try {
  options = parseArguments(process.argv.slice(2));
} catch (usageError) {
  console.error(`Error: ${usageError.message}`);
  process.exit(2);
}

try {
  const results = updateVendoredSkills({ knowledgeBaseRoot, ...options });
  for (const result of results) {
    console.log(describeResult(result));
  }

  const hasProblem = results.some(
    (result) =>
      result.status === UpdateStatus.Failed ||
      (options.checkOnly && result.status === UpdateStatus.Outdated),
  );

  process.exitCode = hasProblem ? 1 : 0;
} catch (runError) {
  console.error(`Error: ${runError.message}`);
  process.exitCode = 2;
}
