<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { Trash2, X } from "@lucide/vue";
import { Scroll } from "@anfo/scroll-vue";
import { createDialogExpose, useDialogContext, type DialogExposed } from "@anfo/vite-dialogs-plugin/runtime";
import { api, toTodoError } from "@/api";
import type { Task, TaskPatch } from "@/types";
import { editCloseRequest } from "@/lib/dialog-bridge";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import PriorityPicker from "@/components/PriorityPicker.vue";
import TagEditor from "@/components/TagEditor.vue";

type TaskEditResult =
  | { action: "saved"; task: Task }
  | { action: "delete"; task: Task }
  | { action: "close-window" }
  | { action: "closed" };

const props = defineProps<{
  projectId: string;
  task: Task;
  baseDate: string;
}>();

const { resolve } = useDialogContext<TaskEditResult>();
defineExpose<DialogExposed<TaskEditResult>>(createDialogExpose<TaskEditResult>());

const title = ref(props.task.title);
const priority = ref(props.task.priority);
const due = ref(props.task.due);
const tags = ref<string[]>([...props.task.tags]);
const note = ref(props.task.note);
const titleEl = ref<InstanceType<typeof Input> | null>(null);
const tagEditorRef = ref<InstanceType<typeof TagEditor> | null>(null);
const error = ref("");
const saving = ref(false);
const confirmingDiscard = ref<false | "close" | "window">(false);

const original = {
  title: props.task.title,
  priority: props.task.priority,
  due: props.task.due,
  tags: props.task.tags.join("\u0000"),
  note: props.task.note,
};
const dirty = computed(
  () =>
    title.value.trim() !== original.title ||
    priority.value !== original.priority ||
    due.value !== original.due ||
    tags.value.join("\u0000") !== original.tags ||
    note.value !== original.note,
);
const canSave = computed(() => dirty.value && title.value.trim().length > 0 && !saving.value);

watch(
  dirty,
  (v) => {
    void api.setWindowDirty(v).catch(() => undefined);
  },
  { immediate: true },
);

watch(editCloseRequest, () => handleWindowClose());

function focusTitle() {
  const el = titleEl.value?.$el as HTMLInputElement | undefined;
  el?.focus();
}

onMounted(() => {
  window.addEventListener("keydown", onGlobalKey);
  nextTick(() => focusTitle());
});
onBeforeUnmount(() => {
  window.removeEventListener("keydown", onGlobalKey);
  void api.setWindowDirty(false).catch(() => undefined);
});

function addDays(ymd: string, n: number): string {
  const [y, m, d] = ymd.split("-").map(Number);
  const dt = new Date(y, m - 1, d);
  dt.setDate(dt.getDate() + n);
  return `${dt.getFullYear()}-${String(dt.getMonth() + 1).padStart(2, "0")}-${String(dt.getDate()).padStart(2, "0")}`;
}
function nextMonday(ymd: string): string {
  const [y, m, d] = ymd.split("-").map(Number);
  const dt = new Date(y, m - 1, d);
  const dow = dt.getDay();
  const delta = ((8 - dow) % 7) || 7;
  return addDays(ymd, delta);
}
const tomorrow = computed(() => addDays(props.baseDate, 1));
const monday = computed(() => nextMonday(props.baseDate));
const dayLabel = (ymd: string) => {
  if (ymd === props.baseDate) return "今天";
  if (ymd === tomorrow.value) return "明天";
  if (ymd === monday.value) return "下周一";
  const [, m, d] = ymd.split("-");
  return `${Number(m)}月${Number(d)}日`;
};

function commitTag() {
  tagEditorRef.value?.commitTag();
}

function setError(message: string) {
  error.value = message;
}

function attemptClose() {
  if (saving.value) return;
  commitTag();
  if (dirty.value) confirmingDiscard.value = "close";
  else resolve({ action: "closed" });
}
function requestDismiss() {
  if (saving.value) return;
  if (confirmingDiscard.value) {
    confirmingDiscard.value = false;
    return;
  }
  attemptClose();
}
function onOpenChange(open: boolean) {
  if (!open) requestDismiss();
}
function confirmDiscard() {
  const mode = confirmingDiscard.value;
  confirmingDiscard.value = false;
  if (mode === "window") resolve({ action: "close-window" });
  else resolve({ action: "closed" });
}
function handleWindowClose() {
  if (saving.value) return;
  commitTag();
  if (dirty.value) {
    confirmingDiscard.value = "window";
    return;
  }
  resolve({ action: "close-window" });
}
function onGlobalKey(e: KeyboardEvent) {
  if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    void save();
  }
}

async function save() {
  if (!canSave.value) return;
  commitTag();
  if (!title.value.trim()) {
    error.value = "任务标题不能为空";
    return;
  }
  error.value = "";
  saving.value = true;
  const patch: TaskPatch = {
    title: title.value,
    priority: priority.value,
    tags: [...tags.value],
    note: note.value,
  };
  if (!props.task.done) patch.due = due.value;
  try {
    const updated = await api.updateTask(props.projectId, props.task.id, patch);
    resolve({ action: "saved", task: updated });
  } catch (e) {
    error.value = toTodoError(e).message;
  } finally {
    saving.value = false;
  }
}

