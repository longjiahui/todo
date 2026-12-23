<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { AlertTriangle, FolderOpen, Plus, RefreshCw, Search, X } from "lucide-vue-next";
import { api, toTodoError } from "./api";
import type { BoardView, ProjectRecord, StatusFilter, Task, TodoErrorShape, WindowContext } from "./types";
import TitleBar from "./components/TitleBar.vue";
import TaskComposer from "./components/TaskComposer.vue";
import TaskRow from "./components/TaskRow.vue";
import TaskEditModal from "./components/TaskEditModal.vue";
import RescheduleModal from "./components/RescheduleModal.vue";
import ProjectManager from "./components/ProjectManager.vue";
import ConfirmModal from "./components/ConfirmModal.vue";
import ToastHost from "./components/ToastHost.vue";

const ctx = ref<WindowContext | null>(null);
const board = ref<BoardView | null>(null);
const olderItems = ref<Task[]>([]);
const nextCursor = ref<string | null>(null);
const status = ref<StatusFilter>("all");
const activeTag = ref("");
const searchInput = ref("");
const loading = ref(true);
const loadingBoard = ref(false);
const loadError = ref<TodoErrorShape | null>(null);
const savedAt = ref("");
const searchEl = ref<HTMLInputElement | null>(null);
const composerRef = ref<InstanceType<typeof TaskComposer> | null>(null);
const editModalRef = ref<InstanceType<typeof TaskEditModal> | null>(null);
const busyIds = reactive(new Set<number>());
let boardReq = 0;
let searchTimer: number | undefined;
let toastTimer: number | undefined;
let unlisteners: UnlistenFn[] = [];

const editTask = ref<Task | null>(null);
const editDirty = ref(false);
const rescheduleTarget = ref<Task | null>(null);
const confirmTask = ref<Task | null>(null);
const confirmBusy = ref(false);
const managerOpen = ref(false);
const managerInitialPanel = ref<"list" | "create">("list");
const trayNoticeOpen = ref(false);
const quitDirtyCount = ref<number | null>(null);
const closing = ref(false);
const toast = ref<{ id: number; kind: "ok" | "error"; message: string } | null>(null);

const projectId = computed(() => ctx.value?.projectId ?? null);
const project = computed(() => ctx.value?.project ?? null);
const projectMissing = computed(() => !!projectId.value && !!project.value && !project.value.exists);
const modalBlockingComposer = computed(() => !!editTask.value || !!rescheduleTarget.value || managerOpen.value || !!confirmTask.value || trayNoticeOpen.value || quitDirtyCount.value !== null);

const localDateInfo = computed(() => {
  const dt = new Date();
  const weekdays = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];
  const months = ["一月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月", "十一月", "十二月"];
  return {
    dateLabel: `${dt.getFullYear()}年${dt.getMonth() + 1}月${dt.getDate()}日`,
    weekday: weekdays[dt.getDay()],
    dayNumber: String(dt.getDate()).padStart(2, "0"),
    monthCn: months[dt.getMonth()],
    year: String(dt.getFullYear()),
  };
});
const hero = computed(() => {
  const b = board.value;
  if (b) return { dateLabel: b.dateLabel, weekday: b.weekday, dayNumber: b.dayNumber, monthCn: b.monthCn, year: b.year };
  return localDateInfo.value;
});
const activeTagOptions = computed(() => {
  const list = board.value?.tagOptions ?? [];
  if (activeTag.value && !list.some((t) => t.name === activeTag.value)) {
    return [{ name: activeTag.value, openCount: 0, total: 0 }, ...list];
  }
  return list;
});
const totalShown = computed(() => {
  const b = board.value;
  if (!b) return 0;
  return b.overdue.length + b.today.length + b.completedToday.length + (status.value === "done" ? olderItems.value.length : 0);
});
const upcomingCount = computed(() => (board.value?.upcomingGroups ?? []).reduce((n, g) => n + g.tasks.length, 0));
const isEmptyWindow = computed(() => !!ctx.value && !projectId.value);

