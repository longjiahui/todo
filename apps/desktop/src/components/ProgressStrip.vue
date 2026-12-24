<script setup lang="ts">
import type { Stats } from "@/types";

const props = defineProps<{ stats: Stats }>();

function meterLabel(): string {
  const s = props.stats;
  return `今日共 ${s.total} 项：已完成 ${s.doneToday}，逾期 ${s.overdue}，今日待办 ${s.dueToday}`;
}
</script>

<template>
  <div class="flex flex-none items-center gap-3 rounded-xl border border-border/70 bg-card px-3 py-2 text-card-foreground shadow-sm">
    <span class="shrink-0 text-xs font-medium text-muted-foreground">今日进度</span>
    <span class="shrink-0 text-sm font-semibold text-foreground tabular-nums">{{ props.stats.percent }}%</span>
    <div class="flex h-1.5 min-w-[60px] flex-1 gap-0.5 overflow-hidden" role="img" :aria-label="meterLabel()">
      <template v-if="props.stats.total">
        <span
          v-if="props.stats.doneToday"
          class="h-full min-w-[4px] rounded-full bg-primary transition-[flex-grow] duration-300"
          :style="{ flexGrow: props.stats.doneToday }"
        />
        <span
          v-if="props.stats.overdue"
          class="h-full min-w-[4px] rounded-full bg-destructive transition-[flex-grow] duration-300"
          :style="{ flexGrow: props.stats.overdue }"
        />
        <span
          v-if="props.stats.dueToday"
          class="h-full min-w-[4px] rounded-full bg-muted-foreground/40 transition-[flex-grow] duration-300"
          :style="{ flexGrow: props.stats.dueToday }"
        />
      </template>
      <span v-else class="h-full flex-1 rounded-full bg-muted" />
    </div>
    <ul class="flex shrink-0 items-center gap-3 text-xs text-muted-foreground">
      <li class="inline-flex items-center gap-1 whitespace-nowrap">
        <span class="size-1.5 rounded-full bg-primary" aria-hidden="true" />已完成
        <b class="font-semibold text-foreground tabular-nums">{{ props.stats.doneToday }}</b>
      </li>
      <li class="inline-flex items-center gap-1 whitespace-nowrap">
        <span class="size-1.5 rounded-full bg-destructive" aria-hidden="true" />逾期
        <b class="font-semibold text-foreground tabular-nums">{{ props.stats.overdue }}</b>
      </li>
      <li class="inline-flex items-center gap-1 whitespace-nowrap">
        <span class="size-1.5 rounded-full bg-muted-foreground/40" aria-hidden="true" />今日待办
        <b class="font-semibold text-foreground tabular-nums">{{ props.stats.dueToday }}</b>
      </li>
    </ul>
  </div>
</template>
