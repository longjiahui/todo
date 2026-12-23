<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Check, ChevronDown, Copy, Minus, Square, X } from "lucide-vue-next";
import type { ProjectContext, ProjectRecord } from "../types";

const props = defineProps<{
  project: ProjectContext | null;
  projects: ProjectRecord[];
  title?: string;
}>();

const emit = defineEmits<{
  (e: "switch", id: string): void;
  (e: "create"): void;
  (e: "open-db"): void;
  (e: "manage"): void;
  (e: "close"): void;
}>();

const open = ref(false);
const filter = ref("");
const filterEl = ref<HTMLInputElement | null>(null);
const rootEl = ref<HTMLElement | null>(null);
const maximized = ref(false);
const win = getCurrentWindow();

const currentId = computed(() => props.project?.id ?? null);
const fileName = computed(() => {
  if (!props.project) return "";
  const parts = props.project.path.split(/[\\/]/);
  return parts[parts.length - 1] || "";
});
const ordered = computed(() => {
  const active = props.projects.find((p) => p.id === currentId.value);
  const rest = props.projects
    .filter((p) => p.id !== currentId.value)
    .sort((a, b) => (b.lastOpenedAt || "").localeCompare(a.lastOpenedAt || ""));
  const q = filter.value.trim().toLowerCase();
  const filteredRest = q
    ? rest.filter((p) => p.name.toLowerCase().includes(q) || p.path.toLowerCase().includes(q))
    : rest.slice(0, 6);
  return { active, rest: filteredRest, total: props.projects.length };
});

function statusOf(p: ProjectRecord): string {
  if (p.id === currentId.value) return "";
  if (p.isOpen) return "已打开";
  if (!p.exists) return "文件丢失";
  return "";
}

function toggleOpen() {
  open.value = !open.value;
  if (open.value) {
    filter.value = "";
    if (props.projects.length > 7) nextTick(() => filterEl.value?.focus());
  }
}

function choose(p: ProjectRecord) {
  if (!p.exists && !p.isOpen) return;
  open.value = false;
  if (p.id !== currentId.value) emit("switch", p.id);
}

function actCreate() {
  open.value = false;
  emit("create");
}
function actOpenDb() {
  open.value = false;
  emit("open-db");
}
function actManage() {
  open.value = false;
  emit("manage");
}

async function minimize() {
  await win.minimize();
}
async function toggleMax() {
  await win.toggleMaximize();
  maximized.value = await win.isMaximized();
}
function close() {
  emit("close");
}

function onDocClick(e: MouseEvent) {
  if (open.value && rootEl.value && !rootEl.value.contains(e.target as Node)) open.value = false;
}
function onKey(e: KeyboardEvent) {
  if (e.key === "Escape" && open.value) {
    open.value = false;
    return;
  }
  if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "p") {
    e.preventDefault();
    if (!open.value) {
      open.value = true;
      filter.value = "";
    }
    nextTick(() => filterEl.value?.focus());
  }
}
function onFilterKey(e: KeyboardEvent) {
  if (e.key === "Escape") {
    open.value = false;
    (e.target as HTMLInputElement).blur();
  }
  if (e.key === "Enter") {
    const first = ordered.value.rest.find((p) => p.exists || p.isOpen);
    if (first) choose(first);
  }
}

onMounted(async () => {
  document.addEventListener("click", onDocClick);
  window.addEventListener("keydown", onKey);
  try {
    maximized.value = await win.isMaximized();
  } catch {
    maximized.value = false;
  }
});
onBeforeUnmount(() => {
  document.removeEventListener("click", onDocClick);
  window.removeEventListener("keydown", onKey);
});
</script>

<template>
  <header class="titlebar" data-tauri-drag-region>
    <div class="tb-left" data-tauri-drag-region>
      <div ref="rootEl" class="switcher">
        <button class="project-trigger" type="button" :aria-expanded="open" aria-haspopup="menu" @click.stop="toggleOpen">
          <span class="trigger-mark" aria-hidden="true">■</span>
          <span class="trigger-name">{{ project ? project.name : "选择项目" }}</span>
          <ChevronDown :size="15" :stroke-width="2.6" aria-hidden="true" />
          <span v-if="project" class="trigger-file">· {{ fileName }}</span>
          <span v-if="project && !project.exists" class="missing-tag">文件丢失</span>
        </button>
        <div v-if="open" class="project-menu" role="menu" @click.stop>
          <div class="menu-heading">当前窗口</div>
          <button v-if="ordered.active" class="project-row is-active" type="button" role="menuitem" @click="choose(ordered.active)">
            <span class="row-bar" aria-hidden="true"></span>
            <span class="row-main">
              <span class="row-name">{{ ordered.active.name }}</span>
              <span class="row-path">{{ ordered.active.path }}</span>
            </span>
            <span class="row-side">
              <Check :size="17" :stroke-width="3" aria-hidden="true" />
              <span class="row-meta">{{ fileName }}</span>
            </span>
          </button>
          <div v-else class="project-empty-row">尚未选择项目</div>

          <template v-if="ordered.rest.length || ordered.total > 7">
            <div class="menu-heading menu-heading-split">其他项目</div>
            <input
              v-if="ordered.total > 7"
              ref="filterEl"
              v-model="filter"
              class="menu-filter"
              type="text"
              placeholder="筛选项目…"
              aria-label="筛选项目"
              @keydown="onFilterKey"
            />
            <div class="recent-scroll">
              <button
                v-for="p in ordered.rest"
                :key="p.id"
                class="project-row"
                type="button"
                role="menuitem"
                :disabled="!p.exists && !p.isOpen"
                @click="choose(p)"
              >
                <span class="row-main">
                  <span class="row-name">{{ p.name }}</span>
                  <span class="row-path">{{ p.path }}</span>
                </span>
                <span class="row-side">
                  <span v-if="statusOf(p)" class="row-status" :class="{ missing: !p.exists }">{{ statusOf(p) }}</span>
                  <span class="row-meta">{{ p.path.split(/[\\/]/).pop() }}</span>
                </span>
              </button>
              <div v-if="!ordered.rest.length" class="project-empty-row">没有匹配的项目</div>
            </div>
          </template>

          <div class="menu-footer">
            <button type="button" class="menu-action" @click="actCreate">＋ 新建项目（新窗口）</button>
            <button type="button" class="menu-action" @click="actOpenDb">打开 .db…（新窗口）</button>
            <button type="button" class="menu-action" @click="actManage">管理项目…</button>
          </div>
        </div>
      </div>
      <span class="tb-page-title">{{ title || "今日待办" }}</span>
    </div>
    <div class="tb-drag" data-tauri-drag-region></div>
    <div class="tb-right">
      <button type="button" class="manage-btn" @click="emit('manage')">管理项目</button>
      <button type="button" class="win-btn" aria-label="最小化" title="最小化" @click="minimize">
        <Minus :size="18" :stroke-width="2.2" aria-hidden="true" />
      </button>
      <button type="button" class="win-btn" :aria-label="maximized ? '还原' : '最大化'" :title="maximized ? '还原' : '最大化'" @click="toggleMax">
        <Copy v-if="maximized" :size="15" :stroke-width="2.2" aria-hidden="true" />
        <Square v-else :size="16" :stroke-width="2.2" aria-hidden="true" />
      </button>
      <button type="button" class="win-btn win-close" aria-label="关闭窗口" title="关闭窗口" @click="close">
        <X :size="19" :stroke-width="2.4" aria-hidden="true" />
      </button>
    </div>
  </header>
</template>
