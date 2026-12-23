<script setup lang="ts">
import { cn } from "@/lib/utils";
import { Badge } from "@/components/ui/badge";

const props = defineProps<{ title: string; count: number; tone: "overdue" | "today" | "done" | "older" }>();

const dotClass = cn(
  props.tone === "overdue" && "bg-destructive",
  props.tone === "today" && "bg-primary",
  props.tone === "done" && "bg-muted-foreground/50",
  props.tone === "older" && "bg-border",
);
</script>

<template>
  <section :aria-label="props.title" :class="cn(props.tone === 'overdue' && 'bg-destructive/[0.05]')">
    <div class="flex h-11 items-center gap-2 px-4">
      <span :class="cn('size-2 rounded-full', dotClass)" aria-hidden="true" />
      <h2 class="text-sm font-semibold">{{ props.title }}</h2>
      <Badge variant="secondary" class="h-5 bg-muted px-1.5 text-[11px] font-medium text-muted-foreground tabular-nums">{{ props.count }}</Badge>
    </div>
    <slot />
  </section>
</template>
