<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { Trash2, X } from "lucide-vue-next";
import { api, toTodoError } from "../api";
import type { Task, TaskPatch } from "../types";

const props = defineProps<{
  projectId: string;
  task: Task;
  baseDate: string;
}>();

const emit = defineEmits<{
  (e: "close"): void;
  (e: "saved", task: Task): void;
  (e: "delete", task: Task): void;
  (e: "dirty", dirty: boolean): void;
  (e: "discard-close"): void;
}>();

const title = ref(props.task.title);
const priority = ref(props.task.priority);
const due = ref(props.task.due);
const tags = ref<string[]>([...props.task.tags]);
const note = ref(props.task.note);
const tagInput = ref("");
const titleEl = ref<HTMLInputElement | null>(null);
const error = ref("");
const saving = ref(false);
const confirmingDiscard = ref<false | "close" | "window">(false);

const original = {
  title: props.task.title,
  priority: props.task.priority,
  due: props.task.due,
  tags: props.task.tags.join("\u0000"),
  note: props.task.note,
};
const dirty = computed(
  () =>
    title.value.trim() !== original.title ||
    priority.value !== original.priority ||
    due.value !== original.due ||
    tags.value.join("\u0000") !== original.tags ||
    note.value !== original.note,
);
const canSave = computed(() => dirty.value && title.value.trim().length > 0 && !saving.value);

watch(dirty, (v) => emit("dirty", v), { immediate: true });
onMounted(() => {
  window.addEventListener("keydown", onGlobalKey);
  nextTick(() => titleEl.value?.focus());
});
onBeforeUnmount(() => {
  window.removeEventListener("keydown", onGlobalKey);
  emit("dirty", false);
});

function addDays(ymd: string, n: number): string {
  const [y, m, d] = ymd.split("-").map(Number);
  const dt = new Date(y, m - 1, d);
  dt.setDate(dt.getDate() + n);
  return `${dt.getFullYear()}-${String(dt.getMonth() + 1).padStart(2, "0")}-${String(dt.getDate()).padStart(2, "0")}`;
}
function nextMonday(ymd: string): string {
  const [y, m, d] = ymd.split("-").map(Number);
  const dt = new Date(y, m - 1, d);
  const dow = dt.getDay();
  const delta = ((8 - dow) % 7) || 7;
  return addDays(ymd, delta);
}
const tomorrow = computed(() => addDays(props.baseDate, 1));
const monday = computed(() => nextMonday(props.baseDate));
const dayLabel = (ymd: string) => {
  if (ymd === props.baseDate) return "今天";
  if (ymd === tomorrow.value) return "明天";
  if (ymd === monday.value) return "下周一";
  const [, m, d] = ymd.split("-");
  return `${Number(m)}月${Number(d)}日`;
};

