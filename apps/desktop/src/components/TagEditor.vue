<script setup lang="ts">
import { ref } from "vue";
import { X } from "@lucide/vue";
import { cn } from "@/lib/utils";

const props = defineProps<{ modelValue: string[]; disabled?: boolean; ariaLabel?: string }>();
const emit = defineEmits<{ "update:modelValue": [value: string[]]; error: [message: string] }>();

const tagInput = ref("");

function addTag(raw: string) {
  const parts = raw
    .split(/[,，;；]/)
    .map((s) => s.trim().replace(/^#+/, "").trim())
    .filter(Boolean);
  const next = [...props.modelValue];
  for (const tg of parts) {
    if (next.includes(tg)) continue;
    if (tg.length > 24) {
      emit("error", "单个标签不能超过 24 个字");
      return;
    }
    if (next.length >= 8) {
      emit("error", "一个任务最多 8 个标签");
      return;
    }
    next.push(tg);
  }
  tagInput.value = "";
  if (next.length !== props.modelValue.length) emit("update:modelValue", next);
}

function onTagKey(e: KeyboardEvent) {
  if (e.key === "Enter" || e.key === "," || e.key === "，" || e.key === ";" || e.key === "；") {
    e.preventDefault();
    if (tagInput.value.trim()) addTag(tagInput.value);
  } else if (e.key === "Backspace" && !tagInput.value && props.modelValue.length) {
    emit(
      "update:modelValue",
      props.modelValue.slice(0, -1),
    );
  }
}

function commitTag() {
  if (tagInput.value.trim()) addTag(tagInput.value);
}

function removeAt(index: number) {
  emit(
    "update:modelValue",
    props.modelValue.filter((_, i) => i !== index),
  );
}

defineExpose({ commitTag });
</script>

<template>
  <div
    :class="
      cn(
        'flex min-h-9 flex-wrap items-center gap-1.5 rounded-lg border border-input bg-background px-2 py-1.5 transition-[color,box-shadow] focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/40',
        props.disabled && 'opacity-50',
      )
    "
  >
    <span
      v-for="(tg, i) in props.modelValue"
      :key="tg"
      class="motion-enter-pop inline-flex items-center gap-1 rounded-full bg-secondary px-2 py-0.5 text-xs font-medium text-secondary-foreground"
    >
      #{{ tg }}
      <button
        type="button"
        class="inline-flex rounded-full text-muted-foreground transition-colors hover:text-destructive disabled:pointer-events-none"
        :aria-label="`移除标签 ${tg}`"
        :disabled="props.disabled"
        @click="removeAt(i)"
      >
        <X class="size-3" />
      </button>
    </span>
    <input
      v-model="tagInput"
      type="text"
      maxlength="26"
      placeholder="输入标签，回车确认"
      :aria-label="props.ariaLabel ?? '标签'"
      :disabled="props.disabled"
      class="min-w-[110px] flex-1 bg-transparent px-1 py-0.5 text-xs outline-none placeholder:text-muted-foreground"
      @keydown="onTagKey"
      @blur="commitTag"
    />
  </div>
</template>
