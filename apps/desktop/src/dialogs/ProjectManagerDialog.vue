<script setup lang="ts">
import { nextTick, onMounted, ref } from "vue";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import { FolderOpen, MoreHorizontal, Pencil, Plus, RotateCcw, Trash2, X } from "@lucide/vue";
import { Scroll } from "@anfo/scroll-vue";
import { createDialogExpose, useDialogContext, type DialogExposed } from "@anfo/vite-dialogs-plugin/runtime";
import { dialogs } from "virtual:dialogs";
import { api, toTodoError } from "@/api";
import type { ProjectRecord } from "@/types";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Badge } from "@/components/ui/badge";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";

const props = withDefaults(
  defineProps<{
    projects: ProjectRecord[];
    currentProjectId: string | null;
    initialPanel?: "list" | "create";
    defaultProjectsDir: string;
  }>(),
  { initialPanel: "list" },
);

const { resolve } = useDialogContext<{ changed: boolean }>();
defineExpose<DialogExposed<{ changed: boolean }>>(createDialogExpose<{ changed: boolean }>());

const projects = ref<ProjectRecord[]>(props.projects.map((p) => ({ ...p })));
const showCreate = ref(false);
const newName = ref("");
const creating = ref(false);
const error = ref("");
const managerError = ref("");
const renameId = ref<string | null>(null);
const renameValue = ref("");
const renameBusy = ref(false);
const confirming = ref(false);
const changed = ref(false);
const renameEl = ref<{ $el?: HTMLInputElement } | null>(null);
const nameInputEl = ref<InstanceType<typeof Input> | null>(null);

onMounted(() => {
  showCreate.value = props.initialPanel === "create";
  if (showCreate.value) nextTick(focusNameInput);
});

function focusNameInput() {
  const el = nameInputEl.value?.$el as HTMLInputElement | undefined;
  el?.focus();
}

function finish() {
  resolve({ changed: changed.value });
}

function close() {
  if (creating.value || renameBusy.value || confirming.value) return;
  finish();
}

function onOpenChange(open: boolean) {
  if (!open) close();
}

