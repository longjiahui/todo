<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from "vue";
import { X } from "@lucide/vue";
import { Scroll } from "@anfo/scroll-vue";
import { createDialogExpose, useDialogContext, type DialogExposed } from "@anfo/vite-dialogs-plugin/runtime";
import { api, toTodoError } from "@/api";
import type { TagOption, Task } from "@/types";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import PriorityPicker from "@/components/PriorityPicker.vue";
import TagEditor from "@/components/TagEditor.vue";

const props = defineProps<{
  projectId: string;
  baseDate: string;
  existingTags: TagOption[];
}>();

const { resolve } = useDialogContext<Task | null>();
defineExpose<DialogExposed<Task | null>>(createDialogExpose<Task | null>());

const title = ref("");
const priority = ref(2);
const due = ref(props.baseDate);
const tags = ref<string[]>([]);
const note = ref("");
const error = ref("");
const saving = ref(false);
const titleEl = ref<InstanceType<typeof Input> | null>(null);
const tagEditorRef = ref<InstanceType<typeof TagEditor> | null>(null);

const canSubmit = computed(() => !saving.value);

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
  const delta = ((8 - dt.getDay()) % 7) || 7;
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

function cancel() {
  if (!saving.value) resolve(null);
}
function onOpenChange(open: boolean) {
  if (!open) cancel();
}
function onGlobalKey(e: KeyboardEvent) {
  if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    void submit();
  }
}
function onTitleKey(e: KeyboardEvent) {
  if (e.key === "Enter" && !e.isComposing) {
    e.preventDefault();
    void submit();
  }
}

function pickExistingTag(name: string) {
  if (!tags.value.includes(name) && tags.value.length < 8) tags.value = [...tags.value, name];
}

async function submit() {
  if (!canSubmit.value) return;
  tagEditorRef.value?.commitTag();
  const trimmed = title.value.trim();
  if (!trimmed) {
    error.value = "先写下任务标题";
    focusTitle();
    return;
  }
  error.value = "";
  saving.value = true;
  try {
    const created = await api.createTask(props.projectId, {
      title: trimmed,
      due: due.value || props.baseDate,
      priority: priority.value,
      tags: [...tags.value],
      note: note.value,
    });
    resolve(created);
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
          <p class="text-[11px] font-medium text-muted-foreground">快速记录</p>
          <DialogTitle class="text-lg leading-6 font-semibold">新增任务</DialogTitle>
          <DialogDescription class="sr-only">填写任务标题、优先级、到期日、标签与备注。</DialogDescription>
        </div>
        <Button type="button" variant="ghost" size="icon-sm" class="size-8 shrink-0 text-muted-foreground" aria-label="关闭" :disabled="saving" @click="cancel">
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
            <Input
              ref="titleEl"
              v-model="title"
              class="h-10 text-[15px] font-medium"
              type="text"
              maxlength="200"
              placeholder="写点什么，回车就行"
              @input="error = ''"
              @keydown="onTitleKey"
            />
          </label>

          <div class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-muted-foreground">优先级</span>
            <div>
              <PriorityPicker v-model="priority" />
            </div>
          </div>

          <div class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-muted-foreground">到期日</span>
            <div class="flex flex-wrap items-center gap-1.5">
              <button type="button" :class="chipClass(due === props.baseDate)" @click="due = props.baseDate">今天</button>
              <button type="button" :class="chipClass(due === tomorrow)" @click="due = tomorrow">明天</button>
              <button type="button" :class="chipClass(due === monday)" @click="due = monday">下周一</button>
              <Input v-model="due" class="h-8 w-[150px] rounded-lg text-xs" type="date" aria-label="选择到期日" />
              <span class="ml-1 text-xs font-medium text-muted-foreground">{{ dayLabel(due) }}</span>
            </div>
          </div>

          <div class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-muted-foreground">标签</span>
            <TagEditor ref="tagEditorRef" v-model="tags" @error="error = $event" />
            <div v-if="props.existingTags.length" class="flex flex-wrap items-center gap-1.5 text-[11.5px] font-medium text-muted-foreground">
              <span>已有标签</span>
              <button
                v-for="tg in props.existingTags.slice(0, 8)"
                :key="tg.name"
                type="button"
                class="motion-press rounded-full border border-dashed border-border px-2 py-0.5 text-[11.5px] text-muted-foreground hover:bg-accent hover:text-accent-foreground disabled:pointer-events-none disabled:opacity-50"
                :disabled="tags.includes(tg.name)"
                @click="pickExistingTag(tg.name)"
              >
                #{{ tg.name }}
              </button>
            </div>
          </div>

          <label class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-muted-foreground">备注</span>
            <Textarea v-model="note" rows="4" class="min-h-20 text-sm" placeholder="补充细节（可选）" />
          </label>
        </div>
      </Scroll>

      <footer class="flex flex-none flex-wrap items-center justify-end gap-2 border-t border-border/60 bg-muted/30 px-6 py-3.5">
        <Button type="button" variant="outline" class="h-9" :disabled="saving" @click="cancel">取消</Button>
        <Button type="button" class="h-9" :disabled="!canSubmit" @click="submit">{{ saving ? "添加中…" : "添加任务" }}</Button>
      </footer>
    </DialogContent>
  </Dialog>
</template>
