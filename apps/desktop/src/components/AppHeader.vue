<script setup lang="ts">
import type { Stats } from "@/types";
import { Skeleton } from "@/components/ui/skeleton";

const props = defineProps<{
  hero: { dateLabel: string; weekday: string; dayNumber: string; monthCn: string; year: string };
  stats: Stats | null;
  loading: boolean;
  note?: string;
}>();

function meterLabel(): string {
  const s = props.stats;
  if (!s) return "任务构成";
  return `今日共 ${s.total} 项：已完成 ${s.doneToday}，逾期 ${s.overdue}，今日待办 ${s.dueToday}`;
}
</script>

<template>
  <header class="grid gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(280px,360px)] lg:items-end">
    <div class="min-w-0">
      <p class="text-xs font-medium text-muted-foreground">今日待办 · {{ hero.dateLabel }} {{ hero.weekday }}</p>
      <h1 class="sr-only">{{ hero.dateLabel }} {{ hero.weekday }}</h1>
      <div class="mt-1.5 flex items-end gap-3" aria-hidden="true">
        <span class="text-[52px] leading-[0.9] font-semibold tracking-tight text-foreground tabular-nums">{{ hero.dayNumber }}</span>
        <span class="flex flex-col gap-0.5 pb-0.5">
          <span class="text-[22px] leading-tight font-medium text-foreground">{{ hero.monthCn }}</span>
          <span class="text-sm leading-tight text-muted-foreground">
            {{ hero.weekday }} · <span class="font-mono">{{ hero.year }}</span>
          </span>
        </span>
      </div>
    </div>

    <div v-if="note" class="hidden pb-1 text-sm text-muted-foreground lg:block lg:text-right">{{ note }}</div>
    <div v-else class="rounded-2xl border border-border/70 bg-card p-4 text-card-foreground shadow-sm">
      <div class="flex items-baseline justify-between gap-3 text-xs">
        <span class="font-medium text-muted-foreground">今日进度</span>
        <span class="text-right text-muted-foreground">
          {{ loading ? "正在读取…" : !stats ? "—" : stats.total ? `已完成 ${stats.doneToday} / ${stats.total} 项` : "今天还没有任务" }}
        </span>
      </div>
      <div class="mt-1 flex items-baseline gap-1">
        <Skeleton v-if="loading" class="h-9 w-24" />
        <template v-else>
          <span class="text-4xl leading-none font-semibold tracking-tight text-foreground tabular-nums">{{ stats ? stats.percent : "—" }}</span>
          <span v-if="stats" class="text-base font-medium text-muted-foreground">%</span>
        </template>
      </div>
      <div class="mt-3 flex h-2 gap-0.5 overflow-hidden" role="img" :aria-label="meterLabel()">
        <template v-if="loading">
          <Skeleton class="h-full flex-1" />
        </template>
        <template v-else-if="stats && stats.total">
          <span v-if="stats.doneToday" class="h-full min-w-[6px] rounded-full bg-primary transition-[flex-grow] duration-300" :style="{ flexGrow: stats.doneToday }" />
          <span v-if="stats.overdue" class="h-full min-w-[6px] rounded-full bg-destructive transition-[flex-grow] duration-300" :style="{ flexGrow: stats.overdue }" />
          <span v-if="stats.dueToday" class="h-full min-w-[6px] rounded-full bg-muted-foreground/40 transition-[flex-grow] duration-300" :style="{ flexGrow: stats.dueToday }" />
        </template>
        <span v-else class="h-full flex-1 rounded-full bg-muted" />
      </div>
      <ul class="mt-3 flex flex-wrap gap-x-4 gap-y-1 text-xs text-muted-foreground">
        <li class="inline-flex items-center gap-1.5 whitespace-nowrap">
          <span class="size-2 rounded-full bg-primary" aria-hidden="true" />已完成
          <b class="font-semibold text-foreground tabular-nums">{{ stats ? stats.doneToday : "—" }}</b>
        </li>
        <li class="inline-flex items-center gap-1.5 whitespace-nowrap">
          <span class="size-2 rounded-full bg-destructive" aria-hidden="true" />逾期
          <b class="font-semibold text-foreground tabular-nums">{{ stats ? stats.overdue : "—" }}</b>
        </li>
        <li class="inline-flex items-center gap-1.5 whitespace-nowrap">
          <span class="size-2 rounded-full bg-muted-foreground/40" aria-hidden="true" />今日待办
          <b class="font-semibold text-foreground tabular-nums">{{ stats ? stats.dueToday : "—" }}</b>
        </li>
      </ul>
    </div>
  </header>
</template>
