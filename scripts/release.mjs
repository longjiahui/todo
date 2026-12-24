import AdmZip from "adm-zip";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const skipBuild = process.argv.includes("--skip-build");

function fail(message) {
  console.error(`发布失败：${message}`);
  process.exit(1);
}

function readJson(path) {
  return JSON.parse(readFileSync(path, "utf8"));
}

function workspaceCargoVersion() {
  const text = readFileSync(join(root, "Cargo.toml"), "utf8");
  const block = /\[workspace\.package\]([\s\S]*?)(?:\r?\n\[|$)/.exec(text)?.[1];
  return block ? /^\s*version\s*=\s*"([^"]+)"/m.exec(block)?.[1] : undefined;
}

// 1. Version consistency: root package.json is the source of truth.
const version = readJson(join(root, "package.json")).version;
if (!version) fail("package.json 缺少 version");

const versions = {
  "package.json": version,
  "Cargo.toml": workspaceCargoVersion(),
  "apps/desktop/package.json": readJson(join(root, "apps/desktop/package.json")).version,
  "apps/desktop/src-tauri/tauri.conf.json": readJson(
    join(root, "apps/desktop/src-tauri/tauri.conf.json"),
  ).version,
};
const mismatches = Object.entries(versions).filter(([, value]) => value !== version);
if (mismatches.length > 0) {
  const detail = Object.entries(versions)
    .map(([file, value]) => `${file}=${value ?? "缺失"}`)
    .join(", ");
  fail(`版本不一致（基准 package.json=${version}）：${detail}`);
}
console.log(`版本校验通过：${version}`);

// 2. Build binaries and installer unless --skip-build.
if (!skipBuild) {
  execFileSync(process.execPath, [join(root, "scripts", "build.mjs")], {
    cwd: root,
    stdio: "inherit",
  });
}

const binaries = ["todo.exe", "todo-desktop.exe"];
for (const name of binaries) {
  const path = join(root, "skill", "bin", name);
  if (!existsSync(path)) {
    fail(`缺少构建产物 ${relative(root, path)}（当前发布包仅支持 Windows x64，请先在 Windows 上构建）`);
  }
}

const releaseDir = join(root, "dist-release");
const installerName = `TodoToday_${version}_x64-setup.exe`;
const installerPath = join(releaseDir, installerName);
if (!existsSync(installerPath)) {
  fail(`缺少安装包 ${relative(root, installerPath)}（请先运行 pnpm build）`);
}

// 3. Stage todo/ (the top-level directory name is the skill id).
const stageName = `todo-v${version}-windows-x64`;
const stageDir = join(releaseDir, stageName);
const skillOut = join(stageDir, "todo");
rmSync(stageDir, { recursive: true, force: true });
mkdirSync(join(skillOut, "scripts"), { recursive: true });
mkdirSync(join(skillOut, "bin"), { recursive: true });

const entries = [
  [join(root, "skill", "SKILL.md"), "todo/SKILL.md"],
  [join(root, "skill", "REFERENCE.md"), "todo/REFERENCE.md"],
  [join(root, "skill", "INSTALL.md"), "todo/INSTALL.md"],
  [join(root, "skill", "scripts", "todo.sh"), "todo/scripts/todo.sh"],
  [join(root, "skill", "bin", "todo.exe"), "todo/bin/todo.exe"],
  [join(root, "skill", "bin", "todo-desktop.exe"), "todo/bin/todo-desktop.exe"],
];
for (const [source, dest] of entries) {
  if (!existsSync(source)) fail(`缺少打包源文件：${relative(root, source)}`);
  copyFileSync(source, join(skillOut, dest.replace(/^todo\//, "")));
}

// 4. Zip with stable entry names and verify the layout.
const zip = new AdmZip();
for (const [source, dest] of entries) {
  zip.addFile(dest, readFileSync(source));
}
const zipName = `${stageName}.zip`;
const zipPath = join(releaseDir, zipName);
rmSync(zipPath, { force: true });
mkdirSync(releaseDir, { recursive: true });
zip.writeZip(zipPath);

const actualEntries = new AdmZip(zipPath).getEntries().map((entry) => entry.entryName);
const expectedEntries = entries.map(([, dest]) => dest);
for (const dest of expectedEntries) {
  if (!actualEntries.includes(dest)) fail(`zip 中缺少条 ${dest}`);
}
for (const entry of actualEntries) {
  if (!entry.startsWith("todo/")) fail(`zip 顶层目录必须叫 todo/，发现 ${entry}`);
}

// 5. SHA256SUMS.txt (skill zip + desktop installer).
const lines = [];
for (const [path, name] of [
  [zipPath, zipName],
  [installerPath, installerName],
]) {
  const sha256 = createHash("sha256").update(readFileSync(path)).digest("hex");
  lines.push(`${sha256}  ${name}`);
  console.log(`已生成 ${relative(root, path)}（sha256 ${sha256}）`);
}
const sumsPath = join(releaseDir, "SHA256SUMS.txt");
writeFileSync(sumsPath, `${lines.join("\n")}\n`);
console.log(`已生成 ${relative(root, sumsPath)}`);
