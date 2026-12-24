<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { Loader2 } from "@lucide/vue";
import { Scroll } from "@anfo/scroll-vue";
import { dialogs } from "virtual:dialogs";
import { api, toTodoError } from "@/api";
import type { BoardView, StatusFilter, Task, TodoErrorShape, WindowContext } from "@/types";
import { deriveEmptyState, type EmptyState } from "@/lib/empty-state";
import { activeEditDialog, requestEditDialogClose } from "@/lib/dialog-bridge";
import { showToast, toastOptions } from "@/lib/toast";
import { useTheme } from "@/composables/useTheme";
import { Toaster } from "@/components/ui/sonner";
import AppFooter from "@/components/AppFooter.vue";
import BoardFallback from "@/components/BoardFallback.vue";
import TitleBar from "@/components/TitleBar.vue";
import AppHeader from "@/components/AppHeader.vue";
import ProgressStrip from "@/components/ProgressStrip.vue";
import BoardToolbar from "@/components/BoardToolbar.vue";
import TaskBoard from "@/components/TaskBoard.vue";
import BoardEmptyState from "@/components/BoardEmptyState.vue";
import UpcomingCard from "@/components/UpcomingCard.vue";
import EmptyProjectView from "@/components/EmptyProjectView.vue";
import ProjectRecoveryView from "@/components/ProjectRecoveryView.vue";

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
const toolbarRef = ref<InstanceType<typeof BoardToolbar> | null>(null);
const busyIds = reactive(new Set<number>());
const dialogCount = ref(0);
const quitPromptOpen = ref(false);
const closing = ref(false);
let boardReq = 0;
let searchTimer: number | undefined;
let unlisteners: UnlistenFn[] = [];

const { resolved: resolvedTheme } = useTheme();

const projectId = computed(() => ctx.value?.projectId ?? null);
const project = computed(() => ctx.value?.project ?? null);
const projectMissing = computed(() => !!projectId.value && !!project.value && !project.value.exists);
const modalBlockingComposer = computed(() => dialogCount.value > 0);
const isEmptyWindow = computed(() => !!ctx.value && !projectId.value);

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
const emptyState = computed<EmptyState | null>(() => {
  const b = board.value;
  if (!b) return null;
  return deriveEmptyState(b, {
    status: status.value,
    query: searchInput.value,
    tag: activeTag.value,
    upcomingCount: upcomingCount.value,
  });
});

