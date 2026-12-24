<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Check, ChevronDown, Copy, FolderOpen, Minus, Plus, Settings2, Square, X } from "@lucide/vue";
import { Scroll } from "@anfo/scroll-vue";
import type { ProjectContext, ProjectRecord } from "@/types";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Input } from "@/components/ui/input";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import ModeToggle from "@/components/ModeToggle.vue";

const props = withDefaults(
  defineProps<{
    project: ProjectContext | null;
    projects: ProjectRecord[];
    blocked?: boolean;
  }>(),
  { blocked: false },
);

const emit = defineEmits<{
  (e: "switch", id: string): void;
  (e: "create"): void;
  (e: "open-db"): void;
  (e: "manage"): void;
  (e: "close"): void;
}>();

const open = ref(false);
const filter = ref("");
const filterEl = ref<InstanceType<typeof Input> | null>(null);
const maximized = ref(false);
const win = getCurrentWindow();

const currentId = computed(() => props.project?.id ?? null);
const fileName = computed(() => {
  if (!props.project) return "";
  const parts = props.project.path.split(/[\\/]/);
  return parts[parts.length - 1] || "";
});
const ordered = computed(() => {
  const active = props.projects.find((p) => p.id === currentId.value);
  const rest = props.projects
    .filter((p) => p.id !== currentId.value)
    .sort((a, b) => (b.lastOpenedAt || "").localeCompare(a.lastOpenedAt || ""));
  const q = filter.value.trim().toLowerCase();
  const filteredRest = q
    ? rest.filter((p) => p.name.toLowerCase().includes(q) || p.path.toLowerCase().includes(q))
    : rest.slice(0, 6);
  return { active, rest: filteredRest, total: props.projects.length };
});

function statusOf(p: ProjectRecord): string {
  if (p.id === currentId.value) return "";
  if (p.isOpen) return "已打开";
  if (!p.exists) return "文件丢失";
  return "";
}

function focusFilter() {
  const el = filterEl.value?.$el as HTMLInputElement | undefined;
  el?.focus();
}

watch(open, (isOpen) => {
  if (!isOpen) return;
  filter.value = "";
  if (props.projects.length > 7) nextTick(focusFilter);
});

function choose(p: ProjectRecord) {
  if (!p.exists && !p.isOpen) return;
  open.value = false;
  if (p.id !== currentId.value) emit("switch", p.id);
}

function actCreate() {
  open.value = false;
  emit("create");
}
function actOpenDb() {
  open.value = false;
  emit("open-db");
}
function actManage() {
  open.value = false;
  emit("manage");
}

async function minimize() {
  await win.minimize();
}
async function toggleMax() {
  await win.toggleMaximize();
  maximized.value = await win.isMaximized();
}
function close() {
  emit("close");
}

function onKey(e: KeyboardEvent) {
  if (e.key === "Escape" && open.value) {
    open.value = false;
    return;
  }
  if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "p") {
    e.preventDefault();
    if (props.blocked) return;
    open.value = true;
    if (props.projects.length > 7) nextTick(focusFilter);
  }
}
function onFilterKey(e: KeyboardEvent) {
  if (e.key === "Escape") {
    open.value = false;
    (e.target as HTMLInputElement).blur();
  }
  if (e.key === "Enter") {
    const first = ordered.value.rest.find((p) => p.exists || p.isOpen);
    if (first) choose(first);
  }
}

onMounted(async () => {
  window.addEventListener("keydown", onKey);
  try {
    maximized.value = await win.isMaximized();
  } catch {
    maximized.value = false;
  }
});
onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKey);
});
</script>

