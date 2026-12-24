import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const skillDir = join(root, "skill");
const problems = [];

function check(condition, message) {
  if (!condition) problems.push(message);
}

function read(path) {
  return readFileSync(path, "utf8");
}

const skillMdPath = join(skillDir, "SKILL.md");
const referencePath = join(skillDir, "REFERENCE.md");
const installPath = join(skillDir, "INSTALL.md");
const launcherPath = join(skillDir, "scripts", "todo.sh");

for (const path of [skillMdPath, referencePath, installPath, launcherPath]) {
  check(existsSync(path) && statSync(path).isFile(), `缺少技能文件：${relative(root, path)}`);
}

if (problems.length === 0) {
  const skillMd = read(skillMdPath);
  const reference = read(referencePath);
  const install = read(installPath);
  const launcher = read(launcherPath);

  // Frontmatter
  const frontmatter = /^---\r?\n([\s\S]*?)\r?\n---\r?\n/.exec(skillMd);
  check(Boolean(frontmatter), "skill/SKILL.md 缺少 frontmatter");
  if (frontmatter) {
    check(/^name:\s*todo\s*$/m.test(frontmatter[1]), "frontmatter 的 name 必须是 todo");
    const description = /^description:\s*(.+)$/m.exec(frontmatter[1])?.[1]?.trim() ?? "";
    check(description.length >= 20, "frontmatter 的 description 缺失或过短");
  }

  // Relative markdown links must stay inside the skill directory and exist.
  const markdownFiles = [skillMdPath, referencePath, installPath];
  const linkPattern = /\[[^\]]*\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g;
  for (const file of markdownFiles) {
    const text = read(file);
    for (const match of text.matchAll(linkPattern)) {
      const raw = match[1].replace(/^<|>$/g, "");
      if (/^(https?:|mailto:|#)/.test(raw)) continue;
      const target = resolve(dirname(file), raw.split("#")[0]);
      const rel = relative(skillDir, target);
      check(
        !rel.startsWith("..") && !isAbsolute(rel),
        `${relative(root, file)} 的链接指向技能目录之外：${raw}`,
      );
      check(existsSync(target), `${relative(root, file)} 的链接目标不存在：${raw}`);
    }
  }

  // Launcher syntax
  try {
    execFileSync("sh", ["-n", launcherPath], { stdio: "pipe" });
  } catch (error) {
    problems.push(`skill/scripts/todo.sh 语法检查失败：${error.stderr?.toString().trim() || error.message}`);
  }

  // No source-repo leftovers in shipped skill files.
  const forbidden = [".opencode/skills", "pnpm build", "项目仓库位于工作区", "todo.mjs", "../bin"];
  for (const [name, text] of [
    ["skill/SKILL.md", skillMd],
    ["skill/REFERENCE.md", reference],
    ["skill/INSTALL.md", install],
    ["skill/scripts/todo.sh", launcher],
  ]) {
    for (const needle of forbidden) {
      check(!text.includes(needle), `${name} 不应包含 "${needle}"`);
    }
  }

  // CLI subcommands vs SKILL command table vs REFERENCE headings (both directions).
  let cliCommands = [];
  try {
    const help = execFileSync(
      "cargo",
      ["run", "--quiet", "-p", "todo-cli", "--", "--help"],
      { cwd: root, encoding: "utf8" },
    );
    cliCommands = parseCliCommands(help);
  } catch (error) {
    problems.push(`无法运行 CLI --help：${error.message}`);
  }

  const skillCommands = parseSkillCommands(skillMd);
  const referenceCommands = parseReferenceCommands(reference);

  compare("CLI --help 与 skill/SKILL.md 命令表", cliCommands, skillCommands);
  compare("CLI --help 与 skill/REFERENCE.md 命令小节", cliCommands, referenceCommands);
}

function parseCliCommands(help) {
  const lines = help.split(/\r?\n/);
  const start = lines.findIndex((line) => line.trim() === "Commands:");
  if (start < 0) return [];
  const commands = [];
  for (let i = start + 1; i < lines.length; i++) {
    const line = lines[i];
    if (!line.trim()) {
      if (commands.length > 0) break;
      continue;
    }
    const match = /^ {2}([a-z][a-z0-9-]*)\b/.exec(line);
    if (match) commands.push(match[1]);
  }
  return commands;
}

function parseSkillCommands(md) {
  const section = md.split(/^## 命令速查\s*$/m)[1]?.split(/^## /m)[0] ?? "";
  const commands = [];
  for (const line of section.split(/\r?\n/)) {
    const match = /^\|\s*`([a-z][a-z0-9-]*)/.exec(line);
    if (match) commands.push(match[1]);
  }
  return commands;
}

function parseReferenceCommands(md) {
  const section = md.split(/^## 3\. 命令与返回\s*$/m)[1]?.split(/^## 4\./m)[0] ?? "";
  const commands = [];
  for (const line of section.split(/\r?\n/)) {
    const match = /^###\s+(.+?)\s*$/.exec(line);
    if (!match) continue;
    for (const part of match[1].split(/\s*\/\s*/)) {
      if (/^[a-z][a-z0-9-]*$/.test(part)) commands.push(part);
    }
  }
  return commands;
}

function compare(label, actual, expected) {
  const actualSet = new Set(actual);
  const expectedSet = new Set(expected);
  for (const name of expectedSet) {
    check(actualSet.has(name), `${label}：缺少命令 ${name}`);
  }
  for (const name of actualSet) {
    check(expectedSet.has(name), `${label}：多出命令 ${name}`);
  }
}

if (problems.length > 0) {
  console.error("技能检查失败：");
  for (const problem of problems) console.error(`- ${problem}`);
  process.exit(1);
}
console.log("技能检查通过。");