const chipClass = (active: boolean) =>
  cn(
    "motion-press inline-flex h-8 items-center rounded-lg px-2.5 text-xs font-medium disabled:pointer-events-none disabled:opacity-50",
    active ? "bg-foreground text-background" : "border border-border bg-background text-foreground hover:bg-accent",
  );
</script>

<template>
  <Dialog :open="true" @update:open="onOpenChange">
    <DialogContent :show-close-button="false" class="flex max-h-[calc(100vh-48px)] flex-col gap-0 overflow-hidden rounded-2xl p-0 ease-[var(--motion-ease-out)] sm:max-w-[560px]">
      <header class="flex flex-none items-start justify-between gap-3 border-b border-border/60 px-6 pt-5 pb-4">
        <div class="min-w-0">
          <p class="text-[11px] font-medium text-muted-foreground">任务 #{{ props.task.id }}</p>
          <DialogTitle class="text-lg leading-6 font-semibold">编辑任务</DialogTitle>
          <DialogDescription class="sr-only">编辑任务标题、优先级、到期日、标签与备注。</DialogDescription>
        </div>
        <Button type="button" variant="ghost" size="icon-sm" class="size-8 shrink-0 text-muted-foreground" aria-label="关闭" :disabled="saving" @click="attemptClose">
          <X class="size-4" aria-hidden="true" />
        </Button>
      </header>

      <Scroll class="flex min-h-0 flex-1 flex-col" viewport-class="px-6 py-4">
        <div class="space-y-4">
        <div v-if="error" class="motion-enter-fade rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-[13px] font-medium text-destructive" role="alert">
          {{ error }}
        </div>

        <label class="flex flex-col gap-1.5">
          <span class="text-xs font-medium text-muted-foreground">标题</span>
          <Input ref="titleEl" v-model="title" class="h-10 text-[15px] font-medium" type="text" maxlength="200" @input="error = ''" />
        </label>

        <div class="flex flex-col gap-1.5">
          <span class="text-xs font-medium text-muted-foreground">优先级</span>
          <div>
            <PriorityPicker v-model="priority" />
          </div>
        </div>

        <div class="flex flex-col gap-1.5">
          <span class="text-xs font-medium text-muted-foreground">到期日</span>
          <p v-if="props.task.done" class="text-xs leading-5 text-muted-foreground">先撤销完成再改期。</p>
          <div :class="cn('flex flex-wrap items-center gap-1.5', props.task.done && 'opacity-55')">
            <button type="button" :class="chipClass(due === props.baseDate)" :disabled="props.task.done" @click="due = props.baseDate">今天</button>
            <button type="button" :class="chipClass(due === tomorrow)" :disabled="props.task.done" @click="due = tomorrow">明天</button>
            <button type="button" :class="chipClass(due === monday)" :disabled="props.task.done" @click="due = monday">下周一</button>
            <Input v-model="due" class="h-8 w-[150px] rounded-lg text-xs" type="date" aria-label="选择到期日" :disabled="props.task.done" />
            <span class="ml-1 text-xs font-medium text-muted-foreground">{{ dayLabel(due) }}</span>
          </div>
        </div>

        <div class="flex flex-col gap-1.5">
          <span class="text-xs font-medium text-muted-foreground">标签</span>
          <TagEditor ref="tagEditorRef" v-model="tags" aria-label="添加标签" @error="setError" />
        </div>

        <label class="flex flex-col gap-1.5">
          <span class="text-xs font-medium text-muted-foreground">备注</span>
          <Textarea v-model="note" rows="5" class="min-h-24 text-sm" placeholder="补充细节（可选）" />
        </label>
        </div>
      </Scroll>

      <Transition name="motion-footer" mode="out-in">
        <footer
          v-if="confirmingDiscard"
          key="confirm"
          class="flex flex-none flex-wrap items-center justify-between gap-2 border-t border-border/60 bg-destructive/5 px-6 py-3.5"
          role="alert"
        >
          <span class="text-[13px] font-medium text-foreground">
            {{ confirmingDiscard === "window" ? "放弃未保存的修改并关闭窗口？" : "放弃未保存的修改？" }}
          </span>
          <div class="flex items-center gap-2">
            <Button type="button" variant="outline" size="sm" class="h-9" @click="confirmingDiscard = false">继续编辑</Button>
            <Button type="button" variant="destructive" size="sm" class="h-9" @click="confirmDiscard">
              {{ confirmingDiscard === "window" ? "放弃并关闭" : "放弃修改" }}
            </Button>
          </div>
        </footer>
        <footer
          v-else
          key="normal"
          class="flex flex-none flex-wrap items-center justify-between gap-2 border-t border-border/60 bg-muted/30 px-6 py-3.5"
        >
          <Button
            type="button"
            variant="ghost"
            size="sm"
            class="text-destructive hover:bg-destructive/10 hover:text-destructive"
            :disabled="saving"
            @click="resolve({ action: 'delete', task: props.task })"
          >
            <Trash2 class="size-4" aria-hidden="true" /> 删除任务
          </Button>
          <div class="flex items-center gap-2">
            <Button type="button" variant="outline" class="h-9" :disabled="saving" @click="attemptClose">取消</Button>
            <Button type="button" class="h-9" :disabled="!canSave" @click="save">{{ saving ? "保存中…" : "保存 Ctrl+Enter" }}</Button>
          </div>
        </footer>
      </Transition>
    </DialogContent>
  </Dialog>
</template>
