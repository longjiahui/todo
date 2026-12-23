<script setup lang="ts">
import { onBeforeUnmount, onMounted } from "vue";
import { X } from "lucide-vue-next";

const props = withDefaults(
  defineProps<{
    title: string;
    lines?: string[];
    confirmLabel?: string;
    cancelLabel?: string;
    danger?: boolean;
    busy?: boolean;
  }>(),
  { lines: () => [], confirmLabel: "确认", cancelLabel: "取消", danger: false, busy: false },
);
const emit = defineEmits<{ (e: "confirm"): void; (e: "cancel"): void }>();

function onKey(e: KeyboardEvent) {
  if (e.key === "Escape" && !props.busy) emit("cancel");
}
onMounted(() => window.addEventListener("keydown", onKey));
onBeforeUnmount(() => window.removeEventListener("keydown", onKey));
</script>

<template>
  <div class="modal-backdrop top-layer" @mousedown.self="!busy && emit('cancel')">
    <section class="modal small-modal" role="alertdialog" aria-modal="true" :aria-label="title">
      <header class="modal-head">
        <h2>{{ title }}</h2>
        <button type="button" class="modal-x" aria-label="关闭" :disabled="busy" @click="emit('cancel')"><X :size="20" :stroke-width="2.4" /></button>
      </header>
      <div class="modal-body">
        <p v-for="(line, i) in lines" :key="i" class="confirm-line" :class="{ code: i === 0 && lines.length > 1 && line.includes('\\') }">{{ line }}</p>
      </div>
      <footer class="modal-foot end">
        <button type="button" class="ghost-btn bordered" :disabled="busy" @click="emit('cancel')">{{ cancelLabel }}</button>
        <button type="button" :class="danger ? 'danger-btn' : 'primary-btn'" :disabled="busy" @click="emit('confirm')">{{ busy ? "处理中…" : confirmLabel }}</button>
      </footer>
    </section>
  </div>
</template>
