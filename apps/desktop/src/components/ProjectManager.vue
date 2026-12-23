<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import { FolderOpen, Pencil, Plus, RotateCcw, Trash2, X } from "lucide-vue-next";
import { api, toTodoError } from "../api";
import type { ProjectRecord } from "../types";
import ConfirmModal from "./ConfirmModal.vue";

const props = defineProps<{
  open: boolean;
  projects: ProjectRecord[];
  currentProjectId: string | null;
  initialPanel?: "list" | "create";
  defaultProjectsDir: string;
}>();

const emit = defineEmits<{ (e: "close"): void; (e: "changed"): void }>();

const showCreate = ref(false);
const newName = ref("");
const creating = ref(false);
const error = ref("");
const managerError = ref("");
const renameId = ref<string | null>(null);
const renameValue = ref("");
const renameBusy = ref(false);
const renameEl = ref<HTMLInputElement | null>(null);
const nameInputEl = ref<HTMLInputElement | null>(null);
const confirm = ref<{ kind: "unregister" | "trash"; project: ProjectRecord } | null>(null);
const confirmBusy = ref(false);
const confirmError = ref("");

const confirmTitle = computed(() => {
  if (!confirm.value) return "";
  return confirm.value.kind === "unregister" ? `从列表移除「${confirm.value.project.name}」？` : `把「${confirm.value.project.name}」移入回收站？`;
});
const confirmLines = computed(() => {
  if (!confirm.value) return [];
  const p = confirm.value.project;
  if (confirm.value.kind === "unregister") {
    return ["只会移除登记，不会删除文件：", p.path];
  }
  return [
    `项目：${p.name}`,
    `文件：${p.path}`,
    `共 ${p.total} 项任务，已完成 ${p.done} 项。`,
    "数据库文件将移入系统回收站，这个项目的窗口会关闭；需要时可以从回收站恢复文件。",
  ];
});
const confirmLabel = computed(() => (confirm.value?.kind === "unregister" ? "移除登记" : "移入回收站"));

function reset() {
  error.value = "";
  managerError.value = "";
  confirmError.value = "";
  confirm.value = null;
  renameId.value = null;
  creating.value = false;
  renameBusy.value = false;
  confirmBusy.value = false;
}
function initPanel(panel: "list" | "create") {
  reset();
  showCreate.value = panel === "create";
  if (panel === "create") nextTick(() => nameInputEl.value?.focus());
}

watch(
  () => [props.open, props.initialPanel] as const,
  ([isOpen, panel]) => {
    if (isOpen) initPanel(panel || "list");
  },
  { immediate: true },
);

function close() {
  if (creating.value || renameBusy.value || confirmBusy.value) return;
  if (confirm.value) {
    confirm.value = null;
    confirmError.value = "";
    return;
  }
  emit("close");
}
function onKey(e: KeyboardEvent) {
  if (e.key === "Escape" && props.open && !confirm.value) {
    e.preventDefault();
    close();
  }
}
onMounted(() => window.addEventListener("keydown", onKey));
onBeforeUnmount(() => window.removeEventListener("keydown", onKey));

