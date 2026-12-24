<script setup lang="ts">
import { computed, ref } from "vue";
import { X } from "@lucide/vue";
import { createDialogExpose, useDialogContext, type DialogExposed } from "@anfo/vite-dialogs-plugin/runtime";
import { api, toTodoError } from "@/api";
import type { Task } from "@/types";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

const props = defineProps<{ projectId: string; task: Task; baseDate: string }>();

const { resolve } = useDialogContext<Task | null>();
defineExpose<DialogExposed<Task | null>>(createDialogExpose<Task | null>());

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

const due = ref(props.task.due);
const saving = ref(false);
const error = ref("");
const today = computed(() => props.baseDate);
const tomorrow = computed(() => addDays(props.baseDate, 1));
const monday = computed(() => nextMonday(props.baseDate));
const changed = computed(() => due.value !== props.task.due && !!due.value);

function cancel() {
  if (!saving.value) resolve(null);
}

function onOpenChange(open: boolean) {
  if (!open) cancel();
}

async function save() {
  if (!changed.value || saving.value) return;
  saving.value = true;
  error.value = "";
  try {
    const task = await api.rescheduleTask(props.projectId, props.task.id, due.value);
    resolve(task);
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
    <DialogContent :show-close-button="false" class="gap-0 overflow-hidden rounded-2xl p-0 ease-[var(--motion-ease-out)] sm:max-w-[420px]">
      <DialogHeader class="space-y-1 border-b border-border/60 px-6 pt-5 pb-4 text-left">
        <p class="text-[11px] font-medium text-muted-foreground">只改到期日</p>
        <div class="flex items-start justify-between gap-3">
          <DialogTitle class="text-lg leading-6 font-semibold break-words">改期「{{ props.task.title }}」</DialogTitle>
          <Button type="button" variant="ghost" size="icon-sm" class="size-8 shrink-0 text-muted-foreground" aria-label="关闭" :disabled="saving" @click="cancel">
            <X class="size-4" aria-hidden="true" />
          </Button>
        </div>
        <DialogDescription class="sr-only">选择新的到期日，只改日期，不动标题、标签和备注。</DialogDescription>
      </DialogHeader>

      <div class="space-y-3 px-6 py-4">
        <div v-if="error" class="motion-enter-fade rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-[13px] text-destructive" role="alert">
          {{ error }}
        </div>
        <div class="flex flex-wrap items-center gap-1.5">
          <button type="button" :class="chipClass(due === today)" @click="due = today">今天</button>
          <button type="button" :class="chipClass(due === tomorrow)" @click="due = tomorrow">明天</button>
          <button type="button" :class="chipClass(due === monday)" @click="due = monday">下周一</button>
          <Input v-model="due" class="h-8 w-[150px] rounded-lg text-xs" type="date" aria-label="选择到期日" />
        </div>
        <p class="text-xs leading-6 text-muted-foreground">
          当前：{{ props.task.due }} → 改到 {{ due || "—" }}。只改日期，不动标题、标签和备注。
        </p>
      </div>

      <footer class="flex items-center justify-end gap-2 border-t border-border/60 bg-muted/30 px-6 py-3.5">
        <Button type="button" variant="outline" class="h-9" :disabled="saving" @click="cancel">取消</Button>
        <Button type="button" class="h-9" :disabled="!changed || saving" @click="save">{{ saving ? "保存中…" : "保存改期" }}</Button>
      </footer>
    </DialogContent>
  </Dialog>
</template>
