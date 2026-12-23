<script setup lang="ts">
import { X } from "lucide-vue-next";

defineProps<{ toast: { id: number; kind: "ok" | "error"; message: string } | null }>();
const emit = defineEmits<{ (e: "close"): void }>();
</script>

<template>
  <Transition name="toast">
    <div v-if="toast" :key="toast.id" class="toast" :class="toast.kind" role="status" aria-live="polite">
      <span class="toast-mark" aria-hidden="true">{{ toast.kind === "ok" ? "✓" : "!" }}</span>
      <span class="toast-text">{{ toast.message }}</span>
      <button type="button" class="toast-x" aria-label="关闭提示" @click="emit('close')"><X :size="15" :stroke-width="2.6" /></button>
    </div>
  </Transition>
</template>
