<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { X } from "lucide-vue-next";
import { api, toTodoError } from "../api";
import type { Task } from "../types";

const props = defineProps<{ projectId: string; task: Task; baseDate: string }>();
const emit = defineEmits<{ (e: "close"): void; (e: "saved", task: Task): void }>();

function addDays(ymd: string, n: number): string {
  const [y, m, d] = ymd.split("-").map(Number);
  const dt = new Date(y, m - 1, d);
  dt.setDate(dt.getDate() + n);
  return `${dt.getFullYear()}-${String(dt.getMonth() + 1).padStart(2, "0")}-${String(dt.getDate()).padStart(2, "0")}`;
}
function nextMonday(ymd: string): string {
  const [y, m, d] = ymd.split("-").map(Number);
  const dt = new Date(y, m - 1, d);
  const delta = ((8 - dt.getDay()) % 7) || 7;
  return addDays(ymd, delta);
}
const due = ref(props.task.due);
const saving = ref(false);
const error = ref("");
const today = computed(() => props.baseDate);
const tomorrow = computed(() => addDays(props.baseDate, 1));
const monday = computed(() => nextMonday(props.baseDate));
const changed = computed(() => due.value !== props.task.due && !!due.value);

function onKey(e: KeyboardEvent) {
  if (e.key === "Escape" && !saving.value) emit("close");
}
onMounted(() => window.addEventListener("keydown", onKey));
onBeforeUnmount(() => window.removeEventListener("keydown", onKey));

async function save() {
  if (!changed.value || saving.value) return;
  saving.value = true;
  error.value = "";
  try {
    const task = await api.rescheduleTask(props.projectId, props.task.id, due.value);
    emit("saved", task);
  } catch (e) {
    error.value = toTodoError(e).message;
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <div class="modal-backdrop" @mousedown.self="!saving && emit('close')">
    <section class="modal small-modal" role="dialog" aria-modal="true" aria-labelledby="resched-title">
      <header class="modal-head">
        <div>
          <p class="eyebrow">只改到期日</p>
          <h2 id="resched-title">改期「{{ task.title }}」</h2>
        </div>
        <button type="button" class="modal-x" aria-label="关闭" :disabled="saving" @click="emit('close')"><X :size="20" :stroke-width="2.4" /></button>
      </header>
      <div class="modal-body">
        <div v-if="error" class="error-banner" role="alert">{{ error }}</div>
        <div class="due-row">
          <button type="button" class="quick-chip" :class="{ on: due === today }" @click="due = today">今天</button>
          <button type="button" class="quick-chip" :class="{ on: due === tomorrow }" @click="due = tomorrow">明天</button>
          <button type="button" class="quick-chip" :class="{ on: due === monday }" @click="due = monday">下周一</button>
          <input v-model="due" class="date-input" type="date" aria-label="选择到期日" />
        </div>
        <p class="field-hint">当前：{{ task.due }} → 改到 {{ due || "—" }}。只改日期，不动标题、标签和备注。</p>
      </div>
      <footer class="modal-foot end">
        <button type="button" class="ghost-btn bordered" :disabled="saving" @click="emit('close')">取消</button>
        <button type="button" class="primary-btn" :disabled="!changed || saving" @click="save">{{ saving ? "保存中…" : "保存改期" }}</button>
      </footer>
    </section>
  </div>
</template>
