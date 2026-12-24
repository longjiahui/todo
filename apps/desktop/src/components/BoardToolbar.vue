<script setup lang="ts">
import { ref } from "vue";
import { Loader2, Plus, Search, X } from "@lucide/vue";
import { Scroll } from "@anfo/scroll-vue";
import type { FilterCounts, StatusFilter, TagOption } from "@/types";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";

const props = defineProps<{
  status: StatusFilter;
  counts: FilterCounts;
  activeTag: string;
  tagOptions: TagOption[];
  loading: boolean;
}>();

const searchInput = defineModel<string>("searchInput", { required: true });

const emit = defineEmits<{
  (e: "search"): void;
  (e: "clear-search", focus: boolean): void;
  (e: "status-change", status: StatusFilter): void;
  (e: "tag-toggle", name: string): void;
  (e: "clear-tag"): void;
  (e: "create"): void;
}>();

const searchEl = ref<InstanceType<typeof Input> | null>(null);

const filters: { value: StatusFilter; label: string; countKey: keyof FilterCounts; ariaLabel?: string }[] = [
  { value: "all", label: "全部", countKey: "all" },
  { value: "open", label: "待办", countKey: "open" },
  { value: "done", label: "已完成", countKey: "done", ariaLabel: "已完成（含更早完成）" },
];

function onStatusChange(value: unknown) {
  const next = Array.isArray(value) ? value[0] : value;
  if (next === "all" || next === "open" || next === "done") {
    if (next !== props.status) emit("status-change", next);
  }
}

function onInput(e: Event) {
  searchInput.value = (e.target as HTMLInputElement).value;
  emit("search");
}

function focusSearch() {
  const el = searchEl.value?.$el as HTMLInputElement | undefined;
  el?.focus();
  el?.select();
}

defineExpose({ focusSearch });
</script>

<template>
  <div class="sticky top-0 z-30 -mx-4 bg-background/90 px-4 py-2 backdrop-blur">
    <div class="flex items-center gap-3">
      <ToggleGroup
        type="single"
        :model-value="status"
        aria-label="筛选任务"
        class="shrink-0 gap-0 rounded-xl bg-muted p-1"
        @update:model-value="onStatusChange"
      >
        <ToggleGroupItem
          v-for="f in filters"
          :key="f.value"
          :value="f.value"
          :aria-label="f.ariaLabel ?? f.label"
          :class="
            cn(
              'h-8 gap-1.5 rounded-lg px-3 text-sm font-medium text-muted-foreground hover:bg-transparent hover:text-foreground data-[state=on]:bg-card data-[state=on]:text-foreground data-[state=on]:shadow-sm',
            )
          "
        >
          {{ f.label }}
          <span
            :class="
              cn(
                'inline-block min-w-5 rounded-full bg-foreground/8 px-1.5 py-px text-center text-xs leading-4 tabular-nums',
                status === f.value && 'bg-primary/12 text-primary',
              )
            "
          >
            {{ counts[f.countKey] }}
          </span>
        </ToggleGroupItem>
      </ToggleGroup>

      <Scroll v-if="tagOptions.length || activeTag" axis="x" class="min-w-0 flex-1" viewport-class="pb-1.5" aria-label="按标签筛选">
        <div class="flex items-center gap-1.5 whitespace-nowrap">
          <span class="mr-0.5 text-xs font-medium text-muted-foreground">标签</span>
          <button
            type="button"
            class="inline-flex h-8 shrink-0 items-center rounded-full px-2.5 text-xs font-medium transition-colors"
            :class="cn(!activeTag ? 'bg-primary text-primary-foreground' : 'bg-muted/70 text-muted-foreground hover:bg-accent hover:text-foreground')"
            :aria-pressed="!activeTag"
            @click="emit('clear-tag')"
          >
            全部
          </button>
          <button
            v-for="tg in tagOptions"
            :key="tg.name"
            type="button"
            class="inline-flex h-8 max-w-[220px] shrink-0 items-center gap-1 rounded-full px-2.5 text-xs font-medium transition-colors"
            :class="cn(activeTag === tg.name ? 'bg-primary text-primary-foreground' : 'bg-muted/70 text-muted-foreground hover:bg-accent hover:text-foreground')"
            :aria-pressed="activeTag === tg.name"
            :title="`#${tg.name}`"
            @click="emit('tag-toggle', tg.name)"
          >
            <span class="truncate">#{{ tg.name }}</span>
            <small v-if="tg.openCount" :class="cn('font-mono text-[11px] tabular-nums', activeTag === tg.name ? 'text-primary-foreground/70' : 'text-muted-foreground')">
              {{ tg.openCount }}
            </small>
          </button>
          <button
            v-if="activeTag"
            type="button"
            class="inline-flex h-8 shrink-0 items-center gap-0.5 rounded-full px-2 text-xs font-medium text-muted-foreground transition-colors hover:text-foreground"
            @click="emit('clear-tag')"
          >
            <X class="size-3" aria-hidden="true" /> 清除标签
          </button>
        </div>
      </Scroll>
      <span v-else class="min-w-0 flex-1" />

      <div class="relative w-[200px] shrink-0 xl:w-[240px]">
        <Loader2 v-if="loading" class="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 animate-spin text-muted-foreground" aria-hidden="true" />
        <Search v-else class="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
        <Input
          ref="searchEl"
          :model-value="searchInput"
          type="search"
          placeholder="搜索任务、标签或备注"
          autocomplete="off"
          aria-label="搜索任务、标签或备注"
          class="h-9 rounded-lg bg-card pr-9 pl-9 text-sm shadow-none [&::-webkit-search-cancel-button]:hidden"
          @input="onInput"
          @keydown.esc.prevent="emit('clear-search', true)"
        />
        <button
          v-if="searchInput"
          type="button"
          class="absolute top-1/2 right-1.5 inline-flex size-7 -translate-y-1/2 items-center justify-center rounded-full text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
          aria-label="清除搜索"
          @click="emit('clear-search', true)"
        >
          <X class="size-3.5" aria-hidden="true" />
        </button>
      </div>

      <Button type="button" size="sm" class="h-9 shrink-0 gap-1.5 px-3.5" @click="emit('create')">
        <Plus class="size-4" aria-hidden="true" /> 新增
      </Button>
    </div>
  </div>
</template>
