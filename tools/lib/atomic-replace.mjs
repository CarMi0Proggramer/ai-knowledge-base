import { cpSync, existsSync, renameSync, rmSync } from "node:fs";
import path from "node:path";

const removeQuietly = (target) =>
  rmSync(target, { recursive: true, force: true });

/**
 * Replaces `destinationDirectory` with a copy of `sourceDirectory`.
 * The copy is made next to the destination first, so a failed copy never touches the current install.
 * The swap itself is two renames within the same folder, and it rolls back if the second one fails.
 */
export function replaceDirectory({ sourceDirectory, destinationDirectory }) {
  const parentDirectory = path.dirname(destinationDirectory);
  const name = path.basename(destinationDirectory);
  const incomingDirectory = path.join(parentDirectory, `.${name}.incoming`);
  const previousDirectory = path.join(parentDirectory, `.${name}.previous`);

  removeQuietly(incomingDirectory);
  removeQuietly(previousDirectory);

  try {
    cpSync(sourceDirectory, incomingDirectory, { recursive: true });
  } catch (copyError) {
    removeQuietly(incomingDirectory);
    throw copyError;
  }

  const hadPreviousInstall = existsSync(destinationDirectory);
  try {
    if (hadPreviousInstall) renameSync(destinationDirectory, previousDirectory);
    renameSync(incomingDirectory, destinationDirectory);
  } catch (swapError) {
    if (hadPreviousInstall && !existsSync(destinationDirectory)) {
      renameSync(previousDirectory, destinationDirectory);
    }
    removeQuietly(incomingDirectory);
    throw swapError;
  }

  removeQuietly(previousDirectory);
}
