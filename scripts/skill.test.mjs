import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, existsSync, linkSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const launcherSource = join(root, "skill", "scripts", "todo.sh");
const binName = process.platform === "win32" ? "todo.exe" : "todo";

function tempDir(t, prefix) {
  const dir = mkdtempSync(join(tmpdir(), prefix));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  return dir;
}

/** A temp skill directory with its own copy of the launcher. */
function makeSkill(t, base) {
  const skill = join(base, "todo-skill");
  mkdirSync(join(skill, "scripts"), { recursive: true });
  copyFileSync(launcherSource, join(skill, "scripts", "todo.sh"));
  return skill;
}

/** Hard-link (or copy) the current node binary as a runnable fake todo binary. */
function placeNodeBinary(dest) {
  mkdirSync(dirname(dest), { recursive: true });
  try {
    linkSync(process.execPath, dest);
  } catch {
    copyFileSync(process.execPath, dest);
  }
  if (process.platform !== "win32") chmodSync(dest, 0o755);
}

function runLauncher(skill, args, envOverrides = {}) {
  const env = { ...process.env, ...envOverrides };
  for (const [key, value] of Object.entries(envOverrides)) {
    if (value === undefined) delete env[key];
  }
  return spawnSync("sh", [join(skill, "scripts", "todo.sh"), ...args], {
    cwd: skill,
    env,
    encoding: "utf8",
  });
}

function singleJsonLine(text) {
  assert.equal(text.trimEnd().split(/\r?\n/).length, 1, `expected one line, got: ${text}`);
  return JSON.parse(text);
}

function pathWithoutTodo() {
  const names =
    process.platform === "win32" ? ["todo.exe", "todo.cmd", "todo.bat", "todo"] : ["todo"];
  const entries = (process.env.PATH ?? "").split(delimiter);
  return entries.filter((entry) => entry && !names.some((name) => existsSync(join(entry, name)))).join(delimiter);
}

test("TODO_BIN wins over bundled binary and passes through stdio and exit code", (t) => {
  const base = tempDir(t, "todo-launcher-");
  const skill = makeSkill(t, base);
  placeNodeBinary(join(skill, "bin", binName));

  const result = runLauncher(
    skill,
    ["-e", "process.stdout.write('{\"ok\":true}\\n'); process.stderr.write('note\\n'); process.exit(7)"],
    { TODO_BIN: process.execPath },
  );
  assert.equal(result.status, 7);
  assert.equal(result.stdout, '{"ok":true}\n');
  assert.equal(result.stderr, "note\n");
});

test("skill-local bin is used before skill/../bin and PATH", (t) => {
  const base = tempDir(t, "todo-launcher-");
  const skill = makeSkill(t, base);
  placeNodeBinary(join(skill, "bin", binName));
  placeNodeBinary(join(base, "bin", binName));

  const result = runLauncher(skill, ["-e", "console.log(11)"], {
    TODO_BIN: undefined,
    PATH: pathWithoutTodo(),
  });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout.trim(), "11");
});

test("fallback order after skill/bin is skill/../bin then PATH", (t) => {
  const base = tempDir(t, "todo-launcher-");
  const skill = makeSkill(t, base);
  placeNodeBinary(join(base, "bin", binName));

  let result = runLauncher(skill, ["-e", "console.log(22)"], {
    TODO_BIN: undefined,
    PATH: pathWithoutTodo(),
  });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout.trim(), "22");

  rmSync(join(base, "bin"), { recursive: true, force: true });
  const pathDir = join(base, "path-bin");
  placeNodeBinary(join(pathDir, binName));
  result = runLauncher(skill, ["-e", "console.log(33)"], {
    TODO_BIN: undefined,
    PATH: `${pathDir}${delimiter}${pathWithoutTodo()}`,
  });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout.trim(), "33");
});

test("missing TODO_BIN fails with BINARY_NOT_FOUND and does not fall back", (t) => {
  const base = tempDir(t, "todo-launcher-");
  const skill = makeSkill(t, base);
  placeNodeBinary(join(skill, "bin", binName));
  const missing = join(base, "missing.exe");

  const result = runLauncher(skill, ["--help"], { TODO_BIN: missing });
  assert.equal(result.status, 5);
  assert.equal(result.stdout, "");
  const error = singleJsonLine(result.stderr);
  assert.equal(error.ok, false);
  assert.equal(error.error.code, "BINARY_NOT_FOUND");
  assert.deepEqual(error.error.details.searched, [`TODO_BIN=${missing}`]);
});

test("no binary anywhere reports single-line JSON on stderr and exits 5", (t) => {
  const base = tempDir(t, "todo-launcher-");
  const skill = makeSkill(t, base);

  const result = runLauncher(skill, ["today"], {
    TODO_BIN: undefined,
    PATH: pathWithoutTodo(),
  });
  assert.equal(result.status, 5);
  assert.equal(result.stdout, "");
  const error = singleJsonLine(result.stderr);
  assert.equal(error.ok, false);
  assert.equal(error.error.code, "BINARY_NOT_FOUND");
  assert.ok(Array.isArray(error.error.details.searched));
  assert.ok(error.error.details.searched.includes(`PATH:${binName}`));
  assert.ok(error.error.details.searched.some((item) => item.endsWith(`../bin/${binName}`)));
});
