<script setup lang="ts">
import { Kbd } from "@/components/ui/kbd";

defineProps<{ savedAt: string; path: string | undefined }>();
</script>

<template>
  <footer class="flex h-10 flex-none items-center border-t border-border/60 bg-background">
    <div class="flex w-full items-center justify-between gap-2 px-4 text-xs leading-6 text-muted-foreground">
      <span class="min-w-0 max-w-full truncate" :title="path">
        {{ savedAt ? `已保存 ${savedAt}` : "本地数据" }} · {{ path }}
      </span>
      <span class="flex shrink-0 flex-wrap items-center gap-x-1.5 gap-y-1">
        <Kbd class="font-mono text-[10.5px]">Ctrl+N</Kbd> 新建 ·
        <Kbd class="font-mono text-[10.5px]">Ctrl+F</Kbd> 搜索 ·
        <Kbd class="font-mono text-[10.5px]">Ctrl+Shift+P</Kbd> 切换项目
      </span>
    </div>
  </footer>
</template>