const emptyState = computed(() => {
  const b = board.value;
  if (!b) return null;
  const q = searchInput.value.trim();
  const tag = activeTag.value;
  if (status.value === "done" && !b.completedToday.length && !(b.older.total > 0)) {
    return { title: q ? "没有找到匹配的任务" : tag ? `标签 #${tag} 下没有完成的任务` : "还没有完成的任务", text: q ? "换个关键词，或清除搜索后再看看。" : tag ? "清除标签筛选后再看看。" : "完成一项后，它会出现在这里。" };
  }
  if (q && b.historyMatches > 0 && status.value !== "done") {
    return { title: "没有找到匹配的任务", text: "今天和接下来里没有命中，但更早的已完成历史里有结果。", historyHint: true, showClearSearch: true };
  }
  if (q || tag) {
    return {
      title: q ? "没有找到匹配的任务" : `标签 #${tag} 下没有任务`,
      text: q ? "换个关键词，或清除筛选后再看看。" : "这个标签今天没有对应任务。",
      showClearSearch: !!q,
      showClearTag: !!tag,
    };
  }
  if (status.value === "open" && b.stats.doneToday > 0) {
    return { title: "今天的任务都完成了", text: "没有逾期，也没有待办。给自己留一点空白。" };
  }
  if (status.value === "done") {
    return { title: "还没有更早完成的任务", text: "更早完成的任务会按完成时间出现在这里。" };
  }
  if (upcomingCount.value > 0) {
    return { title: "今天没有待办", text: "未来的安排都在「接下来」里，或者安心享受今天。", showClearFilters: true };
  }
  return { title: "今天没有待办", text: "在下面写下第一件事，回车就行。", showAdd: true };
});

function nowHm(): string {
  const d = new Date();
  return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
}

function showToast(kind: "ok" | "error", message: string) {
  if (toastTimer) window.clearTimeout(toastTimer);
  toast.value = { id: Date.now(), kind, message };
  toastTimer = window.setTimeout(() => (toast.value = null), kind === "error" ? 6000 : 4200);
}
function closeToast() {
  if (toastTimer) window.clearTimeout(toastTimer);
  toast.value = null;
}

async function loadContext() {
  ctx.value = await api.getContext();
}

function resetViewState() {
  status.value = "all";
  activeTag.value = "";
  searchInput.value = "";
  olderItems.value = [];
  nextCursor.value = null;
  board.value = null;
  loadError.value = null;
}

async function loadBoard(reset = true) {
  const pid = projectId.value;
  if (!pid || !project.value?.exists) {
    board.value = null;
    loading.value = false;
    return;
  }
  const req = ++boardReq;
  loadingBoard.value = true;
  try {
    const resp = await api.getBoard(pid, {
      status: status.value,
      tag: activeTag.value || undefined,
      query: searchInput.value.trim() || undefined,
      olderCursor: reset ? undefined : nextCursor.value || undefined,
    });
    if (req !== boardReq) return;
    if (reset) {
      board.value = resp;
      olderItems.value = resp.older.items;
      nextCursor.value = resp.older.nextCursor;
    } else {
      board.value = resp;
      const seen = new Set(olderItems.value.map((t) => t.id));
      olderItems.value = [...olderItems.value, ...resp.older.items.filter((t) => !seen.has(t.id))];
      nextCursor.value = resp.older.nextCursor;
    }
    loadError.value = null;
    savedAt.value = nowHm();
  } catch (e) {
    if (req !== boardReq) return;
    const err = toTodoError(e);
    if (err.code === "DB_NOT_FOUND") {
      await loadContext();
      board.value = null;
      loadError.value = err;
    } else if (board.value) {
      showToast("error", err.message);
    } else {
      loadError.value = err;
    }
  } finally {
    if (req === boardReq) {
      loadingBoard.value = false;
      loading.value = false;
    }
  }
}

async function refreshAll(reset = true) {
  try {
    await loadContext();
  } catch (e) {
    loadError.value = toTodoError(e);
    loading.value = false;
    return;
  }
  await loadBoard(reset);
}

async function refreshContextOnly() {
  try {
    await loadContext();
    if (projectId.value && project.value?.exists && !board.value) await loadBoard(true);
  } catch (e) {
    showToast("error", toTodoError(e).message);
  }
}

