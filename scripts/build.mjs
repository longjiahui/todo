import { execFileSync } from "node:child_process";
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
} from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const isWindows = process.platform === "win32";
const version = JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version;
const targetDir = join(root, "target", "release");
const skillBinDir = join(root, "skill", "bin");
const releaseDir = join(root, "dist-release");

function run(command, args, cwd = root) {
  console.log(`\n$ ${command} ${args.join(" ")}`);
  execFileSync(command, args, { cwd, stdio: "inherit", shell: isWindows });
}

run("cargo", ["build", "--release", "-p", "todo-cli"]);
run("pnpm", ["--dir", "apps/desktop", "tauri", "build", "--bundles", "nsis"]);

// The skill is self-contained: CLI and desktop binaries live inside skill/bin/.
mkdirSync(skillBinDir, { recursive: true });
const names = isWindows
  ? [["todo.exe", "todo.exe"], ["todo-desktop.exe", "todo-desktop.exe"]]
  : [["todo", "todo"], ["todo-desktop", "todo-desktop"]];
for (const [src, dest] of names) {
  const from = join(targetDir, src);
  const to = join(skillBinDir, dest);
  if (!existsSync(from)) {
    throw new Error(`缺少构建产物：${from}`);
  }
  copyFileSync(from, to);
  if (!isWindows) chmodSync(to, 0o755);
  console.log(`已输出 ${to}`);
}

// Tauri NSIS installer.
const bundleDir = join(targetDir, "bundle", "nsis");
if (!existsSync(bundleDir)) {
  throw new Error(`缺少安装包目录：${bundleDir}`);
}
const installers = readdirSync(bundleDir).filter((name) => name.endsWith("-setup.exe"));
if (installers.length === 0) {
  throw new Error(`未找到 NSIS 安装包：${bundleDir}`);
}
mkdirSync(releaseDir, { recursive: true });
for (const name of installers) {
  const to = join(releaseDir, basename(name));
  copyFileSync(join(bundleDir, name), to);
  console.log(`已输出 ${to}`);
}
if (!installers.some((name) => name.includes(version))) {
  console.warn(`警告：安装包文件名未包含版本 ${version}`);
}
