import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";

const COMMIT_PATTERN = /^[0-9a-f]{40}$/;
const GIT_TIMEOUT_MILLISECONDS = 120_000;

const ISOLATED_GIT_ENVIRONMENT = {
  GIT_TERMINAL_PROMPT: "0",
  GIT_CONFIG_GLOBAL: "/dev/null",
  GIT_CONFIG_NOSYSTEM: "1",
};

function runGit({ gitArguments, workingDirectory }) {
  return execFileSync("git", gitArguments, {
    cwd: workingDirectory,
    env: { ...process.env, ...ISOLATED_GIT_ENVIRONMENT },
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
    timeout: GIT_TIMEOUT_MILLISECONDS,
  }).trim();
}

/** Names `git ls-remote` must match for a ref, and the exact names accepted, in order of preference. */
function qualifiedRefNames({ ref }) {
  if (ref === "HEAD") return { patterns: ["HEAD"], preferenceOrder: ["HEAD"] };

  if (ref.startsWith("refs/")) {
    const peeled = `${ref}^{}`;
    return { patterns: [ref, peeled], preferenceOrder: [peeled, ref] };
  }

  // ls-remote lists the peeled commit of an annotated tag (`<tag>^{}`) only when asked for it by name.
  const branch = `refs/heads/${ref}`;
  const tag = `refs/tags/${ref}`;
  const peeledTag = `${tag}^{}`;
  return {
    patterns: [branch, tag, peeledTag],
    preferenceOrder: [branch, peeledTag, tag],
  };
}

/**
 * Resolves a ref of a remote repository to a full commit hash.
 * Only exact ref names count: a branch wins over a tag, and an annotated tag is peeled to its commit.
 */
export function resolveRemoteCommit({ repository, ref }) {
  const { patterns, preferenceOrder } = qualifiedRefNames({ ref });
  const output = runGit({
    gitArguments: ["ls-remote", "--", repository, ...patterns],
  });

  const hashByName = new Map();
  for (const line of output.split("\n")) {
    const [hash, name] = line.split("\t");
    if (name) hashByName.set(name, hash);
  }

  const commit = preferenceOrder
    .map((name) => hashByName.get(name))
    .find((hash) => hash !== undefined);

  if (!COMMIT_PATTERN.test(commit ?? "")) {
    throw new Error(`Could not resolve ref "${ref}" in ${repository}`);
  }
  return commit;
}

/**
 * Downloads exactly one commit into `targetDirectory` without running any upstream code.
 * Returns the commit date (YYYY-MM-DD).
 */
export function fetchCommit({ repository, commit, targetDirectory }) {
  if (!COMMIT_PATTERN.test(commit)) {
    throw new Error(`Invalid commit hash: ${commit}`);
  }

  mkdirSync(targetDirectory, { recursive: true });
  const inTarget = (gitArguments) =>
    runGit({ gitArguments, workingDirectory: targetDirectory });

  inTarget(["init", "-q"]);
  inTarget(["remote", "add", "origin", repository]);
  inTarget(["fetch", "-q", "--depth", "1", "origin", commit]);
  inTarget(["checkout", "-q", "--detach", "FETCH_HEAD"]);
  return inTarget(["log", "-1", "--format=%cs"]);
}
