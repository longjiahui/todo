<script setup lang="ts">
import { vAutoAnimate } from "@formkit/auto-animate/vue";
import { CalendarDays } from "@lucide/vue";
import { Scroll } from "@anfo/scroll-vue";
import type { Task, UpcomingGroup } from "@/types";
import { listMotion } from "@/motion/presets";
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
  <aside class="flex min-h-0 min-w-0 flex-col" aria-label="接下来的安排">
    <div class="flex h-8 flex-none items-center gap-2 px-1">
      <CalendarDays class="size-4 text-muted-foreground" aria-hidden="true" />
      <h2 class="text-sm font-semibold">接下来</h2>
      <Badge variant="secondary" class="h-5 bg-muted px-1.5 text-[11px] font-medium text-muted-foreground tabular-nums">{{ props.count }}</Badge>
    </div>

    <Scroll class="flex max-h-[55vh] min-h-0 flex-col lg:max-h-none lg:flex-1 [&_.anfo-scroll__track]:z-20" viewport-class="pr-2.5 pb-1">
      <div v-if="!props.groups.length" class="mt-1.5 px-1 py-2 text-[13px] leading-6 text-muted-foreground">
        {{ props.filtered ? "没有匹配的安排。" : "未来没有安排。" }}
      </div>

      <div v-for="(g, i) in props.groups" :key="g.date" :class="i > 0 && 'mt-4'">
        <div class="flex items-baseline gap-2 px-1 pb-1.5">
          <span class="font-mono text-xs text-foreground/80">{{ g.label }}</span>
          <span class="text-xs text-muted-foreground">{{ g.human }}</span>
        </div>
        <ul v-auto-animate="listMotion" class="space-y-2">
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
    </Scroll>
  </aside>
</template>
