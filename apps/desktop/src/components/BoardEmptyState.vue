<script setup lang="ts">
import { computed } from "vue";
import { CalendarClock, CheckCheck, ClipboardList, SearchX, Tag } from "@lucide/vue";
import type { EmptyState } from "@/lib/empty-state";
import { Button } from "@/components/ui/button";

const props = defineProps<{ empty: EmptyState; query: string }>();

const emit = defineEmits<{
  (e: "add"): void;
  (e: "clear-search"): void;
  (e: "clear-tag"): void;
  (e: "search-history"): void;
  (e: "clear-filters"): void;
}>();

const allDone = computed(() => props.empty.title === "今天的任务都完成了");

const icon = computed(() => {
  if (props.empty.showAdd) return ClipboardList;
  if (props.empty.historyHint || props.empty.showClearSearch) return SearchX;
  if (props.empty.showClearTag) return Tag;
  if (allDone.value) return CheckCheck;
  if (props.empty.showClearFilters) return CalendarClock;
  return ClipboardList;
});
</script>

<template>
  <div class="motion-enter-soft rounded-2xl border border-border/70 bg-card px-6 py-16 text-center text-card-foreground shadow-sm">
    <div :class="allDone && 'motion-done-pop'" class="mx-auto flex size-12 items-center justify-center rounded-full bg-accent text-primary">
      <component :is="icon" class="size-5" aria-hidden="true" />
    </div>
    <p class="mt-4 text-base font-medium text-foreground">{{ props.empty.title }}</p>
    <p class="mx-auto mt-1 max-w-[44ch] text-[13px] leading-6 text-muted-foreground">{{ props.empty.text }}</p>
    <div class="mt-4 flex flex-wrap justify-center gap-2">
      <Button v-if="props.empty.showAdd" size="sm" @click="emit('add')">添加第一项任务</Button>
      <Button v-if="props.empty.historyHint" size="sm" @click="emit('search-history')">
        在已完成历史中搜索「{{ props.query }}」
      </Button>
      <Button v-if="props.empty.showClearSearch" variant="outline" size="sm" @click="emit('clear-search')">清除搜索</Button>
      <Button v-if="props.empty.showClearTag" variant="outline" size="sm" @click="emit('clear-tag')">清除标签筛选</Button>
      <Button v-if="props.empty.showClearFilters" variant="outline" size="sm" @click="emit('clear-filters')">查看全部今天</Button>
    </div>
  </div>
</template>