function sanitizeFile(name: string): string {
  const cleaned = name
    .trim()
    .replace(/[<>:"/\\|?*\u0000-\u001f]/g, "-")
    .replace(/[. ]+$/g, "");
  return cleaned || "我的待办";
}
function joinPath(dir: string, file: string): string {
  const sep = dir.includes("\\") ? "\\" : "/";
  return `${dir.replace(/[\\/]+$/, "")}${sep}${file}`;
}
function ensureDb(path: string): string {
  return path.toLowerCase().endsWith(".db") ? path : `${path}.db`;
}

async function chooseNewLocation() {
  error.value = "";
  const name = newName.value.trim();
  if (!name) {
    error.value = "先填写项目名称";
    focusNameInput();
    return;
  }
  try {
    const picked = await saveDialog({
      title: "新建项目",
      defaultPath: joinPath(props.defaultProjectsDir, `${sanitizeFile(name)}.db`),
      filters: [{ name: "Todo 数据库", extensions: ["db"] }],
    });
    if (!picked || Array.isArray(picked)) return;
    const path = ensureDb(picked);
    creating.value = true;
    await api.createAndOpenProject(name, path);
    changed.value = true;
    finish();
  } catch (e) {
    error.value = toTodoError(e).message;
  } finally {
    creating.value = false;
  }
}

async function openExisting() {
  error.value = "";
  try {
    const picked = await openDialog({
      title: "打开 .db 文件",
      multiple: false,
      filters: [{ name: "Todo 数据库", extensions: ["db"] }],
    });
    if (!picked || Array.isArray(picked)) return;
    await api.openProjectPath(picked);
    changed.value = true;
    finish();
  } catch (e) {
    error.value = toTodoError(e).message;
  }
}

function setRenameEl(el: unknown) {
  renameEl.value = (el as { $el?: HTMLInputElement } | null) ?? null;
}
function startRename(p: ProjectRecord) {
  managerError.value = "";
  renameId.value = p.id;
  renameValue.value = p.name;
  nextTick(() => {
    const el = renameEl.value?.$el;
    el?.focus();
    el?.select();
  });
}
function cancelRename() {
  if (renameBusy.value) return;
  renameId.value = null;
}
async function saveRename(p: ProjectRecord) {
  if (renameBusy.value) return;
  managerError.value = "";
  const name = renameValue.value.trim();
  if (!name) {
    managerError.value = "项目名称不能为空";
    return;
  }
  if (name === p.name) {
    renameId.value = null;
    return;
  }
  renameBusy.value = true;
  try {
    const updated = await api.renameProject(p.id, name);
    const item = projects.value.find((x) => x.id === p.id);
    if (item) item.name = updated.name;
    renameId.value = null;
    changed.value = true;
  } catch (e) {
    managerError.value = toTodoError(e).message;
  } finally {
    renameBusy.value = false;
  }
}
function onRenameKey(e: KeyboardEvent, p: ProjectRecord) {
  if (e.key === "Enter") {
    e.preventDefault();
    void saveRename(p);
  } else if (e.key === "Escape") {
    e.preventDefault();
    e.stopPropagation();
    cancelRename();
  }
}

async function relocate(p: ProjectRecord) {
  managerError.value = "";
  try {
    const picked = await openDialog({
      title: `重新定位「${p.name}」`,
      multiple: false,
      filters: [{ name: "Todo 数据库", extensions: ["db"] }],
    });
    if (!picked || Array.isArray(picked)) return;
    const updated = await api.relocateProject(p.id, picked);
    const item = projects.value.find((x) => x.id === p.id);
    if (item) {
      item.path = updated.path;
      item.exists = updated.exists;
    }
    changed.value = true;
  } catch (e) {
    managerError.value = toTodoError(e).message;
  }
}

async function askConfirm(kind: "unregister" | "trash", project: ProjectRecord) {
  if (confirming.value) return;
  managerError.value = "";
  if (kind === "unregister" && project.isOpen) {
    managerError.value = "请先关闭这个项目的窗口，再移除登记。";
    return;
  }
  if (kind === "trash" && project.isOpen && project.id !== props.currentProjectId) {
    managerError.value = "这个项目正在另一个窗口中打开，请先关闭那个窗口，再删除文件。";
    return;
  }
  const isTrash = kind === "trash";
  const title = isTrash ? `把「${project.name}」移入回收站？` : `从列表移除「${project.name}」？`;
  const lines = isTrash
    ? [
        `项目：${project.name}`,
        `文件：${project.path}`,
        `共 ${project.total} 项任务，已完成 ${project.done} 项。`,
        "数据库文件将移入系统回收站，这个项目的窗口会关闭；需要时可以从回收站恢复文件。",
      ]
    : ["只会移除登记，不会删除文件：", project.path];
  const result = await dialogs.ConfirmDialog({
    title,
    lines,
    confirmLabel: isTrash ? "移入回收站" : "移除登记",
    danger: isTrash,
  });
  if (result.type !== "resolve" || !result.value) return;
  confirming.value = true;
  try {
    if (isTrash) await api.trashProject(project.id, project.name);
    else await api.unregisterProject(project.id);
    projects.value = projects.value.filter((item) => item.id !== project.id);
    changed.value = true;
    if (isTrash && project.id === props.currentProjectId) {
      finish();
    }
  } catch (e) {
    managerError.value = toTodoError(e).message;
  } finally {
    confirming.value = false;
  }
}

function fileName(path: string): string {
  return path.split(/[\\/]/).pop() || path;
}

function busy(): boolean {
  return creating.value || renameBusy.value || confirming.value;
}

function trashDisabled(p: ProjectRecord): boolean {
  return p.isOpen && p.id !== props.currentProjectId;
}
</script>

<template>
  <Dialog :open="true" @update:open="onOpenChange">
    <DialogContent :show-close-button="false" class="flex max-h-[calc(100vh-48px)] flex-col gap-0 overflow-hidden rounded-2xl p-0 ease-[var(--motion-ease-out)] sm:max-w-[760px]">
      <header class="flex flex-none items-start justify-between gap-3 border-b border-border/60 px-6 pt-5 pb-4">
        <div>
          <p class="text-[11px] font-medium text-muted-foreground">一个项目就是一个 .db 文件</p>
          <DialogTitle class="text-lg leading-6 font-semibold">项目</DialogTitle>
          <DialogDescription class="sr-only">管理已登记的项目：新建、打开、重命名、重新定位、移除登记或移入回收站。</DialogDescription>
        </div>
        <Button type="button" variant="ghost" size="icon-sm" class="size-8 shrink-0 text-muted-foreground" aria-label="关闭" :disabled="busy()" @click="close">
          <X class="size-4" aria-hidden="true" />
        </Button>
      </header>

      <Scroll class="flex min-h-0 flex-1 flex-col" viewport-class="px-6 py-4">
        <div v-if="error" class="motion-enter-fade mb-3 rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-[13px] font-medium text-destructive" role="alert">{{ error }}</div>
        <div v-if="managerError" class="motion-enter-fade mb-3 rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-[13px] font-medium text-destructive" role="alert">{{ managerError }}</div>

        <div v-if="showCreate">
          <h3 class="text-[15px] font-semibold">新建项目</h3>
          <label class="mt-3 flex flex-col gap-1.5">
            <span class="text-xs font-medium text-muted-foreground">项目名称</span>
            <Input
              ref="nameInputEl"
              v-model="newName"
              class="h-10 text-[15px] font-medium"
              type="text"
              maxlength="80"
              placeholder="例如：工作台"
              @keydown.enter.prevent="chooseNewLocation"
              @input="error = ''"
            />
          </label>
          <p class="mt-2 text-xs leading-6 text-muted-foreground">接下来选择保存位置，默认在应用数据目录的 TodoProjects 文件夹。不会覆盖已有文件。</p>
          <div class="mt-4 flex justify-end gap-2">
            <Button
              type="button"
              variant="outline"
              class="h-9"
              :disabled="creating"
              @click="
                showCreate = false;
                error = '';
              "
            >
              返回列表
            </Button>
            <Button type="button" class="h-9" :disabled="creating" @click="chooseNewLocation">
              {{ creating ? "创建中…" : "选择位置并创建" }}
            </Button>
          </div>
        </div>

        <template v-else>
          <div class="mb-3 flex flex-wrap items-center gap-2">
            <Button
              type="button"
              size="sm"
              class="h-9"
              @click="
                showCreate = true;
                error = '';
              "
            >
              <Plus class="size-4" aria-hidden="true" /> 新建项目（新窗口）
            </Button>
            <Button type="button" variant="outline" size="sm" class="h-9" @click="openExisting">
              <FolderOpen class="size-4" aria-hidden="true" /> 打开 .db…（新窗口）
            </Button>
            <span class="ml-auto text-xs text-muted-foreground">{{ projects.length }} 个登记项目</span>
          </div>

          <div v-if="!projects.length" class="rounded-xl border border-dashed border-border px-4 py-8 text-center text-[13.5px] text-muted-foreground">
            还没有项目。新建一个，或打开已有的 .db 文件。
          </div>

          <ul v-else class="divide-y divide-border/60">
            <li v-for="p in projects" :key="p.id" class="flex flex-col gap-2 py-3.5 first:pt-0 md:flex-row md:items-start md:justify-between md:gap-4">
              <div class="min-w-0 flex-1">
                <div v-if="renameId === p.id" class="flex items-center gap-1.5">
                  <Input
                    :ref="setRenameEl"
                    v-model="renameValue"
                    class="h-8 max-w-[260px] text-sm"
                    type="text"
                    maxlength="80"
                    aria-label="新项目名称"
                    :disabled="renameBusy"
                    @keydown="onRenameKey($event, p)"
                  />
                  <Button type="button" size="sm" class="h-8" :disabled="renameBusy" @click="saveRename(p)">保存</Button>
                  <Button type="button" variant="outline" size="sm" class="h-8" :disabled="renameBusy" @click="cancelRename">取消</Button>
                </div>
                <div v-else class="flex flex-wrap items-center gap-1.5">
                  <span class="text-[15px] font-medium break-words">{{ p.name }}</span>
                  <Badge v-if="p.id === props.currentProjectId" class="h-5 px-2 text-[10.5px]">当前窗口</Badge>
                  <Badge v-else-if="p.isOpen" variant="secondary" class="h-5 px-2 text-[10.5px]">已打开</Badge>
                  <Badge v-if="!p.exists" variant="destructive" class="h-5 bg-destructive/10 px-2 text-[10.5px] text-destructive">文件丢失</Badge>
                </div>
                <div class="mt-1 truncate font-mono text-[11.5px] text-muted-foreground" :title="p.path">{{ p.path }}</div>
                <div class="mt-0.5 text-xs text-muted-foreground">
                  <template v-if="p.exists">共 {{ p.total }} 项 · 已完成 {{ p.done }} 项 · {{ fileName(p.path) }}</template>
                  <template v-else>文件不存在，可重新定位或移除登记</template>
                </div>
                <p v-if="p.isOpen" class="mt-1 text-[11.5px] text-muted-foreground">先关闭这个项目的窗口，再移除登记。</p>
                <p v-if="trashDisabled(p)" class="mt-1 text-[11.5px] text-muted-foreground">这个项目正在另一个窗口中打开，请先关闭那个窗口，再删除文件。</p>
              </div>

              <div class="flex shrink-0 flex-wrap items-center gap-1 md:justify-end">
                <Button type="button" variant="ghost" size="sm" class="h-8 text-muted-foreground" :disabled="renameId === p.id" @click="startRename(p)">
                  <Pencil class="size-3.5" aria-hidden="true" /> 重命名
                </Button>
                <DropdownMenu>
                  <DropdownMenuTrigger as-child>
                    <Button type="button" variant="ghost" size="icon-sm" class="size-8 text-muted-foreground" :aria-label="`${p.name} 的更多操作`" :disabled="renameId === p.id">
                      <MoreHorizontal class="size-4" aria-hidden="true" />
                    </Button>
                  </DropdownMenuTrigger>
                  <DropdownMenuContent align="end" class="w-44">
                    <DropdownMenuItem v-if="!p.exists" @select="relocate(p)">
                      <RotateCcw class="size-4" aria-hidden="true" /> 重新定位…
                    </DropdownMenuItem>
                    <DropdownMenuItem :disabled="p.isOpen" :title="p.isOpen ? '先关闭这个项目的窗口' : '只移除登记，不删除文件'" @select="askConfirm('unregister', p)">
                      移除登记
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem
                      :class="cn('text-destructive focus:bg-destructive/10 focus:text-destructive')"
                      :disabled="trashDisabled(p)"
                      :title="trashDisabled(p) ? '请先关闭那个项目窗口' : '把数据库文件移入回收站'"
                      @select="askConfirm('trash', p)"
                    >
                      <Trash2 class="size-4" aria-hidden="true" /> 移入回收站…
                    </DropdownMenuItem>
                  </DropdownMenuContent>
                </DropdownMenu>
              </div>
            </li>
          </ul>

          <p class="mt-3 border-t border-border/60 pt-3 text-xs leading-6 text-muted-foreground">
            重命名只改显示名称，不会重命名文件。移除登记不删除文件；移入回收站可从系统回收站恢复。删除在另一窗口打开的项目前，要先处理那个窗口。
          </p>
        </template>
      </Scroll>
    </DialogContent>
  </Dialog>
</template>
