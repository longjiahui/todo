<script setup lang="ts">
import type { TodoErrorShape } from "@/types";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";

defineProps<{ error: TodoErrorShape | null }>();
const emit = defineEmits<{ (e: "retry"): void }>();
</script>

<template>
  <section v-if="error" class="mt-5 rounded-2xl border border-border/70 bg-card px-6 py-16 text-center shadow-sm">
    <p class="text-base font-medium text-foreground">无法读取这个项目</p>
    <p class="mx-auto mt-1 max-w-[44ch] text-[13px] leading-6 break-words text-muted-foreground">{{ error.message }}</p>
    <Button variant="outline" size="sm" class="mt-4" @click="emit('retry')">重试</Button>
  </section>

  <div v-else class="mt-5 rounded-2xl border border-border/70 bg-card p-4 shadow-sm" aria-busy="true">
    <span class="sr-only">正在读取今日待办…</span>
    <Skeleton class="h-9 w-full max-w-xl" />
    <div class="mt-4 space-y-3">
      <div v-for="i in 4" :key="i" class="flex items-center gap-3">
        <Skeleton class="size-5 rounded-md" />
        <Skeleton class="h-5 w-6" />
        <Skeleton class="h-4 flex-1" :class="i === 2 ? 'max-w-[55%]' : 'max-w-[75%]'" />
      </div>
    </div>
  </div>
</template>
