import { stat } from "node:fs/promises";
import * as path from "node:path";

/**
 * Resolves the gild executable to launch.
 *
 * - No setting (or a blank one): `gild`, found on the PATH.
 * - An absolute path: used as is.
 * - A relative path: the first workspace folder where it names a file.
 *   Returns `undefined` if none does.
 */
export async function resolveGildCommand(
  configured: string | null | undefined,
  workspaceFolders: readonly string[],
): Promise<string | undefined> {
  const setting = configured?.trim();
  if (!setting) {
    return "gild";
  }
  if (path.isAbsolute(setting)) {
    return setting;
  }
  for (const folder of workspaceFolders) {
    const candidate = path.resolve(folder, setting);
    if (await isFile(candidate)) {
      return candidate;
    }
  }
  return undefined;
}

async function isFile(filePath: string): Promise<boolean> {
  try {
    return (await stat(filePath)).isFile();
  } catch {
    return false;
  }
}
