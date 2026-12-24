<script setup lang="ts">
import { computed } from "vue";
import { CalendarClock, Pencil, Trash2 } from "@lucide/vue";
import type { Task } from "@/types";
import { cn } from "@/lib/utils";
import { Checkbox } from "@/components/ui/checkbox";
import { Button } from "@/components/ui/button";

const props = defineProps<{
  task: Task;
  mode: "overdue" | "today" | "done" | "history" | "upcoming";
  baseDate: string;
  busy?: boolean;
}>();

const emit = defineEmits<{
  (e: "toggle", task: Task): void;
  (e: "edit", task: Task): void;
  (e: "delete", task: Task): void;
  (e: "reschedule", task: Task): void;
  (e: "tag", name: string): void;
}>();

const isDone = computed(() => props.mode === "done" || props.mode === "history");
const isUpcoming = computed(() => props.mode === "upcoming");
const prioLabel = computed(() => `P${props.task.priority}`);
const prioName = computed(() => (props.task.priority === 1 ? "高" : props.task.priority === 2 ? "中" : "低"));

const prioClass = computed(() => {
  if (props.task.priority === 1) return "bg-primary/12 text-primary border border-primary/25";
  if (props.task.priority === 2) return "bg-secondary text-secondary-foreground";
  return "text-muted-foreground";
});

const upcomingTags = computed(() => props.task.tags.slice(0, 2));
const upcomingExtra = computed(() => Math.max(0, props.task.tags.length - 2));

function parseYmd(s: string): Date {
  const [y, m, d] = s.split("-").map(Number);
  return new Date(y, m - 1, d);
}
const overdueDays = computed(() => {
  if (props.mode !== "overdue") return 0;
  const a = parseYmd(props.baseDate).getTime();
  const b = parseYmd(props.task.due).getTime();
  return Math.max(1, Math.round((a - b) / 86400000));
});
const dueShort = computed(() => {
  const [y, m, d] = props.task.due.split("-");
  return props.task.due.startsWith(props.baseDate.slice(0, 4)) ? `${m}-${d}` : `${y}-${m}-${d}`;
});
const completedLabel = computed(() => {
  if (!props.task.completedAt) return "";
  const dt = new Date(props.task.completedAt);
  if (Number.isNaN(dt.getTime())) return "";
  const hm = `${String(dt.getHours()).padStart(2, "0")}:${String(dt.getMinutes()).padStart(2, "0")}`;
  const md = `${String(dt.getMonth() + 1).padStart(2, "0")}-${String(dt.getDate()).padStart(2, "0")}`;
  return props.mode === "done" ? hm : `${md} ${hm}`;
});
const showOriginalDue = computed(() => {
  if (props.mode === "done") return props.task.due !== props.baseDate;
  if (props.mode === "history") return true;
  return false;
});

function onCheckedChange() {
  if (props.busy) return;
  emit("toggle", props.task);
}
</script>