// ---------------------------------------------------------------------------
// Filtering and navigation
// ---------------------------------------------------------------------------
function setStatus(next: StatusFilter) {
  if (status.value === next) return;
  status.value = next;
  void loadBoard(true);
}
function toggleTag(name: string) {
  activeTag.value = activeTag.value === name ? "" : name;
  void loadBoard(true);
}
function clearTag() {
  if (!activeTag.value) return;
  activeTag.value = "";
  void loadBoard(true);
}
function clearSearch(focus = false) {
  searchInput.value = "";
  if (searchTimer) window.clearTimeout(searchTimer);
  void loadBoard(true);
  if (focus) nextTick(() => searchEl.value?.focus());
}
function clearAllFilters() {
  activeTag.value = "";
  searchInput.value = "";
  if (searchTimer) window.clearTimeout(searchTimer);
  if (status.value !== "all") {
    status.value = "all";
    void loadBoard(true);
  } else {
    status.value = "all";
    void loadBoard(true);
  }
}
function onSearchInput() {
  if (searchTimer) window.clearTimeout(searchTimer);
  searchTimer = window.setTimeout(() => void loadBoard(true), 180);
}
function searchInHistory() {
  status.value = "done";
  void loadBoard(true);
}
function loadMoreOlder() {
  if (!nextCursor.value || loadingBoard.value) return;
  void loadBoard(false);
}
function focusComposer() {
  if (!projectId.value || !project.value?.exists) return;
  composerRef.value?.focus();
}

async function switchTo(id: string) {
  if (!ctx.value || id === ctx.value.projectId) return;
  try {
    const res = await api.switchProject(id);
    if (res.outcome === "focused") {
      showToast("ok", "已聚焦另一个窗口");
      return;
    }
    if (res.outcome === "switched") {
      editTask.value = null;
      rescheduleTarget.value = null;
      resetViewState();
      loading.value = true;
      await refreshAll(true);
    }
  } catch (e) {
    showToast("error", toTodoError(e).message);
  }
}

async function pickAndOpenDb() {
  try {
    const picked = await openDialog({ title: "打开 .db 文件", multiple: false, filters: [{ name: "Todo 数据库", extensions: ["db"] }] });
    if (!picked || Array.isArray(picked)) return;
    await api.openProjectPath(picked);
    await refreshAll(true);
  } catch (e) {
    showToast("error", toTodoError(e).message);
  }
}

async function relocateCurrent() {
  if (!projectId.value) return;
  try {
    const picked = await openDialog({ title: "重新定位项目文件", multiple: false, filters: [{ name: "Todo 数据库", extensions: ["db"] }] });
    if (!picked || Array.isArray(picked)) return;
    await api.relocateProject(projectId.value, picked);
    loadError.value = null;
    await refreshAll(true);
    showToast("ok", "项目文件已重新定位");
  } catch (e) {
    showToast("error", toTodoError(e).message);
  }
}

// ---------------------------------------------------------------------------
// Task operations
// ---------------------------------------------------------------------------
async function onComposerCreated(task: Task) {
  showToast("ok", `已添加「${task.title}」`);
  await loadBoard(true);
}

async function toggleTask(task: Task) {
  const pid = projectId.value;
  if (!pid || busyIds.has(task.id)) return;
  busyIds.add(task.id);
  try {
    await api.setTaskDone(pid, task.id, !task.done);
    showToast("ok", task.done ? `已撤销完成「${task.title}」` : `已完成「${task.title}」`);
    await loadBoard(true);
  } catch (e) {
    showToast("error", toTodoError(e).message);
  } finally {
    busyIds.delete(task.id);
  }
}

function openEdit(task: Task) {
  editDirty.value = false;
  editTask.value = task;
}
function closeEdit() {
  editTask.value = null;
  editDirty.value = false;
}
async function onEditDirty(dirty: boolean) {
  editDirty.value = dirty;
  try {
    await api.setWindowDirty(dirty);
  } catch {
    /* dirty tracking is best-effort for quit confirmation */
  }
}
async function onEditSaved() {
  closeEdit();
  await loadBoard(true);
}
function onEditDelete(task: Task) {
  closeEdit();
  confirmTask.value = task;
}
async function onDiscardClose() {
  closeEdit();
  await proceedWindowClose();
}

function askDelete(task: Task) {
  confirmTask.value = task;
}
async function confirmDeleteTask() {
  const task = confirmTask.value;
  const pid = projectId.value;
  if (!task || !pid || confirmBusy.value) return;
  confirmBusy.value = true;
  try {
    await api.deleteTask(pid, task.id);
    confirmTask.value = null;
    showToast("ok", `已删除「${task.title}」`);
    await loadBoard(true);
  } catch (e) {
    confirmTask.value = null;
    showToast("error", toTodoError(e).message);
  } finally {
    confirmBusy.value = false;
  }
}

function openReschedule(task: Task) {
  rescheduleTarget.value = task;
}
async function onRescheduled(task: Task) {
  rescheduleTarget.value = null;
  showToast("ok", `已改期「${task.title}」`);
  await loadBoard(true);
}

