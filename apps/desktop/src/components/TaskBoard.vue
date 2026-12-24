<script setup lang="ts">
import { vAutoAnimate } from "@formkit/auto-animate/vue";
import type { BoardView, StatusFilter, Task } from "@/types";
import { listMotion } from "@/motion/presets";
import { Button } from "@/components/ui/button";
import BoardSection from "@/components/BoardSection.vue";
import TaskRow from "@/components/TaskRow.vue";

const props = defineProps<{
  board: BoardView;
  olderItems: Task[];
  nextCursor: string | null;
  status: StatusFilter;
  busyIds: Set<number>;
  loadingBoard: boolean;
}>();

const emit = defineEmits<{
  (e: "toggle", task: Task): void;
  (e: "edit", task: Task): void;
  (e: "delete", task: Task): void;
  (e: "reschedule", task: Task): void;
  (e: "tag", name: string): void;
  (e: "load-more"): void;
}>();
</script>

<template>
  <div class="space-y-5">
    <BoardSection v-if="props.status !== 'done' && props.board.overdue.length" title="逾期" :count="props.board.overdue.length" tone="overdue">
      <ul v-auto-animate="listMotion" class="space-y-2">
        <TaskRow
          v-for="t in props.board.overdue"
          :key="t.id"
          :task="t"
          mode="overdue"
          :base-date="props.board.date"
          :busy="props.busyIds.has(t.id)"
          @toggle="emit('toggle', $event)"
          @edit="emit('edit', $event)"
          @delete="emit('delete', $event)"
          @reschedule="emit('reschedule', $event)"
          @tag="emit('tag', $event)"
        />
      </ul>
    </BoardSection>

    <BoardSection v-if="props.status !== 'done' && props.board.today.length" title="今天" :count="props.board.today.length" tone="today">
      <ul v-auto-animate="listMotion" class="space-y-2">
        <TaskRow
          v-for="t in props.board.today"
          :key="t.id"
          :task="t"
          mode="today"
          :base-date="props.board.date"
          :busy="props.busyIds.has(t.id)"
          @toggle="emit('toggle', $event)"
          @edit="emit('edit', $event)"
          @delete="emit('delete', $event)"
          @reschedule="emit('reschedule', $event)"
          @tag="emit('tag', $event)"
        />
      </ul>
    </BoardSection>

    <BoardSection
      v-if="props.status !== 'open' && props.board.completedToday.length"
      title="已完成"
      :count="props.board.completedToday.length"
      tone="done"
    >
      <ul v-auto-animate="listMotion" class="space-y-2">
        <TaskRow
          v-for="t in props.board.completedToday"
          :key="t.id"
          :task="t"
          mode="done"
          :base-date="props.board.date"
          :busy="props.busyIds.has(t.id)"
          @toggle="emit('toggle', $event)"
          @edit="emit('edit', $event)"
          @delete="emit('delete', $event)"
          @reschedule="emit('reschedule', $event)"
          @tag="emit('tag', $event)"
        />
      </ul>
    </BoardSection>

    <BoardSection v-if="props.status === 'done'" title="更早完成" :count="props.board.older.total" tone="older">
      <ul v-if="props.olderItems.length" class="space-y-2">
        <TaskRow
          v-for="t in props.olderItems"
          :key="t.id"
          :task="t"
          mode="history"
          :base-date="props.board.date"
          :busy="props.busyIds.has(t.id)"
          @toggle="emit('toggle', $event)"
          @edit="emit('edit', $event)"
          @delete="emit('delete', $event)"
          @reschedule="emit('reschedule', $event)"
          @tag="emit('tag', $event)"
        />
      </ul>
      <p v-else class="px-1 py-4 text-[13.5px] text-muted-foreground">没有更早完成的任务。</p>
      <div v-if="props.nextCursor" class="flex justify-center px-4 pt-3 pb-1">
        <Button variant="outline" size="sm" :disabled="props.loadingBoard" @click="emit('load-more')">
          {{ props.loadingBoard ? "加载中…" : `显示更多（还有 ${Math.max(0, props.board.older.total - props.olderItems.length)} 条）` }}
        </Button>
      </div>
    </BoardSection>
  </div>
</template>
