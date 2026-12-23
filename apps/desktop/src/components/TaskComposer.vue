<script setup lang="ts">
import { computed, nextTick, ref } from "vue";
import { Plus, RotateCcw, X } from "lucide-vue-next";
import { api, toTodoError } from "../api";
import type { TagOption, Task } from "../types";

const props = defineProps<{
  projectId: string | null;
  disabled?: boolean;
  existingTags: TagOption[];
}>();

const emit = defineEmits<{
  (e: "created", task: Task): void;
}>();

const title = ref("");
const note = ref("");
const priority = ref(2);
const dueMode = ref<"today" | "tomorrow" | "+2" | "custom">("today");
const customDate = ref("");
const tags = ref<string[]>([]);
const tagInput = ref("");
const showDetails = ref(false);
const error = ref("");
const busy = ref(false);
const titleEl = ref<HTMLInputElement | null>(null);
const noteEl = ref<HTMLTextAreaElement | null>(null);
const tagEl = ref<HTMLInputElement | null>(null);

const dueValue = computed(() => {
  if (dueMode.value === "custom") return customDate.value || "today";
  return dueMode.value;
});
const isNonDefault = computed(() => priority.value !== 2 || dueValue.value !== "today" || tags.value.length > 0);

function focus() {
  titleEl.value?.focus();
  titleEl.value?.select();
}

function addTag(raw: string) {
  const parts = raw.split(/[,，;；]/).map((s) => s.trim().replace(/^#+/, "").trim()).filter(Boolean);
  for (const tag of parts) {
    if (tags.value.includes(tag)) continue;
    if (tag.length > 24) {
      error.value = "单个标签不能超过 24 个字";
      return;
    }
    if (tags.value.length >= 8) {
      error.value = "一个任务最多 8 个标签";
      return;
    }
    tags.value.push(tag);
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

function pickExistingTag(name: string) {
  if (!tags.value.includes(name) && tags.value.length < 8) tags.value.push(name);
}

function resetOptions() {
  priority.value = 2;
  dueMode.value = "today";
  customDate.value = "";
  tags.value = [];
  tagInput.value = "";
  error.value = "";
}

function resetAll() {
  title.value = "";
  note.value = "";
  resetOptions();
}

async function submit() {
  if (busy.value || props.disabled || !props.projectId) return;
  if (tagInput.value.trim()) addTag(tagInput.value);
  if (!title.value.trim()) {
    error.value = "先写下任务标题";
    titleEl.value?.focus();
    return;
  }
  error.value = "";
  busy.value = true;
  const createdTitle = title.value.trim();
  try {
    const task = await api.createTask(props.projectId, {
      title: createdTitle,
      due: dueValue.value,
      priority: priority.value,
      tags: [...tags.value],
      note: note.value,
    });
    title.value = "";
    note.value = "";
    emit("created", task);
    await nextTick();
    titleEl.value?.focus();
  } catch (e) {
    error.value = toTodoError(e).message;
    await nextTick();
  } finally {
    busy.value = false;
  }
}

function openDetails() {
  showDetails.value = true;
  nextTick(() => noteEl.value?.focus());
}

defineExpose({ focus });
</script>

<template>
  <form class="composer" :class="{ disabled }" @submit.prevent="submit">
    <div class="composer-main">
      <div class="composer-input-wrap">
        <Plus :size="20" :stroke-width="2.8" class="composer-plus" aria-hidden="true" />
        <input
          ref="titleEl"
          v-model="title"
          class="composer-title"
          type="text"
          maxlength="200"
          placeholder="添加任务：写点什么，回车就行"
          aria-label="任务标题"
          :disabled="disabled"
          @input="error = ''"
        />
      </div>
      <div class="prio-picker" role="group" aria-label="优先级">
        <button v-for="p in [1, 2, 3]" :key="p" type="button" class="prio-opt" :class="[`p${p}`, { on: priority === p }]" :aria-pressed="priority === p" :disabled="disabled" @click="priority = p">
          P{{ p }} <small>{{ p === 1 ? "高" : p === 2 ? "中" : "低" }}</small>
        </button>
      </div>
      <label class="due-select-wrap">
        <span class="sr-only">到期日</span>
        <select v-model="dueMode" class="due-select" :disabled="disabled">
          <option value="today">今天</option>
          <option value="tomorrow">明天</option>
          <option value="+2">后天</option>
          <option value="custom">选择日期…</option>
        </select>
      </label>
      <input v-if="dueMode === 'custom'" v-model="customDate" class="date-input compact" type="date" aria-label="自定义到期日" :disabled="disabled" />
      <button v-if="!showDetails" type="button" class="ghost-btn" :disabled="disabled" @click="openDetails">＋ 详情</button>
      <button v-if="isNonDefault" type="button" class="reset-btn" title="重置优先级、日期和标签" :disabled="disabled" @click="resetOptions">
        <RotateCcw :size="14" :stroke-width="2.4" aria-hidden="true" /> 重置
      </button>
      <button type="submit" class="add-btn" :disabled="disabled || busy">
        {{ busy ? "添加中…" : "添加 ↵" }}
      </button>
    </div>
    <div v-if="showDetails" class="composer-details">
      <div class="tag-editor" :class="{ 'has-focus': false }">
        <span v-for="(tg, i) in tags" :key="tg" class="tag-chip">
          #{{ tg }}
          <button type="button" :aria-label="`移除标签 ${tg}`" :disabled="disabled" @click="tags.splice(i, 1)"><X :size="12" :stroke-width="2.8" aria-hidden="true" /></button>
        </span>
        <input
          ref="tagEl"
          v-model="tagInput"
          type="text"
          maxlength="26"
          placeholder="输入标签，回车确认"
          aria-label="标签"
          :disabled="disabled"
          @keydown="onTagKey"
          @blur="tagInput.trim() && addTag(tagInput)"
        />
      </div>
      <textarea ref="noteEl" v-model="note" class="note-input" rows="1" placeholder="备注（可选）" aria-label="备注" :disabled="disabled" />
      <div v-if="existingTags.length" class="tag-suggest">
        <span>已有标签</span>
        <button v-for="tg in existingTags.slice(0, 8)" :key="tg.name" type="button" class="suggest-chip" :disabled="disabled || tags.includes(tg.name)" @click="pickExistingTag(tg.name)">#{{ tg.name }}</button>
      </div>
    </div>
    <div v-if="error" class="composer-error" role="alert">{{ error }}</div>
  </form>
</template>