function addTag(raw: string) {
  const parts = raw.split(/[,，;；]/).map((s) => s.trim().replace(/^#+/, "").trim()).filter(Boolean);
  for (const tg of parts) {
    if (tags.value.includes(tg)) continue;
    if (tg.length > 24) {
      error.value = "单个标签不能超过 24 个字";
      return;
    }
    if (tags.value.length >= 8) {
      error.value = "一个任务最多 8 个标签";
      return;
    }
    tags.value.push(tg);
  }
  tagInput.value = "";
}
function onTagKey(e: KeyboardEvent) {
  if (e.key === "Enter" || e.key === "," || e.key === "，" || e.key === ";" || e.key === "；") {
    e.preventDefault();
    if (tagInput.value.trim()) addTag(tagInput.value);
  } else if (e.key === "Backspace" && !tagInput.value && tags.value.length) {
    tags.value.pop();
  }
}
function commitTag() {
  if (tagInput.value.trim()) addTag(tagInput.value);
}

function attemptClose() {
  if (saving.value) return;
  commitTag();
  if (dirty.value) confirmingDiscard.value = "close";
  else emit("close");
}
function requestWindowClose(): boolean {
  if (dirty.value) {
    confirmingDiscard.value = "window";
    return true;
  }
  return false;
}
function confirmDiscard() {
  const mode = confirmingDiscard.value;
  confirmingDiscard.value = false;
  if (mode === "window") emit("discard-close");
  else emit("close");
}
function onGlobalKey(e: KeyboardEvent) {
  if (e.key === "Escape") {
    e.preventDefault();
    e.stopPropagation();
    if (confirmingDiscard.value) confirmingDiscard.value = false;
    else attemptClose();
  }
  if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    void save();
  }
}

async function save() {
  if (!canSave.value) return;
  commitTag();
  if (!title.value.trim()) {
    error.value = "任务标题不能为空";
    return;
  }
  error.value = "";
  saving.value = true;
  const patch: TaskPatch = {
    title: title.value,
    priority: priority.value,
    tags: [...tags.value],
    note: note.value,
  };
  if (!props.task.done) patch.due = due.value;
  try {
    const updated = await api.updateTask(props.projectId, props.task.id, patch);
    emit("saved", updated);
  } catch (e) {
    error.value = toTodoError(e).message;
  } finally {
    saving.value = false;
  }
}

defineExpose({ requestWindowClose });
</script>

<template>
  <div class="modal-backdrop" @mousedown.self="attemptClose">
    <section class="modal edit-modal" role="dialog" aria-modal="true" aria-labelledby="edit-title">
      <header class="modal-head">
        <div>
          <p class="eyebrow">任务 #{{ task.id }}</p>
          <h2 id="edit-title">编辑任务</h2>
        </div>
        <button type="button" class="modal-x" aria-label="关闭" :disabled="saving" @click="attemptClose"><X :size="20" :stroke-width="2.4" aria-hidden="true" /></button>
      </header>
      <div class="modal-body">
        <div v-if="error" class="error-banner" role="alert">{{ error }}</div>
        <label class="field">
          <span class="field-label">标题</span>
          <input ref="titleEl" v-model="title" class="text-input" type="text" maxlength="200" @input="error = ''" />
        </label>
        <div class="field-row">
          <div class="field">
            <span class="field-label">优先级</span>
            <div class="prio-picker" role="group" aria-label="优先级">
              <button v-for="p in [1, 2, 3]" :key="p" type="button" class="prio-opt" :class="[`p${p}`, { on: priority === p }]" :aria-pressed="priority === p" @click="priority = p">
                P{{ p }} <small>{{ p === 1 ? "高" : p === 2 ? "中" : "低" }}</small>
              </button>
            </div>
          </div>
        </div>
        <div class="field">
          <span class="field-label">到期日</span>
          <p v-if="task.done" class="field-hint">先撤销完成再改期。</p>
          <div class="due-row" :class="{ disabled: task.done }">
            <button type="button" class="quick-chip" :class="{ on: due === baseDate }" :disabled="task.done" @click="due = baseDate">今天</button>
            <button type="button" class="quick-chip" :class="{ on: due === tomorrow }" :disabled="task.done" @click="due = tomorrow">明天</button>
            <button type="button" class="quick-chip" :class="{ on: due === monday }" :disabled="task.done" @click="due = monday">下周一</button>
            <input v-model="due" class="date-input" type="date" aria-label="选择到期日" :disabled="task.done" />
            <span class="due-preview">{{ dayLabel(due) }}</span>
          </div>
        </div>
        <div class="field">
          <span class="field-label">标签</span>
          <div class="tag-editor modal-tags">
            <span v-for="(tg, i) in tags" :key="tg" class="tag-chip">#{{ tg }}<button type="button" :aria-label="`移除标签 ${tg}`" @click="tags.splice(i, 1)"><X :size="12" :stroke-width="2.8" aria-hidden="true" /></button></span>
            <input v-model="tagInput" type="text" maxlength="26" placeholder="输入标签，回车确认" aria-label="添加标签" @keydown="onTagKey" @blur="commitTag" />
          </div>
        </div>
        <label class="field">
          <span class="field-label">备注</span>
          <textarea v-model="note" class="note-input modal-note" rows="5" placeholder="补充细节（可选）"></textarea>
        </label>
      </div>
      <footer v-if="confirmingDiscard" class="modal-foot discard-foot">
        <span class="discard-text">{{ confirmingDiscard === "window" ? "放弃未保存的修改并关闭窗口？" : "放弃未保存的修改？" }}</span>
        <div class="foot-actions">
          <button type="button" class="ghost-btn bordered" @click="confirmingDiscard = false">继续编辑</button>
          <button type="button" class="danger-btn" @click="confirmDiscard">{{ confirmingDiscard === "window" ? "放弃并关闭" : "放弃修改" }}</button>
        </div>
      </footer>
      <footer v-else class="modal-foot">
        <button type="button" class="delete-link" :disabled="saving" @click="emit('delete', task)"><Trash2 :size="15" :stroke-width="2.2" aria-hidden="true" /> 删除任务</button>
        <div class="foot-actions">
          <button type="button" class="ghost-btn bordered" :disabled="saving" @click="attemptClose">取消</button>
          <button type="button" class="primary-btn" :disabled="!canSave" @click="save">{{ saving ? "保存中…" : "保存 Ctrl+Enter" }}</button>
        </div>
      </footer>
    </section>
  </div>
</template>
