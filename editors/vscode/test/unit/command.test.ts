import { test } from "node:test";
import assert from "node:assert/strict";
import { resolveGildCommand, type ResolveOptions } from "../../src/command.ts";

function options(files: string[], overrides: Partial<ResolveOptions> = {}): ResolveOptions {
  const set = new Set(files);
  return {
    configured: undefined,
    workspaceFolders: ["/work/repo"],
    trusted: true,
    pathEnv: "/usr/local/bin:/usr/bin",
    platform: "darwin",
    isFile: async (p) => set.has(p),
    ...overrides,
  };
}

test("no setting: finds gild on PATH as an absolute path", async () => {
  assert.deepEqual(await resolveGildCommand(options(["/usr/bin/gild"])), {
    kind: "found",
    command: "/usr/bin/gild",
  });
});

test("no setting: skips relative and empty PATH entries", async () => {
  const result = await resolveGildCommand(
    options(["/work/repo/gild", "bin/gild"], { pathEnv: ".::bin:/usr/bin" }),
  );
  assert.equal(result.kind, "not-found");
});

test("no setting: Windows uses PATHEXT and never the current directory", async () => {
  const result = await resolveGildCommand(
    options(["C:\\tools\\gild.EXE", "gild.exe"], {
      platform: "win32",
      pathEnv: '.;"C:\\tools"',
      pathExt: ".COM;.EXE",
    }),
  );
  assert.deepEqual(result, { kind: "found", command: "C:\\tools\\gild.EXE" });
});

test("absolute setting is used as is", async () => {
  assert.deepEqual(await resolveGildCommand(options([], { configured: "/opt/gild", trusted: false })), {
    kind: "found",
    command: "/opt/gild",
  });
});

test("relative setting resolves against workspace folders when trusted", async () => {
  assert.deepEqual(
    await resolveGildCommand(options(["/work/repo/target/gild"], { configured: "target/gild" })),
    { kind: "found", command: "/work/repo/target/gild" },
  );
});

test("relative setting is refused in an untrusted workspace", async () => {
  const result = await resolveGildCommand(
    options(["/work/repo/target/gild"], { configured: "target/gild", trusted: false }),
  );
  assert.equal(result.kind, "not-found");
});
