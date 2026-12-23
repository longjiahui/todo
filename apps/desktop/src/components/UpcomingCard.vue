<script setup lang="ts">
import { CalendarDays } from "@lucide/vue";
import type { Task, UpcomingGroup } from "@/types";
import { Badge } from "@/components/ui/badge";
import TaskRow from "@/components/TaskRow.vue";

const props = defineProps<{
  groups: UpcomingGroup[];
  count: number;
  filtered: boolean;
  baseDate: string;
}>();

const emit = defineEmits<{
  (e: "edit", task: Task): void;
  (e: "reschedule", task: Task): void;
  (e: "tag", name: string): void;
  (e: "toggle", task: Task): void;
  (e: "delete", task: Task): void;
}>();
</script>

<template>
  <aside
    class="rounded-2xl border border-border/70 bg-card text-card-foreground shadow-sm lg:sticky lg:top-[62px] lg:max-h-[calc(100vh-78px)] lg:overflow-y-auto"
    aria-label="接下来的安排"
  >
    <div class="flex h-11 items-center gap-2 px-4">
      <CalendarDays class="size-4 text-muted-foreground" aria-hidden="true" />
      <h2 class="text-sm font-semibold">接下来</h2>
      <Badge variant="secondary" class="h-5 bg-muted px-1.5 text-[11px] font-medium text-muted-foreground tabular-nums">{{ props.count }}</Badge>
    </div>

    <div v-if="!props.groups.length" class="px-4 pb-4 text-[13px] leading-6 text-muted-foreground">
      {{ props.filtered ? "没有匹配的安排。" : "未来没有安排。" }}
    </div>

    <div v-for="(g, i) in props.groups" :key="g.date" :class="i > 0 && 'border-t border-border/60'">
      <div class="flex items-baseline gap-2 px-4 pt-3 pb-1">
        <span class="font-mono text-xs text-foreground/80">{{ g.label }}</span>
        <span class="text-xs text-muted-foreground">{{ g.human }}</span>
      </div>
      <ul class="pb-1">
        <TaskRow
          v-for="t in g.tasks"
          :key="t.id"
          :task="t"
          mode="upcoming"
          :base-date="props.baseDate"
          :busy="false"
          @edit="emit('edit', $event)"
          @reschedule="emit('reschedule', $event)"
          @tag="emit('tag', $event)"
          @toggle="emit('toggle', $event)"
          @delete="emit('delete', $event)"
        />
      </ul>
    </div>
  </aside>
</template>
