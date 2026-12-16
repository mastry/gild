import { stat } from "node:fs/promises";
import * as path from "node:path";

export interface ResolveOptions {
  /** The `gild.path` setting. */
  configured: string | null | undefined;
  workspaceFolders: readonly string[];
  /** Whether the workspace is trusted. Relative paths are only resolved if so. */
  trusted: boolean;
  /** The PATH environment variable. */
  pathEnv: string | undefined;
  platform: NodeJS.Platform;
  /** Windows executable extensions (PATHEXT). */
  pathExt?: string;
  isFile?: (filePath: string) => Promise<boolean>;
}

export type Resolution =
  | { kind: "found"; command: string }
  | { kind: "not-found"; reason: string };

/**
 * Resolves the gild executable to an absolute path.
 *
 * - No setting: `gild`, looked up on the PATH. Relative PATH entries are
 *   skipped, and the current directory is never searched, so a workspace
 *   can't plant its own `gild` (Windows otherwise checks the current
 *   directory first).
 * - An absolute path: used as is.
 * - A relative path: resolved against the workspace folders, but only in a
 *   trusted workspace.
 */
export async function resolveGildCommand(
  options: ResolveOptions,
): Promise<Resolution> {
  const isFile = options.isFile ?? fileExists;
  const setting = options.configured?.trim();

  if (!setting) {
    const found = await findOnPath("gild", options, isFile);
    return found
      ? { kind: "found", command: found }
      : {
          kind: "not-found",
          reason:
            'Could not find gild on the PATH. Install it, or set "gild.path" to the gild executable.',
        };
  }

  if (path.isAbsolute(setting)) {
    return { kind: "found", command: setting };
  }

  if (!options.trusted) {
    return {
      kind: "not-found",
      reason: `"gild.path" is the relative path "${setting}", which isn't resolved in an untrusted workspace. Trust the workspace, or use an absolute path.`,
    };
  }
  for (const folder of options.workspaceFolders) {
    const candidate = path.resolve(folder, setting);
    if (await isFile(candidate)) {
      return { kind: "found", command: candidate };
    }
  }
  return {
    kind: "not-found",
    reason: `Could not find "${setting}" (from "gild.path") in any workspace folder.`,
  };
}

async function findOnPath(
  name: string,
  options: ResolveOptions,
  isFile: (filePath: string) => Promise<boolean>,
): Promise<string | undefined> {
  const windows = options.platform === "win32";
  const pathApi = windows ? path.win32 : path.posix;
  const dirs = (options.pathEnv ?? "")
    .split(windows ? ";" : ":")
    .map((dir) => dir.trim().replace(/^"(.*)"$/, "$1"))
    .filter((dir) => dir && pathApi.isAbsolute(dir));
  const extensions = windows
    ? (options.pathExt || ".COM;.EXE;.BAT;.CMD")
        .split(";")
        .filter(Boolean)
    : [""];

  for (const dir of dirs) {
    for (const ext of extensions) {
      const candidate = pathApi.join(dir, name + ext);
      if (await isFile(candidate)) {
        return candidate;
      }
    }
  }
  return undefined;
}

async function fileExists(filePath: string): Promise<boolean> {
  try {
    return (await stat(filePath)).isFile();
  } catch {
    return false;
  }
}