<template>
  <li
    v-if="isUpcoming"
    class="group/row flex items-start gap-2 rounded-xl border border-border/70 bg-card px-3 py-2.5 text-card-foreground shadow-sm transition-colors hover:bg-accent/30"
  >
    <span
      :class="
        cn(
          'mt-1 inline-flex h-[18px] min-w-6 items-center justify-center rounded-md px-1 text-[10px] font-medium leading-none tabular-nums',
          prioClass,
        )
      "
      :title="`${prioName}优先级`"
    >
      {{ prioLabel }}
    </span>
    <div class="min-w-0 flex-1">
      <button
        type="button"
        class="line-clamp-2 text-left text-sm leading-5 break-words text-foreground transition-colors hover:text-primary hover:underline"
        :title="task.title"
        @click="emit('edit', task)"
      >
        {{ task.title }}
      </button>
      <span v-if="task.tags.length" class="mt-1 flex flex-wrap items-center gap-1.5">
        <button
          v-for="tg in upcomingTags"
          :key="tg"
          type="button"
          class="motion-press text-[11px] leading-4 text-muted-foreground hover:text-primary hover:underline disabled:pointer-events-none"
          :disabled="busy"
          @click="emit('tag', tg)"
        >
          #{{ tg }}
        </button>
        <span v-if="upcomingExtra" class="text-[11px] text-muted-foreground">+{{ upcomingExtra }}</span>
      </span>
    </div>
    <Button
      type="button"
      variant="ghost"
      size="icon-sm"
      class="size-7 shrink-0 translate-x-1 text-muted-foreground opacity-0 transition-[opacity,translate] group-hover/row:translate-x-0 group-hover/row:opacity-100 group-focus-within/row:translate-x-0 group-focus-within/row:opacity-100 hover:text-foreground [@media(hover:none)]:translate-x-0 [@media(hover:none)]:opacity-100 [@media(pointer:coarse)]:translate-x-0 [@media(pointer:coarse)]:opacity-100"
      title="改期"
      aria-label="改期"
      :disabled="busy"
      @click="emit('reschedule', task)"
    >
      <CalendarClock class="size-4" aria-hidden="true" />
    </Button>
  </li>

  <li
    v-else
    :class="
      cn(
        'group/row motion-row relative grid grid-cols-[auto_auto_minmax(0,1fr)_auto] items-start gap-x-3 rounded-xl border border-border/70 bg-card px-4 py-3 text-card-foreground shadow-sm hover:bg-accent/30',
        busy && 'opacity-60',
      )
    "
  >
    <Checkbox
      class="mt-0.5 size-5 rounded-md border-input data-[state=checked]:border-primary data-[state=checked]:bg-primary data-[state=checked]:text-primary-foreground"
      :model-value="isDone"
      :disabled="busy"
      :aria-label="isDone ? `撤销完成：${task.title}` : `完成：${task.title}`"
      @update:model-value="onCheckedChange"
    />
    <span
      :class="
        cn(
          'mt-0.5 inline-flex h-5 min-w-6 items-center justify-center rounded-md px-1 text-[11px] font-medium leading-none tabular-nums',
          prioClass,
          isDone && 'opacity-60',
        )
      "
      :title="`${prioName}优先级`"
    >
      {{ prioLabel }}
    </span>
    <div class="min-w-0">
      <button
        type="button"
        :class="
          cn(
            'text-left text-[15px] leading-6 font-medium break-words text-foreground transition-colors [overflow-wrap:anywhere] hover:underline',
            isDone && 'text-muted-foreground line-through decoration-muted-foreground/60',
          )
        "
        @click="emit('edit', task)"
      >
        {{ task.title }}
      </button>
      <div v-if="task.tags.length" class="mt-1 flex flex-wrap gap-1.5">
        <button
          v-for="tg in task.tags"
          :key="tg"
          type="button"
          :class="
            cn(
              'motion-press rounded-md px-1.5 py-0.5 text-[11.5px] leading-4 break-all text-muted-foreground hover:bg-accent hover:text-accent-foreground disabled:pointer-events-none',
              isDone ? 'border border-border/60 bg-transparent' : 'bg-muted',
            )
          "
          title="按标签筛选"
          :aria-label="`按标签 #${tg} 筛选`"
          :disabled="busy"
          @click="emit('tag', tg)"
        >
          #{{ tg }}
        </button>
      </div>
      <p
        v-if="task.note"
        :class="cn('mt-1 line-clamp-3 text-[13px] leading-6 break-words whitespace-pre-wrap text-muted-foreground', isDone && 'opacity-80')"
      >
        {{ task.note }}
      </p>
      <div v-if="overdueDays || isDone" class="mt-1 flex flex-wrap items-center gap-x-2.5 gap-y-1">
        <span
          v-if="overdueDays"
          class="inline-flex items-center rounded-full bg-destructive/10 px-2 py-0.5 text-[11px] font-medium whitespace-nowrap text-destructive"
        >
          逾期 {{ overdueDays }} 天
        </span>
        <template v-if="isDone">
          <span v-if="showOriginalDue" class="text-xs text-muted-foreground">原定 {{ dueShort }}</span>
          <span class="font-mono text-xs text-muted-foreground">{{ completedLabel }}</span>
        </template>
      </div>
    </div>
    <div
      :class="
        cn(
          'flex items-center justify-end gap-0.5 self-start translate-x-1 opacity-0 transition-[opacity,translate] duration-[var(--motion-fast)] ease-[var(--motion-ease-out)] group-hover/row:translate-x-0 group-hover/row:opacity-100 group-focus-within/row:translate-x-0 group-focus-within/row:opacity-100 [@media(hover:none)]:translate-x-0 [@media(hover:none)]:opacity-100 [@media(pointer:coarse)]:translate-x-0 [@media(pointer:coarse)]:opacity-100',
          isDone ? 'w-16' : 'w-24',
        )
      "
    >
      <Button
        v-if="!isDone"
        type="button"
        variant="ghost"
        size="icon-sm"
        class="size-8 text-muted-foreground hover:text-foreground"
        title="改期"
        aria-label="改期"
        :disabled="busy"
        @click="emit('reschedule', task)"
      >
        <CalendarClock class="size-4" aria-hidden="true" />
      </Button>
      <Button
        type="button"
        variant="ghost"
        size="icon-sm"
        class="size-8 text-muted-foreground hover:text-foreground"
        title="编辑"
        aria-label="编辑"
        :disabled="busy"
        @click="emit('edit', task)"
      >
        <Pencil class="size-4" aria-hidden="true" />
      </Button>
      <Button
        type="button"
        variant="ghost"
        size="icon-sm"
        class="size-8 text-muted-foreground hover:bg-destructive/10 hover:text-destructive"
        title="删除"
        aria-label="删除"
        :disabled="busy"
        @click="emit('delete', task)"
      >
        <Trash2 class="size-4" aria-hidden="true" />
      </Button>
    </div>
  </li>
</template>
