<script setup lang="ts">
import { createDialogExpose, useDialogContext, type DialogExposed } from "@anfo/vite-dialogs-plugin/runtime";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";

const props = withDefaults(
  defineProps<{
    title: string;
    lines?: string[];
    confirmLabel?: string;
    cancelLabel?: string;
    danger?: boolean;
  }>(),
  { lines: () => [], confirmLabel: "确认", cancelLabel: "取消", danger: false },
);

const { resolve } = useDialogContext<boolean>();
defineExpose<DialogExposed<boolean>>(createDialogExpose<boolean>());

function isCode(line: string, index: number): boolean {
  return index === 0 && props.lines.length > 1 && line.includes("\\");
}
function onEscape(e: KeyboardEvent) {
  e.preventDefault();
  resolve(false);
}
</script>

<template>
  <AlertDialog :open="true">
    <AlertDialogContent class="gap-0 rounded-2xl p-0 duration-200 ease-[var(--motion-ease-out)] sm:max-w-[420px]" @escape-key-down="onEscape">
      <AlertDialogHeader class="gap-1.5 px-6 pt-5 pb-3">
        <AlertDialogTitle class="pr-4 text-lg leading-6 font-semibold break-words">{{ props.title }}</AlertDialogTitle>
        <AlertDialogDescription as="div" class="space-y-2 text-[13.5px] leading-7 text-muted-foreground">
          <p
            v-for="(line, i) in props.lines"
            :key="i"
            :class="isCode(line, i) ? 'rounded-lg bg-muted px-2.5 py-2 font-mono text-xs break-all text-foreground' : 'break-words'"
          >
            {{ line }}
          </p>
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter class="gap-2 border-t border-border/60 bg-muted/30 px-6 py-3.5">
        <AlertDialogCancel class="motion-press h-9" @click="resolve(false)">{{ props.cancelLabel }}</AlertDialogCancel>
        <AlertDialogAction
          class="motion-press h-9"
          :class="props.danger ? 'bg-destructive text-destructive-foreground hover:bg-destructive/90' : ''"
          @click="resolve(true)"
        >
          {{ props.confirmLabel }}
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