function sanitizeFile(name: string): string {
  const cleaned = name.trim().replace(/[<>:"/\\|?*\u0000-\u001f]/g, "-").replace(/[. ]+$/g, "");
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
    nameInputEl.value?.focus();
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
    showCreate.value = false;
    newName.value = "";
    emit("changed");
    emit("close");
  } catch (e) {
    error.value = toTodoError(e).message;
  } finally {
    creating.value = false;
  }
}

async function openExisting() {
  error.value = "";
  try {
    const picked = await openDialog({ title: "打开 .db 文件", multiple: false, filters: [{ name: "Todo 数据库", extensions: ["db"] }] });
    if (!picked || Array.isArray(picked)) return;
    await api.openProjectPath(picked);
    emit("changed");
    emit("close");
  } catch (e) {
    error.value = toTodoError(e).message;
  }
}

function setRenameEl(el: unknown) {
  renameEl.value = (el as HTMLInputElement | null) ?? null;
}
function startRename(p: ProjectRecord) {
  managerError.value = "";
  renameId.value = p.id;
  renameValue.value = p.name;
  nextTick(() => {
    renameEl.value?.focus();
    renameEl.value?.select();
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
    await api.renameProject(p.id, name);
    renameId.value = null;
    emit("changed");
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
    cancelRename();
  }
}

function askUnregister(p: ProjectRecord) {
  if (p.isOpen) {
    managerError.value = "请先关闭这个项目的窗口，再移除登记。";
    return;
  }
  managerError.value = "";
  confirmError.value = "";
  confirm.value = { kind: "unregister", project: p };
}
function askTrash(p: ProjectRecord) {
  if (p.isOpen && p.id !== props.currentProjectId) {
    managerError.value = "这个项目正在另一个窗口中打开，请先关闭那个窗口，再删除文件。";
    return;
  }
  managerError.value = "";
  confirmError.value = "";
  confirm.value = { kind: "trash", project: p };
}
async function relocate(p: ProjectRecord) {
  managerError.value = "";
  try {
    const picked = await openDialog({ title: `重新定位「${p.name}」`, multiple: false, filters: [{ name: "Todo 数据库", extensions: ["db"] }] });
    if (!picked || Array.isArray(picked)) return;
    await api.relocateProject(p.id, picked);
    emit("changed");
  } catch (e) {
    managerError.value = toTodoError(e).message;
  }
}
async function runConfirm() {
  if (!confirm.value || confirmBusy.value) return;
  confirmError.value = "";
  confirmBusy.value = true;
  const { kind, project } = confirm.value;
  try {
    if (kind === "unregister") {
      await api.unregisterProject(project.id);
    } else {
      await api.trashProject(project.id, project.name);
    }
    confirm.value = null;
    emit("changed");
    if (kind === "trash" && project.id === props.currentProjectId) {
      // the backend closes this window shortly
      return;
    }
  } catch (e) {
    confirmError.value = toTodoError(e).message;
  } finally {
    confirmBusy.value = false;
  }
}

function fileName(path: string): string {
  return path.split(/[\\/]/).pop() || path;
}
</script>

<template>
  <div v-if="open" class="modal-backdrop" @mousedown.self="close">
    <section class="modal manager-modal" role="dialog" aria-modal="true" aria-labelledby="manager-title">
      <header class="modal-head">
        <div>
          <p class="eyebrow">一个项目就是一个 .db 文件</p>
          <h2 id="manager-title">项目</h2>
        </div>
        <button type="button" class="modal-x" aria-label="关闭" :disabled="creating || renameBusy" @click="close"><X :size="20" :stroke-width="2.4" /></button>
      </header>
      <div class="modal-body">
        <div v-if="error" class="error-banner" role="alert">{{ error }}</div>
        <div v-if="managerError" class="error-banner" role="alert">{{ managerError }}</div>

        <div v-if="showCreate" class="create-panel">
          <div class="create-title">新建项目</div>
          <label class="field">
            <span class="field-label">项目名称</span>
            <input ref="nameInputEl" v-model="newName" class="text-input" type="text" maxlength="80" placeholder="例如：工作台" @keydown.enter.prevent="chooseNewLocation" @input="error = ''" />
          </label>
          <p class="field-hint">接下来选择保存位置，默认在应用数据目录的 TodoProjects 文件夹。不会覆盖已有文件。</p>
          <div class="create-actions">
            <button type="button" class="ghost-btn bordered" :disabled="creating" @click="showCreate = false; error = ''">返回列表</button>
            <button type="button" class="primary-btn" :disabled="creating" @click="chooseNewLocation">{{ creating ? "创建中…" : "选择位置并创建" }}</button>
          </div>
        </div>

        <template v-else>
          <div class="manager-tools">
            <button type="button" class="primary-btn" @click="showCreate = true; error = ''"><Plus :size="16" :stroke-width="2.8" aria-hidden="true" /> 新建项目（新窗口）</button>
            <button type="button" class="ghost-btn bordered" @click="openExisting"><FolderOpen :size="16" :stroke-width="2.2" aria-hidden="true" /> 打开 .db…（新窗口）</button>
            <span class="tools-note">{{ projects.length }} 个登记项目</span>
          </div>
          <div v-if="!projects.length" class="manager-empty">还没有项目。新建一个，或打开已有的 .db 文件。</div>
          <ul v-else class="project-list">
            <li v-for="p in projects" :key="p.id" class="project-item">
              <div class="project-item-main">
                <div v-if="renameId === p.id" class="rename-row">
                  <input :ref="setRenameEl" v-model="renameValue" class="text-input compact" type="text" maxlength="80" aria-label="新项目名称" :disabled="renameBusy" @keydown="onRenameKey($event, p)" />
                  <button type="button" class="mini-btn solid" :disabled="renameBusy" @click="saveRename(p)">保存</button>
                  <button type="button" class="mini-btn" :disabled="renameBusy" @click="cancelRename">取消</button>
                </div>
                <div v-else class="item-title-row">
                  <span class="item-name">{{ p.name }}</span>
                  <span v-if="p.id === currentProjectId" class="state-badge current">当前窗口</span>
                  <span v-else-if="p.isOpen" class="state-badge">已打开</span>
                  <span v-if="!p.exists" class="state-badge missing">文件丢失</span>
                </div>
                <div class="item-path" :title="p.path">{{ p.path }}</div>
                <div class="item-stats">
                  <template v-if="p.exists">共 {{ p.total }} 项 · 已完成 {{ p.done }} 项 · {{ fileName(p.path) }}</template>
                  <template v-else>文件不存在，可重新定位或移除登记</template>
                </div>
              </div>
              <div class="project-actions">
                <button type="button" class="mini-btn" :disabled="renameId === p.id" @click="startRename(p)"><Pencil :size="13" :stroke-width="2.3" aria-hidden="true" /> 重命名</button>
                <button v-if="!p.exists" type="button" class="mini-btn" @click="relocate(p)"><RotateCcw :size="13" :stroke-width="2.3" aria-hidden="true" /> 重新定位…</button>
                <button type="button" class="mini-btn" :disabled="p.isOpen" :title="p.isOpen ? '先关闭这个项目的窗口' : '只移除登记，不删除文件'" @click="askUnregister(p)">移除登记</button>
                <button type="button" class="mini-btn danger" :disabled="p.isOpen && p.id !== currentProjectId" :title="p.isOpen && p.id !== currentProjectId ? '请先关闭那个项目窗口' : '把数据库文件移入回收站'" @click="askTrash(p)"><Trash2 :size="13" :stroke-width="2.3" aria-hidden="true" /> 移入回收站…</button>
              </div>
            </li>
          </ul>
          <p class="manager-footnote">重命名只改显示名称，不会重命名文件。移除登记不删除文件；移入回收站可从系统回收站恢复。删除在另一窗口打开的项目前，要先处理那个窗口。</p>
        </template>
      </div>
    </section>

    <ConfirmModal
      v-if="confirm"
      :title="confirmTitle"
      :lines="confirmError ? [...confirmLines, `失败：${confirmError}`] : confirmLines"
      :confirm-label="confirmLabel"
      :danger="confirm.kind === 'trash'"
      :busy="confirmBusy"
      @cancel="confirm = null; confirmError = ''"
      @confirm="runConfirm"
    />
  </div>
</template>