// ---------------------------------------------------------------------------
// Window close / quit
// ---------------------------------------------------------------------------
async function finalizeWindowClose() {
  if (closing.value) return;
  closing.value = true;
  try {
    await api.finalizeClose();
  } catch (e) {
    closing.value = false;
    showToast("error", toTodoError(e).message);
  }
}

async function proceedWindowClose() {
  const c = ctx.value;
  if (!c) return;
  const openProjects = c.projects.filter((p) => p.isOpen).length;
  const totalWindows = openProjects + (c.projectId === null ? 1 : 0);
  if (totalWindows <= 1 && !c.trayNoticeSeen) {
    trayNoticeOpen.value = true;
    return;
  }
  await finalizeWindowClose();
}

async function handleCloseRequest() {
  if (closing.value || trayNoticeOpen.value || quitDirtyCount.value !== null) return;
  if (editTask.value && editDirty.value && editModalRef.value?.requestWindowClose()) return;
  await proceedWindowClose();
}

async function confirmTrayNotice() {
  trayNoticeOpen.value = false;
  if (closing.value) return;
  closing.value = true;
  try {
    await api.setTrayNoticeSeen();
    await api.finalizeClose();
  } catch (e) {
    closing.value = false;
    showToast("error", toTodoError(e).message);
  }
}

function onQuitRequested(e: { payload: { dirtyCount?: number } }) {
  quitDirtyCount.value = Math.max(1, Number(e.payload?.dirtyCount ?? 1));
}
async function confirmQuit() {
  quitDirtyCount.value = null;
  try {
    await api.performQuit();
  } catch (e) {
    showToast("error", toTodoError(e).message);
  }
}

function onQuickAdd() {
  if (modalBlockingComposer.value || editDirty.value) {
    showToast("error", "先保存或取消当前弹窗，再快速添加");
    return;
  }
  focusComposer();
}

function openManager(panel: "list" | "create" = "list") {
  managerInitialPanel.value = panel;
  managerOpen.value = true;
}
function closeManager() {
  managerOpen.value = false;
}
async function onManagerChanged() {
  await refreshAll(false);
}

function onGlobalKey(e: KeyboardEvent) {
  if (e.ctrlKey && !e.shiftKey && e.key.toLowerCase() === "n") {
    e.preventDefault();
    if (!modalBlockingComposer.value) focusComposer();
  } else if (e.ctrlKey && !e.shiftKey && e.key.toLowerCase() === "f") {
    e.preventDefault();
    if (!modalBlockingComposer.value && projectId.value && project.value?.exists) {
      searchEl.value?.focus();
      searchEl.value?.select();
    }
  }
}

onMounted(async () => {
  window.addEventListener("keydown", onGlobalKey);
  unlisteners.push(await listen("close-requested", () => void handleCloseRequest()));
  unlisteners.push(
    await listen("data-changed", async (event) => {
      const payload = event.payload as { projectId?: string; date?: string };
      if (payload.projectId && payload.projectId === projectId.value) {
        await loadContext().catch(() => undefined);
        await loadBoard(true);
      }
    }),
  );
  unlisteners.push(
    await listen("context-changed", async () => {
      const oldPid = projectId.value;
      await loadContext().catch(() => undefined);
      if (projectId.value !== oldPid) {
        resetViewState();
        loading.value = true;
      }
      await loadBoard(true);
    }),
  );
  unlisteners.push(await listen("quick-add", onQuickAdd));
  unlisteners.push(await listen("quit-requested", onQuitRequested as (e: unknown) => void));

  await refreshAll(true);
});

onBeforeUnmount(() => {
  window.removeEventListener("keydown", onGlobalKey);
  unlisteners.forEach((fn) => fn());
  unlisteners = [];
  if (searchTimer) window.clearTimeout(searchTimer);
  if (toastTimer) window.clearTimeout(toastTimer);
});
</script>

