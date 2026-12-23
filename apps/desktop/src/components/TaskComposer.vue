<script setup lang="ts">
import { computed, nextTick, ref } from "vue";
import { Plus, RotateCcw } from "@lucide/vue";
import { api, toTodoError } from "@/api";
import type { TagOption, Task } from "@/types";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import PriorityPicker from "@/components/PriorityPicker.vue";
import TagEditor from "@/components/TagEditor.vue";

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
const showDetails = ref(false);
const error = ref("");
const busy = ref(false);
const titleEl = ref<InstanceType<typeof Input> | null>(null);
const noteEl = ref<InstanceType<typeof Textarea> | null>(null);
const tagEditorRef = ref<InstanceType<typeof TagEditor> | null>(null);

const dueValue = computed(() => {
  if (dueMode.value === "custom") return customDate.value || "today";
  return dueMode.value;
});
const isNonDefault = computed(() => priority.value !== 2 || dueValue.value !== "today" || tags.value.length > 0);

function focusTitle() {
  const el = titleEl.value?.$el as HTMLInputElement | undefined;
  el?.focus();
  el?.select();
}

function focus() {
  focusTitle();
}

function onDueModeChange(value: unknown) {
  if (value === "today" || value === "tomorrow" || value === "+2" || value === "custom") dueMode.value = value;
}

function setError(message: string) {
  error.value = message;
}

function pickExistingTag(name: string) {
  if (!tags.value.includes(name) && tags.value.length < 8) tags.value = [...tags.value, name];
}

function resetOptions() {
  priority.value = 2;
  dueMode.value = "today";
  customDate.value = "";
  tags.value = [];
  error.value = "";
}

async function submit() {
  if (busy.value || props.disabled || !props.projectId) return;
  tagEditorRef.value?.commitTag();
  if (!title.value.trim()) {
    error.value = "先写下任务标题";
    focusTitle();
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
    focusTitle();
  } catch (e) {
    error.value = toTodoError(e).message;
    await nextTick();
  } finally {
    busy.value = false;
  }
}

function openDetails() {
  showDetails.value = true;
  nextTick(() => {
    const el = noteEl.value?.$el as HTMLTextAreaElement | undefined;
    el?.focus();
  });
}

defineExpose({ focus });
</script>

<template>
  <form
    :class="
      cn(
        'rounded-2xl border border-border/70 bg-card p-2 text-card-foreground shadow-sm transition-shadow focus-within:ring-2 focus-within:ring-ring/30',
        disabled && 'opacity-60',
      )
    "
    @submit.prevent="submit"
  >
    <div class="flex flex-wrap items-center gap-2">
      <div class="relative min-w-[200px] flex-1">
        <Plus class="pointer-events-none absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-primary" aria-hidden="true" />
        <Input
          ref="titleEl"
          v-model="title"
          class="h-11 border-transparent bg-transparent pl-8 text-base font-medium shadow-none focus-visible:border-transparent focus-visible:ring-0 dark:bg-transparent"
          type="text"
          maxlength="200"
          placeholder="添加任务：写点什么，回车就行"
          aria-label="任务标题"
          :disabled="disabled"
          @input="error = ''"
        />
      </div>
      <PriorityPicker v-model="priority" :disabled="disabled" />
      <Select :model-value="dueMode" :disabled="disabled" @update:model-value="onDueModeChange">
        <SelectTrigger class="h-8 w-[92px] rounded-lg text-xs font-medium" aria-label="到期日">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="today">今天</SelectItem>
          <SelectItem value="tomorrow">明天</SelectItem>
          <SelectItem value="+2">后天</SelectItem>
          <SelectItem value="custom">选择日期…</SelectItem>
        </SelectContent>
      </Select>
      <Input
        v-if="dueMode === 'custom'"
        v-model="customDate"
        class="h-8 w-[150px] rounded-lg text-xs"
        type="date"
        aria-label="自定义到期日"
        :disabled="disabled"
      />
      <Button v-if="!showDetails" type="button" variant="ghost" size="sm" class="text-muted-foreground" :disabled="disabled" @click="openDetails">
        ＋ 详情
      </Button>
      <Button
        v-if="isNonDefault"
        type="button"
        variant="ghost"
        size="sm"
        class="text-muted-foreground"
        title="重置优先级、日期和标签"
        :disabled="disabled"
        @click="resetOptions"
      >
        <RotateCcw class="size-3.5" aria-hidden="true" />
        重置
      </Button>
      <Button type="submit" size="sm" class="h-9 px-4" :disabled="disabled || busy">
        {{ busy ? "添加中…" : "添加 ↵" }}
      </Button>
    </div>

    <div v-if="showDetails" class="mt-2 flex flex-wrap items-start gap-2 border-t border-border/60 pt-3">
      <TagEditor
        ref="tagEditorRef"
        v-model="tags"
        class="basis-full sm:flex-1"
        :disabled="disabled"
        @error="setError"
      />
      <Textarea
        ref="noteEl"
        v-model="note"
        rows="1"
        class="min-h-16 min-w-[140px] flex-1 basis-full resize-y text-[13px] sm:basis-[240px]"
        placeholder="备注（可选）"
        aria-label="备注"
        :disabled="disabled"
      />
      <div v-if="existingTags.length" class="flex basis-full flex-wrap items-center gap-1.5 text-[11.5px] font-medium text-muted-foreground">
        <span>已有标签</span>
        <button
          v-for="tg in existingTags.slice(0, 8)"
          :key="tg.name"
          type="button"
          class="rounded-full border border-dashed border-border px-2 py-0.5 text-[11.5px] text-muted-foreground transition-colors hover:bg-accent hover:text-accent-foreground disabled:pointer-events-none disabled:opacity-50"
          :disabled="disabled || tags.includes(tg.name)"
          @click="pickExistingTag(tg.name)"
        >
          #{{ tg.name }}
        </button>
      </div>
    </div>

    <p v-if="error" class="mt-2 px-1 text-xs font-medium text-destructive" role="alert">{{ error }}</p>
  </form>
</template>
