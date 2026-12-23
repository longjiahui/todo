import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, copyFileSync, chmodSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const isWindows = process.platform === "win32";
const binDir = join(root, "bin");
const targetDir = join(root, "target", "release");

function run(command, args, cwd = root) {
  console.log(`\n$ ${command} ${args.join(" ")}`);
  execFileSync(command, args, { cwd, stdio: "inherit", shell: isWindows });
}

run("cargo", ["build", "--release", "-p", "todo-cli"]);
run("pnpm", ["--dir", "apps/desktop", "tauri", "build", "--no-bundle"]);

mkdirSync(binDir, { recursive: true });
const names = isWindows ? [["todo.exe", "todo.exe"], ["todo-desktop.exe", "todo-desktop.exe"]] : [["todo", "todo"], ["todo-desktop", "todo-desktop"]];
for (const [src, dest] of names) {
  const from = join(targetDir, src);
  const to = join(binDir, dest);
  if (!existsSync(from)) {
    throw new Error(`缺少构建产物：${from}`);
  }
  copyFileSync(from, to);
  if (!isWindows) chmodSync(to, 0o755);
  console.log(`已输出 ${to}`);
}