<template>
  <header
    class="fixed inset-x-0 top-0 z-40 flex h-[46px] items-stretch border-b border-border/70 bg-background/95 select-none backdrop-blur"
    data-tauri-drag-region
  >
    <div class="relative flex min-w-0 items-center gap-2 pl-2" data-tauri-drag-region>
      <Popover v-model:open="open">
        <PopoverTrigger as-child>
          <button
            type="button"
            class="inline-flex h-8 max-w-[360px] items-center gap-2 rounded-lg px-2 text-[13px] font-medium whitespace-nowrap transition-colors hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
            :aria-expanded="open"
            aria-haspopup="menu"
            @click.stop
          >
            <span class="size-[18px] shrink-0 rounded-md bg-primary" aria-hidden="true" />
            <span class="truncate" :title="project?.name">{{ project ? project.name : "选择项目" }}</span>
            <ChevronDown
              :class="cn('size-3.5 shrink-0 text-muted-foreground transition-transform duration-150', open && 'rotate-180')"
              aria-hidden="true"
            />
            <span v-if="project" class="hidden max-w-[120px] truncate font-mono text-[11px] font-normal text-muted-foreground min-[1180px]:inline">
              · {{ fileName }}
            </span>
            <Badge v-if="project && !project.exists" variant="destructive" class="h-4 px-1.5 text-[10px]">文件丢失</Badge>
          </button>
        </PopoverTrigger>
        <PopoverContent
          align="start"
          :side-offset="6"
          class="flex max-h-[min(520px,calc(100vh-60px))] w-[400px] flex-col overflow-hidden rounded-2xl p-1.5"
          @click.stop
        >
          <div class="px-2.5 pt-2 pb-1 text-[11px] font-medium text-muted-foreground">当前窗口</div>
          <button
            v-if="ordered.active"
            type="button"
            role="menuitem"
            class="relative flex w-full items-center gap-2.5 rounded-lg bg-accent/60 px-2.5 py-2 text-left transition-colors hover:bg-accent focus-visible:bg-accent focus-visible:outline-none"
            @click="choose(ordered.active)"
          >
            <span class="absolute top-1.5 bottom-1.5 left-0 w-[3px] rounded-full bg-primary" aria-hidden="true" />
            <span class="flex min-w-0 flex-1 flex-col gap-0.5">
              <span class="truncate text-sm font-medium" :title="ordered.active.name">{{ ordered.active.name }}</span>
              <span class="truncate font-mono text-[11px] text-muted-foreground" :title="ordered.active.path">{{ ordered.active.path }}</span>
            </span>
            <span class="flex max-w-[115px] flex-none flex-col items-end gap-0.5">
              <Check class="size-4 text-primary" aria-hidden="true" />
              <span class="max-w-[115px] truncate font-mono text-[11px] text-muted-foreground">{{ fileName }}</span>
            </span>
          </button>
          <div v-else class="px-2.5 py-2 text-[13px] text-muted-foreground">尚未选择项目</div>

          <template v-if="ordered.rest.length || ordered.total > 7">
            <div class="mx-2.5 mt-1 border-t border-border/60 px-0 pt-2 pb-1 text-[11px] font-medium text-muted-foreground">其他项目</div>
            <div class="px-2 pb-1.5">
              <Input
                v-if="ordered.total > 7"
                ref="filterEl"
                v-model="filter"
                class="h-8 rounded-lg border-0 bg-muted/60 px-2 text-[13px] shadow-none"
                type="text"
                placeholder="筛选项目…"
                aria-label="筛选项目"
                @keydown="onFilterKey"
              />
            </div>
            <Scroll class="flex min-h-0 flex-col">
              <button
                v-for="p in ordered.rest"
                :key="p.id"
                type="button"
                role="menuitem"
                :disabled="!p.exists && !p.isOpen"
                class="flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left transition-colors hover:bg-accent focus-visible:bg-accent focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50 disabled:hover:bg-transparent"
                @click="choose(p)"
              >
                <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                  <span class="truncate text-sm font-medium" :title="p.name">{{ p.name }}</span>
                  <span class="truncate font-mono text-[11px] text-muted-foreground [direction:rtl] text-left" :title="p.path">{{ p.path }}</span>
                </span>
                <span class="flex max-w-[115px] flex-none flex-col items-end gap-1">
                  <Badge
                    v-if="statusOf(p)"
                    :variant="!p.exists ? 'destructive' : 'secondary'"
                    :class="cn('h-4 px-1.5 text-[10px]', !p.exists && 'bg-destructive/10 text-destructive')"
                  >
                    {{ statusOf(p) }}
                  </Badge>
                  <span class="max-w-[115px] truncate font-mono text-[11px] text-muted-foreground">{{ p.path.split(/[\\/]/).pop() }}</span>
                </span>
              </button>
              <div v-if="!ordered.rest.length" class="px-2.5 py-2 text-[13px] text-muted-foreground">没有匹配的项目</div>
            </Scroll>
          </template>

          <div class="mt-1 grid grid-cols-2 border-t border-border/60 pt-1">
            <button
              type="button"
              class="flex items-center gap-1.5 rounded-lg px-2.5 py-2 text-left text-[12.5px] font-medium transition-colors hover:bg-accent focus-visible:bg-accent focus-visible:outline-none"
              @click="actCreate"
            >
              <Plus class="size-3.5" aria-hidden="true" /> 新建项目（新窗口）
            </button>
            <button
              type="button"
              class="flex items-center gap-1.5 rounded-lg px-2.5 py-2 text-left text-[12.5px] font-medium transition-colors hover:bg-accent focus-visible:bg-accent focus-visible:outline-none"
              @click="actOpenDb"
            >
              <FolderOpen class="size-3.5" aria-hidden="true" /> 打开 .db…（新窗口）
            </button>
            <button
              type="button"
              class="col-span-2 mt-0.5 rounded-lg px-2.5 py-2 text-center text-[12.5px] font-medium transition-colors hover:bg-accent focus-visible:bg-accent focus-visible:outline-none"
              @click="actManage"
            >
              管理项目…
            </button>
          </div>
        </PopoverContent>
      </Popover>
    </div>

    <div class="h-full min-w-[120px] flex-1" data-tauri-drag-region />

    <div class="flex items-stretch">
      <div class="flex items-center gap-0.5 pr-1">
        <ModeToggle />
        <Button
          variant="ghost"
          size="sm"
          class="h-8 gap-1.5 px-2.5 text-[12.5px] text-muted-foreground hover:text-foreground"
          aria-label="管理项目"
          title="管理项目"
          @click="emit('manage')"
        >
          <Settings2 class="size-4" aria-hidden="true" />
          <span class="hidden min-[1024px]:inline">管理项目</span>
        </Button>
      </div>
      <button
        type="button"
        class="inline-flex h-[46px] w-[46px] items-center justify-center text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none focus-visible:ring-inset"
        aria-label="最小化"
        title="最小化"
        @click="minimize"
      >
        <Minus class="size-4" aria-hidden="true" />
      </button>
      <button
        type="button"
        class="inline-flex h-[46px] w-[46px] items-center justify-center text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none focus-visible:ring-inset"
        :aria-label="maximized ? '还原' : '最大化'"
        :title="maximized ? '还原' : '最大化'"
        @click="toggleMax"
      >
        <Copy v-if="maximized" class="size-3.5" aria-hidden="true" />
        <Square v-else class="size-4" aria-hidden="true" />
      </button>
      <button
        type="button"
        class="inline-flex h-[46px] w-[46px] items-center justify-center text-muted-foreground transition-colors hover:bg-destructive hover:text-destructive-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none focus-visible:ring-inset"
        aria-label="关闭窗口"
        title="关闭窗口"
        @click="close"
      >
        <X class="size-4" aria-hidden="true" />
      </button>
    </div>
  </header>
</template>