<template>
  <div class="app-shell">
    <TitleBar
      :project="project"
      :projects="ctx?.projects ?? []"
      :title="project ? project.name : '今日待办'"
      @switch="switchTo"
      @create="openManager('create')"
      @open-db="pickAndOpenDb"
      @manage="openManager('list')"
      @close="handleCloseRequest"
    />

    <div v-if="loading && !ctx" class="boot-screen">正在打开今日待办…</div>

    <template v-else-if="ctx">
      <!-- Empty project window -->
      <div v-if="isEmptyWindow" class="page empty-page">
        <header class="hero">
          <div class="hero-main">
            <div class="hero-top">
              <h1 class="brand"><span class="brand-mark" aria-hidden="true"></span>今日待办</h1>
              <div class="hero-date">{{ hero.dateLabel }} {{ hero.weekday }}</div>
            </div>
            <div class="hero-day">
              <div class="day-number" aria-hidden="true">{{ hero.dayNumber }}</div>
              <div class="day-meta">
                <span class="month-cn">{{ hero.monthCn }}</span>
                <span class="weekday">{{ hero.weekday }}</span>
                <span class="year">{{ hero.year }}</span>
              </div>
            </div>
          </div>
          <div class="hero-progress is-empty">
            <div class="progress-head"><span class="progress-label">今日进度</span><span class="progress-note">尚未选择项目</span></div>
            <div class="progress-number"><span>—</span></div>
            <div class="meter" role="img" aria-label="尚未选择项目"><span class="seg empty"></span></div>
            <ul class="legend"><li><span class="swatch done"></span>已完成 <b>—</b></li><li><span class="swatch overdue"></span>逾期 <b>—</b></li><li><span class="swatch open"></span>今日待办 <b>—</b></li></ul>
          </div>
        </header>
        <section class="panel empty-panel project-empty-panel">
          <div class="empty">
            <svg class="empty-art" viewBox="0 0 80 80" fill="none" aria-hidden="true">
              <rect x="15" y="11" width="44" height="56" rx="4" fill="#F8FAF9" stroke="#0D1B2A" stroke-width="2.5" />
              <path d="M25 27H49M25 37H43M25 47H37" stroke="#0D1B2A" stroke-width="2.5" stroke-linecap="round" stroke-dasharray="2 6" />
              <circle cx="58" cy="56" r="14" fill="#FFD84D" stroke="#0D1B2A" stroke-width="2.5" />
              <path d="M58 50V62M52 56H64" stroke="#0D1B2A" stroke-width="2.5" stroke-linecap="round" />
            </svg>
            <h2 class="empty-title">还没有打开的项目</h2>
            <p class="empty-text">新建一个项目，或打开已有的 .db 文件。一个项目就是一个独立的数据库文件。</p>
            <div class="empty-actions">
              <button type="button" class="primary-btn big" @click="openManager('create')"><Plus :size="17" :stroke-width="2.8" aria-hidden="true" /> 新建项目</button>
              <button type="button" class="ghost-btn bordered big" @click="pickAndOpenDb"><FolderOpen :size="17" :stroke-width="2.3" aria-hidden="true" /> 打开 .db…</button>
            </div>
          </div>
          <div v-if="ctx.projects.length" class="empty-projects">
            <div class="empty-projects-title">已登记项目</div>
            <button
              v-for="p in ctx.projects"
              :key="p.id"
              type="button"
              class="empty-project-row"
              :disabled="!p.exists && !p.isOpen"
              @click="p.isOpen ? switchTo(p.id) : switchTo(p.id)"
            >
              <span class="ep-name">{{ p.name }}</span>
              <span class="ep-path">{{ p.path }}</span>
              <span class="ep-state">{{ p.isOpen ? "已打开" : !p.exists ? "文件丢失" : `${p.total} 项` }}</span>
            </button>
          </div>
        </section>
      </div>

      <!-- Missing project file recovery -->
      <div v-else-if="projectMissing" class="page recovery-page">
        <section class="panel recovery-panel">
          <div class="recovery-tab">文件丢失</div>
          <AlertTriangle :size="44" :stroke-width="2" aria-hidden="true" />
          <h2>找不到「{{ project?.name }}」的数据库文件</h2>
          <p class="recovery-path">{{ project?.path }}</p>
          <p class="empty-text">窗口保留在这里，任务暂时不可读取。文件被移走或所在磁盘断开时，可以重新定位；如果文件回到了原路径，窗口会自动恢复。</p>
          <div class="empty-actions">
            <button type="button" class="primary-btn big" @click="relocateCurrent"><RefreshCw :size="16" :stroke-width="2.5" aria-hidden="true" /> 重新定位…</button>
            <button type="button" class="ghost-btn bordered big" @click="handleCloseRequest">关闭窗口</button>
          </div>
        </section>
      </div>

      <!-- Normal project window -->
      <div v-else class="page">
        <header class="hero">
          <div class="hero-main">
            <div class="hero-top">
              <h1 class="brand"><span class="brand-mark" aria-hidden="true"></span>今日待办</h1>
              <div class="hero-date">{{ hero.dateLabel }} {{ hero.weekday }}</div>
            </div>
            <div class="hero-day">
              <div class="day-number" aria-hidden="true">{{ hero.dayNumber }}</div>
              <div class="day-meta">
                <span class="month-cn">{{ hero.monthCn }}</span>
                <span class="weekday">{{ hero.weekday }}</span>
                <span class="year">{{ hero.year }}</span>
              </div>
            </div>
          </div>
          <div class="hero-progress">
            <div class="progress-head">
              <span class="progress-label">今日进度</span>
              <span class="progress-note">{{ board ? (board.stats.total ? `已完成 ${board.stats.doneToday} / ${board.stats.total} 项` : "今天还没有任务") : "正在读取…" }}</span>
            </div>
            <div class="progress-number"><span>{{ board ? board.stats.percent : "—" }}</span><span v-if="board" class="pct">%</span></div>
            <div class="meter" role="img" :aria-label="board ? `今日共 ${board.stats.total} 项：已完成 ${board.stats.doneToday}，逾期 ${board.stats.overdue}，今日待办 ${board.stats.dueToday}` : '任务构成'">
              <template v-if="board && board.stats.total">
                <span v-if="board.stats.doneToday" class="seg done" :style="{ flex: board.stats.doneToday }"></span>
                <span v-if="board.stats.overdue" class="seg overdue" :style="{ flex: board.stats.overdue }"></span>
                <span v-if="board.stats.dueToday" class="seg open" :style="{ flex: board.stats.dueToday }"></span>
              </template>
              <span v-else class="seg empty"></span>
            </div>
            <ul class="legend">
              <li><span class="swatch done"></span>已完成 <b>{{ board ? board.stats.doneToday : "—" }}</b></li>
              <li><span class="swatch overdue"></span>逾期 <b>{{ board ? board.stats.overdue : "—" }}</b></li>
              <li><span class="swatch open"></span>今日待办 <b>{{ board ? board.stats.dueToday : "—" }}</b></li>
            </ul>
          </div>
        </header>

        <template v-if="board">
          <section class="toolbar" aria-label="筛选与搜索">
            <div class="filters" role="group" aria-label="筛选任务">
              <button type="button" class="filter-btn" :aria-pressed="status === 'all'" @click="setStatus('all')">全部<span class="count">{{ board.counts.all }}</span></button>
              <button type="button" class="filter-btn" :aria-pressed="status === 'open'" @click="setStatus('open')">待办<span class="count">{{ board.counts.open }}</span></button>
              <button type="button" class="filter-btn" :aria-pressed="status === 'done'" @click="setStatus('done')">已完成<span class="count">{{ board.counts.done }}</span></button>
            </div>
            <label class="search">
              <Search class="search-icon" :size="18" :stroke-width="2.3" aria-hidden="true" />
              <input ref="searchEl" v-model="searchInput" type="search" placeholder="搜索任务、标签或备注" autocomplete="off" aria-label="搜索任务、标签或备注" @input="onSearchInput" @keydown.esc.prevent="clearSearch(true)" />
              <button v-if="searchInput" type="button" class="search-clear show" aria-label="清除搜索" @click="clearSearch(true)"><X :size="16" :stroke-width="2.5" aria-hidden="true" /></button>
            </label>
          </section>

          <div v-if="activeTagOptions.length || activeTag" class="tagbar" aria-label="按标签筛选">
            <span class="tagbar-label">标签</span>
            <button type="button" class="tag-filter" :class="{ on: !activeTag }" :aria-pressed="!activeTag" @click="clearTag">全部</button>
            <button v-for="tg in activeTagOptions" :key="tg.name" type="button" class="tag-filter" :class="{ on: activeTag === tg.name }" :aria-pressed="activeTag === tg.name" @click="toggleTag(tg.name)">
              #{{ tg.name }}<small v-if="tg.openCount">{{ tg.openCount }}</small>
            </button>
            <button v-if="activeTag" type="button" class="tag-clear" @click="clearTag"><X :size="13" :stroke-width="2.8" aria-hidden="true" /> 清除标签</button>
          </div>

          <TaskComposer ref="composerRef" :project-id="projectId" :disabled="false" :existing-tags="board.allTags" @created="onComposerCreated" />

          <div v-if="loadError && !board" class="panel empty-panel">
            <div class="empty"><p class="empty-title">无法读取这个项目</p><p class="empty-text">{{ loadError.message }}</p><button type="button" class="ghost-btn bordered" @click="loadBoard(true)">重试</button></div>
          </div>

          <div class="workspace" :class="{ single: status === 'done' }">
            <main class="main-col">
              <div v-if="totalShown === 0 && emptyState" class="panel empty-panel">
                <div class="empty">
                  <svg class="empty-art" viewBox="0 0 80 80" fill="none" aria-hidden="true">
                    <rect x="15" y="11" width="44" height="56" rx="4" fill="#F8FAF9" stroke="#0D1B2A" stroke-width="2.5" />
                    <path d="M25 27H49M25 37H43M25 47H37" stroke="#0D1B2A" stroke-width="2.5" stroke-linecap="round" stroke-dasharray="2 6" />
                    <circle cx="58" cy="56" r="14" fill="#FFD84D" stroke="#0D1B2A" stroke-width="2.5" />
                    <path d="M58 50V62M52 56H64" stroke="#0D1B2A" stroke-width="2.5" stroke-linecap="round" />
                  </svg>
                  <p class="empty-title">{{ emptyState.title }}</p>
                  <p class="empty-text">{{ emptyState.text }}</p>
                  <div class="empty-actions">
                    <button v-if="emptyState.showAdd" type="button" class="primary-btn" @click="focusComposer"><Plus :size="16" :stroke-width="2.8" aria-hidden="true" /> 添加第一项任务</button>
                    <button v-if="emptyState.showClearSearch" type="button" class="ghost-btn bordered" @click="clearSearch(true)">清除搜索</button>
                    <button v-if="emptyState.showClearTag" type="button" class="ghost-btn bordered" @click="clearTag">清除标签筛选</button>
                    <button v-if="emptyState.historyHint" type="button" class="primary-btn" @click="searchInHistory">在已完成历史中搜索「{{ searchInput.trim() }}」</button>
                    <button v-if="emptyState.showClearFilters" type="button" class="ghost-btn bordered" @click="clearAllFilters">查看全部今天</button>
                  </div>
                </div>
              </div>

              <template v-else>
                <section v-if="status !== 'done' && board.overdue.length" class="panel" aria-label="逾期">
                  <div class="panel-head"><h2 class="tab overdue">逾期<span class="count">{{ board.overdue.length }}</span></h2></div>
                  <ul class="task-list">
                    <TaskRow v-for="t in board.overdue" :key="t.id" :task="t" mode="overdue" :base-date="board.date" :busy="busyIds.has(t.id)" @toggle="toggleTask" @edit="openEdit" @delete="askDelete" @reschedule="openReschedule" @tag="toggleTag" />
                  </ul>
                </section>

                <section v-if="status !== 'done' && board.today.length" class="panel" aria-label="今天">
                  <div class="panel-head"><h2 class="tab today">今天<span class="count">{{ board.today.length }}</span></h2></div>
                  <ul class="task-list">
                    <TaskRow v-for="t in board.today" :key="t.id" :task="t" mode="today" :base-date="board.date" :busy="busyIds.has(t.id)" @toggle="toggleTask" @edit="openEdit" @delete="askDelete" @reschedule="openReschedule" @tag="toggleTag" />
                  </ul>
                </section>

                <section v-if="status !== 'open' && board.completedToday.length" class="panel" aria-label="已完成">
                  <div class="panel-head"><h2 class="tab done">已完成<span class="count">{{ board.completedToday.length }}</span></h2></div>
                  <ul class="task-list">
                    <TaskRow v-for="t in board.completedToday" :key="t.id" :task="t" mode="done" :base-date="board.date" :busy="busyIds.has(t.id)" @toggle="toggleTask" @edit="openEdit" @delete="askDelete" @reschedule="openReschedule" @tag="toggleTag" />
                  </ul>
                </section>

                <section v-if="status === 'done' && (olderItems.length || board.older.total > 0 || board.completedToday.length || olderItems.length === 0)" class="panel older-panel" aria-label="更早完成">
                  <div class="panel-head"><h2 class="tab older">更早完成<span class="count">{{ board.older.total }}</span></h2></div>
                  <ul v-if="olderItems.length" class="task-list">
                    <TaskRow v-for="t in olderItems" :key="t.id" :task="t" mode="history" :base-date="board.date" :busy="busyIds.has(t.id)" @toggle="toggleTask" @edit="openEdit" @delete="askDelete" @reschedule="openReschedule" @tag="toggleTag" />
                  </ul>
                  <p v-else class="older-empty">没有更早完成的任务。</p>
                  <div v-if="nextCursor" class="older-more">
                    <button type="button" class="ghost-btn bordered" :disabled="loadingBoard" @click="loadMoreOlder">{{ loadingBoard ? "加载中…" : `显示更多（还有 ${Math.max(0, board.older.total - olderItems.length)} 条）` }}</button>
                  </div>
                </section>
              </template>
            </main>

            <aside v-if="status !== 'done'" class="side-col side-panel" aria-label="接下来的安排">
              <div class="panel-head"><h2 class="tab upcoming">接下来<span class="count">{{ upcomingCount }}</span></h2></div>
              <div v-if="!board.upcomingGroups.length" class="side-empty">{{ searchInput.trim() || activeTag ? "没有匹配的安排。" : "未来没有安排。" }}</div>
              <div v-for="g in board.upcomingGroups" :key="g.date" class="up-group">
                <div class="up-day"><span class="up-date">{{ g.label }}</span><span class="up-human">{{ g.human }}</span></div>
                <ul class="up-list">
                  <TaskRow v-for="t in g.tasks" :key="t.id" :task="t" mode="upcoming" :base-date="board.date" :busy="busyIds.has(t.id)" @toggle="toggleTask" @edit="openEdit" @delete="askDelete" @reschedule="openReschedule" @tag="toggleTag" />
                </ul>
              </div>
            </aside>
          </div>

          <footer class="footer">
            <span>{{ savedAt ? `已保存 ${savedAt}` : "本地数据" }} · {{ project?.path }}</span>
            <span><kbd>Ctrl+N</kbd> 新建 · <kbd>Ctrl+F</kbd> 搜索 · <kbd>Ctrl+Shift+P</kbd> 切换项目</span>
          </footer>
        </template>

        <section v-else-if="loadError" class="panel empty-panel error-panel">
          <div class="empty">
            <p class="empty-title">无法读取这个项目</p>
            <p class="empty-text">{{ loadError.message }}</p>
            <button type="button" class="ghost-btn bordered" @click="refreshAll(true)">重试</button>
          </div>
        </section>
        <div v-else class="loading-panel">正在读取今日待办…</div>
      </div>
    </template>

    <ProjectManager
      :open="managerOpen"
      :projects="ctx?.projects ?? []"
      :current-project-id="projectId"
      :initial-panel="managerInitialPanel"
      :default-projects-dir="ctx?.defaultProjectsDir ?? ''"
      @close="closeManager"
      @changed="onManagerChanged"
    />

    <TaskEditModal
      v-if="editTask && projectId && board"
      ref="editModalRef"
      :key="editTask.id"
      :project-id="projectId"
      :task="editTask"
      :base-date="board.date"
      @close="closeEdit"
      @saved="onEditSaved"
      @delete="onEditDelete"
      @dirty="onEditDirty"
      @discard-close="onDiscardClose"
    />

    <RescheduleModal v-if="rescheduleTarget && projectId && board" :project-id="projectId" :task="rescheduleTarget" :base-date="board.date" @close="rescheduleTarget = null" @saved="onRescheduled" />

    <ConfirmModal
      v-if="confirmTask"
      :title="`删除「${confirmTask.title}」？`"
      :lines="['删除后无法恢复，任务会从当前项目永久移除。']"
      confirm-label="删除任务"
      :danger="true"
      :busy="confirmBusy"
      @cancel="confirmTask = null"
      @confirm="confirmDeleteTask"
    />

    <ConfirmModal
      v-if="trayNoticeOpen"
      title="关闭后仍在托盘运行"
      :lines="['关闭窗口后，今日待办会留在系统托盘继续运行；需要退出时，右键托盘图标选择“退出今日待办”。']"
      confirm-label="关闭窗口"
      @cancel="trayNoticeOpen = false"
      @confirm="confirmTrayNotice"
    />

    <ConfirmModal
      v-if="quitDirtyCount !== null"
      title="还有未保存的修改"
      :lines="[`有 ${quitDirtyCount} 个窗口正在编辑任务。退出会丢失这些尚未保存的修改。`]"
      confirm-label="放弃修改并退出"
      :danger="true"
      @cancel="quitDirtyCount = null"
      @confirm="confirmQuit"
    />

    <ToastHost :toast="toast" @close="closeToast" />
  </div>
</template>
