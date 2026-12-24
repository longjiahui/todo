import { execFileSync } from "node:child_process";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");

function run(command, args, cwd = root) {
  console.log(`\n$ ${command} ${args.join(" ")}`);
  execFileSync(command, args, { cwd, stdio: "inherit", shell: process.platform === "win32" });
}

run("cargo", ["fmt", "--all", "--", "--check"]);
run("cargo", ["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"]);
run("cargo", ["test", "--workspace"]);
run("node", ["scripts/skill-check.mjs"]);
run("node", ["--test", "scripts/skill.test.mjs"]);
run("pnpm", ["--dir", "apps/desktop", "test"]);
run("pnpm", ["--dir", "apps/desktop", "build"]);
console.log("\n验证通过。");
