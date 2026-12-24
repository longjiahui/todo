<script setup lang="ts">
defineProps<{
  hero: { dateLabel: string; weekday: string };
  note?: string;
}>();
</script>

<template>
  <header class="flex flex-none flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
    <h1 class="flex flex-wrap items-baseline gap-x-2.5 gap-y-0.5">
      <span class="text-base font-semibold tracking-tight text-foreground">今日待办</span>
      <span class="text-sm text-muted-foreground">{{ hero.dateLabel }} {{ hero.weekday }}</span>
    </h1>
    <span v-if="note" class="text-sm text-muted-foreground">{{ note }}</span>
  </header>
</template>
