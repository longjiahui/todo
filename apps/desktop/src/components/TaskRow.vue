<script setup lang="ts">
import { computed } from "vue";
import { CalendarClock, Check, Pencil, Trash2 } from "lucide-vue-next";
import type { Task } from "../types";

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

function parseYmd(s: string): Date {
  const [y, m, d] = s.split("-").map(Number);
  return new Date(y, m - 1, d);
}
function ymd(d: Date): string {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}
function addDays(s: string, n: number): string {
  const d = parseYmd(s);
  d.setDate(d.getDate() + n);
  return ymd(d);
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
const _unusedAddDays = addDays;
</script>

<template>
  <li v-if="isUpcoming" class="up-task">
    <span class="up-prio" :class="`p${task.priority}`">{{ prioLabel }}</span>
    <div class="up-body">
      <button type="button" class="up-title" @click="emit('edit', task)">{{ task.title }}</button>
      <span v-if="task.tags.length" class="up-tags">
        <button v-for="tg in task.tags" :key="tg" type="button" class="up-tag" :disabled="busy" @click="emit('tag', tg)">#{{ tg }}</button>
      </span>
    </div>
    <button type="button" class="icon-btn on-dark" title="改期" aria-label="改期" :disabled="busy" @click="emit('reschedule', task)">
      <CalendarClock :size="16" :stroke-width="2.2" aria-hidden="true" />
    </button>
  </li>
  <li v-else class="task" :class="{ 'is-done': isDone, 'is-busy': busy }">
    <button
      type="button"
      class="check-btn"
      :class="{ checked: isDone }"
      role="checkbox"
      :aria-checked="isDone"
      :aria-label="isDone ? `撤销完成：${task.title}` : `完成：${task.title}`"
      :disabled="busy"
      @click="emit('toggle', task)"
    >
      <Check v-if="isDone" :size="15" :stroke-width="3.2" aria-hidden="true" />
    </button>
    <span class="prio" :class="`p${task.priority}`" :title="`${prioName}优先级`">{{ prioLabel }}</span>
    <div class="task-body">
      <div class="task-headline">
        <button type="button" class="title-text" @click="emit('edit', task)">{{ task.title }}</button>
        <span v-if="task.tags.length" class="task-tags">
          <button v-for="tg in task.tags" :key="tg" type="button" class="tag" title="按标签筛选" :aria-label="`按标签 #${tg} 筛选`" :disabled="busy" @click="emit('tag', tg)">#{{ tg }}</button>
        </span>
      </div>
      <p v-if="task.note" class="task-note">{{ task.note }}</p>
      <div v-if="overdueDays || isDone" class="task-meta-inline">
        <span v-if="overdueDays" class="overdue-pill">逾期 {{ overdueDays }} 天</span>
        <template v-if="isDone">
          <span v-if="showOriginalDue" class="was-due">原定 {{ dueShort }}</span>
          <span class="time">{{ completedLabel }}</span>
        </template>
      </div>
    </div>
    <div class="task-actions">
      <button v-if="!isDone" type="button" class="icon-btn" title="改期" aria-label="改期" :disabled="busy" @click="emit('reschedule', task)">
        <CalendarClock :size="17" :stroke-width="2.1" aria-hidden="true" />
      </button>
      <button type="button" class="icon-btn" title="编辑" aria-label="编辑" :disabled="busy" @click="emit('edit', task)">
        <Pencil :size="16" :stroke-width="2.1" aria-hidden="true" />
      </button>
      <button type="button" class="icon-btn danger" title="删除" aria-label="删除" :disabled="busy" @click="emit('delete', task)">
        <Trash2 :size="16" :stroke-width="2.1" aria-hidden="true" />
      </button>
    </div>
  </li>
</template>