function nowHm(): string {
  const d = new Date();
  return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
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

function clearSearchTimer() {
  if (searchTimer) window.clearTimeout(searchTimer);
  searchTimer = undefined;
}

function setStatus(next: StatusFilter) {
  if (status.value === next) return;
  clearSearchTimer();
  status.value = next;
  void loadBoard(true);
}
function toggleTag(name: string) {
  clearSearchTimer();
  activeTag.value = activeTag.value === name ? "" : name;
  void loadBoard(true);
}
function clearTag() {
  clearSearchTimer();
  activeTag.value = "";
  void loadBoard(true);
}
function clearSearch(focus = false) {
  searchInput.value = "";
  clearSearchTimer();
  void loadBoard(true);
  if (focus) toolbarRef.value?.focusSearch();
}
function clearAllFilters() {
  clearSearchTimer();
  activeTag.value = "";
  searchInput.value = "";
  status.value = "all";
  void loadBoard(true);
}
function onSearchInput() {
  clearSearchTimer();
  searchTimer = window.setTimeout(() => void loadBoard(true), 180);
}
function searchInHistory() {
  clearSearchTimer();
  status.value = "done";
  void loadBoard(true);
}
function loadMoreOlder() {
  if (nextCursor.value && !loadingBoard.value) void loadBoard(false);
}
async function openCreateTask() {
  const pid = projectId.value;
  const baseDate = board.value?.date;
  if (!pid || !baseDate) return;
  dialogCount.value++;
  let res;
  try {
    res = await dialogs.TaskCreateDialog({ projectId: pid, baseDate, existingTags: board.value?.allTags ?? [] });
  } finally {
    dialogCount.value--;
  }
  if (res.type === "resolve" && res.value) {
    showToast("ok", `已添加「${res.value.title}」`);
    await loadBoard(true);
  }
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

async function openEdit(task: Task) {
  const pid = projectId.value;
  const baseDate = board.value?.date;
  if (!pid || !baseDate) return;
  dialogCount.value++;
  activeEditDialog.value = true;
  let res;
  try {
    res = await dialogs.TaskEditDialog({ projectId: pid, task, baseDate });
  } finally {
    dialogCount.value--;
    activeEditDialog.value = false;
  }
  if (res.type !== "resolve" || !res.value) return;
  const out = res.value;
  if (out.action === "saved") await loadBoard(true);
  else if (out.action === "delete") await askDelete(out.task);
  else if (out.action === "close-window") await finalizeWindowClose();
}

async function askDelete(task: Task) {
  const pid = projectId.value;
  if (!pid) return;
  dialogCount.value++;
  let res;
  try {
    res = await dialogs.ConfirmDialog({
      title: `删除「${task.title}」？`,
      lines: ["删除后无法恢复，任务会从当前项目永久移除。"],
      confirmLabel: "删除任务",
      danger: true,
    });
  } finally {
    dialogCount.value--;
  }
  if (res.type !== "resolve" || !res.value) return;
  try {
    await api.deleteTask(pid, task.id);
    showToast("ok", `已删除「${task.title}」`);
    await loadBoard(true);
  } catch (e) {
    showToast("error", toTodoError(e).message);
  }
}

async function openReschedule(task: Task) {
  const pid = projectId.value;
  const baseDate = board.value?.date;
  if (!pid || !baseDate) return;
  dialogCount.value++;
  let res;
  try {
    res = await dialogs.RescheduleDialog({ projectId: pid, task, baseDate });
  } finally {
    dialogCount.value--;
  }
  if (res.type !== "resolve" || !res.value) return;
  showToast("ok", `已改期「${task.title}」`);
  await loadBoard(true);
}

async function openManager(panel: "list" | "create" = "list") {
  dialogCount.value++;
  let res;
  try {
    res = await dialogs.ProjectManagerDialog({
      projects: ctx.value?.projects ?? [],
      currentProjectId: projectId.value,
      initialPanel: panel,
      defaultProjectsDir: ctx.value?.defaultProjectsDir ?? "",
    });
  } finally {
    dialogCount.value--;
  }
  if (res.type === "resolve" && res.value?.changed) await refreshAll(false);
}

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

async function handleCloseRequest() {
  if (closing.value || quitPromptOpen.value) return;
  if (activeEditDialog.value) {
    requestEditDialogClose();
    return;
  }
  await finalizeWindowClose();
}

async function promptQuit(count: number) {
  if (quitPromptOpen.value) return;
  quitPromptOpen.value = true;
  dialogCount.value++;
  try {
    const res = await dialogs.ConfirmDialog({
      title: "还有未保存的修改",
      lines: [`有 ${count} 个窗口正在编辑任务。退出会丢失这些尚未保存的修改。`],
      confirmLabel: "放弃修改并退出",
      danger: true,
    });
    if (res.type === "resolve" && res.value) await api.performQuit();
  } catch (e) {
    showToast("error", toTodoError(e).message);
  } finally {
    dialogCount.value--;
    quitPromptOpen.value = false;
  }
}

function onQuitRequested(e: { payload: { dirtyCount?: number } }) {
  const count = Math.max(1, Number(e.payload?.dirtyCount ?? 1));
  void promptQuit(count);
}

function onQuickAdd() {
  if (modalBlockingComposer.value) return showToast("error", "先保存或取消当前弹窗，再快速添加");
  void openCreateTask();
}

function onGlobalKey(e: KeyboardEvent) {
  if (e.ctrlKey && !e.shiftKey && e.key.toLowerCase() === "n") {
    e.preventDefault();
    if (!modalBlockingComposer.value) void openCreateTask();
  } else if (e.ctrlKey && !e.shiftKey && e.key.toLowerCase() === "f") {
    e.preventDefault();
    if (!modalBlockingComposer.value && projectId.value && project.value?.exists) {
      toolbarRef.value?.focusSearch();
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
  clearSearchTimer();
});
</script>

<template>
  <div class="relative flex h-full flex-col overflow-hidden pt-[46px]">
    <TitleBar
      :project="project"
      :projects="ctx?.projects ?? []"
      :blocked="modalBlockingComposer"
      @switch="switchTo"
      @create="openManager('create')"
      @open-db="pickAndOpenDb"
      @manage="openManager('list')"
      @close="handleCloseRequest"
    />

    <Scroll class="flex min-h-0 flex-1 flex-col [&_.anfo-scroll__track]:z-40">
      <div v-if="loading && !ctx" class="flex h-full items-center justify-center gap-2 text-sm font-medium text-muted-foreground">
        <Loader2 class="size-4 animate-spin" aria-hidden="true" /> 正在打开今日待办…
      </div>

      <template v-else-if="ctx">
      <EmptyProjectView
        v-if="isEmptyWindow"
        :hero="hero"
        :projects="ctx.projects"
        @create="openManager('create')"
        @open-db="pickAndOpenDb"
        @switch="switchTo"
      />

      <ProjectRecoveryView
        v-else-if="projectMissing && project"
        :project="project"
        @relocate="relocateCurrent"
        @close="handleCloseRequest"
      />

      <div v-else :class="['flex w-full flex-col px-4 pt-3 pb-3', board && 'lg:h-[calc(100vh-86px)]']">
        <AppHeader :hero="hero" />

        <template v-if="board">
          <BoardToolbar
            ref="toolbarRef"
            v-model:search-input="searchInput"
            class="mt-2 flex-none"
            :status="status"
            :counts="board.counts"
            :active-tag="activeTag"
            :tag-options="activeTagOptions"
            :loading="loadingBoard"
            @search="onSearchInput"
            @clear-search="clearSearch"
            @status-change="setStatus"
            @tag-toggle="toggleTag"
            @clear-tag="clearTag"
            @create="openCreateTask"
          />

          <div
            :class="[
              'mt-3 grid min-h-0 flex-1 gap-5 transition-opacity',
              status === 'done' ? 'grid-cols-1' : 'lg:grid-cols-[minmax(0,1fr)_300px] lg:items-stretch xl:grid-cols-[minmax(0,1fr)_320px]',
              loadingBoard && 'opacity-60',
            ]"
            :aria-busy="loadingBoard"
          >
            <main class="flex min-h-0 min-w-0 flex-col gap-2">
              <ProgressStrip :stats="board.stats" />
              <Scroll
                class="flex max-h-[60vh] min-h-0 flex-col lg:max-h-none lg:flex-1 [&_.anfo-scroll__track]:z-20"
                viewport-class="pr-2.5 pb-1"
              >
                <BoardEmptyState
                  v-if="totalShown === 0 && emptyState"
                  :empty="emptyState"
                  :query="searchInput.trim()"
                  @add="openCreateTask"
                  @clear-search="clearSearch(true)"
                  @clear-tag="clearTag"
                  @search-history="searchInHistory"
                  @clear-filters="clearAllFilters"
                />
                <TaskBoard
                  v-else
                  :board="board"
                  :older-items="olderItems"
                  :next-cursor="nextCursor"
                  :status="status"
                  :busy-ids="busyIds"
                  :loading-board="loadingBoard"
                  @toggle="toggleTask"
                  @edit="openEdit"
                  @delete="askDelete"
                  @reschedule="openReschedule"
                  @tag="toggleTag"
                  @load-more="loadMoreOlder"
                />
              </Scroll>
            </main>

            <UpcomingCard
              v-if="status !== 'done'"
              :groups="board.upcomingGroups"
              :count="upcomingCount"
              :filtered="!!(searchInput.trim() || activeTag)"
              :base-date="board.date"
              @edit="openEdit"
              @reschedule="openReschedule"
              @tag="toggleTag"
            />
          </div>
        </template>

        <BoardFallback v-else :error="loadError" @retry="refreshAll(true)" />
      </div>
      </template>
    </Scroll>

    <AppFooter v-if="board" :saved-at="savedAt" :path="project?.path" />

    <Toaster
      position="bottom-center"
      :theme="resolvedTheme"
      :offset="{ bottom: 56 }"
      :close-button="true"
      close-button-position="top-right"
      :duration="4200"
      :toast-options="toastOptions"
    />
  </div>
</template>
