<script setup lang="ts">
import { ClipboardList, FolderOpen, Plus } from "@lucide/vue";
import { Scroll } from "@anfo/scroll-vue";
import type { ProjectRecord } from "@/types";
import { Button } from "@/components/ui/button";
import AppHeader from "@/components/AppHeader.vue";

const props = defineProps<{
  hero: { dateLabel: string; weekday: string; dayNumber: string; monthCn: string; year: string };
  projects: ProjectRecord[];
}>();

const emit = defineEmits<{
  (e: "create"): void;
  (e: "open-db"): void;
  (e: "switch", id: string): void;
}>();
</script>

<template>
  <div class="w-full px-4 pt-5 pb-8">
    <AppHeader :hero="props.hero" note="尚未选择项目" />

    <div class="motion-enter-soft mx-auto mt-8 max-w-[680px] space-y-4">
      <section class="rounded-2xl border border-border/70 bg-card px-6 py-12 text-center text-card-foreground shadow-sm">
        <div class="mx-auto flex size-14 items-center justify-center rounded-full bg-accent text-primary">
          <ClipboardList class="size-6" aria-hidden="true" />
        </div>
        <h2 class="mt-4 text-lg font-semibold">还没有打开的项目</h2>
        <p class="mx-auto mt-1 max-w-[46ch] text-[13.5px] leading-7 text-muted-foreground">
          新建一个项目，或打开已有的 .db 文件。一个项目就是一个独立的数据库文件。
        </p>
        <div class="mt-5 flex flex-wrap justify-center gap-2">
          <Button @click="emit('create')">
            <Plus class="size-4" aria-hidden="true" /> 新建项目
          </Button>
          <Button variant="outline" @click="emit('open-db')">
            <FolderOpen class="size-4" aria-hidden="true" /> 打开 .db…
          </Button>
        </div>
      </section>

      <section v-if="props.projects.length" class="rounded-2xl border border-border/70 bg-card text-card-foreground shadow-sm">
        <h2 class="px-4 pt-4 pb-1 text-xs font-medium text-muted-foreground">已登记项目</h2>
        <Scroll class="flex max-h-[320px] flex-col" viewport-class="px-2 pb-2">
          <button
            v-for="p in props.projects"
            :key="p.id"
            type="button"
            class="flex min-h-[52px] w-full items-center gap-3 rounded-lg px-2 py-2 text-left transition-colors hover:bg-accent focus-visible:bg-accent focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50 disabled:hover:bg-transparent"
            :disabled="!p.exists && !p.isOpen"
            @click="emit('switch', p.id)"
          >
            <span class="truncate text-sm font-medium" :title="p.name">{{ p.name }}</span>
            <span class="min-w-0 flex-1 truncate font-mono text-[11.5px] text-muted-foreground" :title="p.path">{{ p.path }}</span>
            <span class="shrink-0 text-xs font-medium text-muted-foreground">
              {{ p.isOpen ? "已打开" : !p.exists ? "文件丢失" : `${p.total} 项` }}
            </span>
          </button>
        </Scroll>
      </section>
    </div>
  </div>
</template>
