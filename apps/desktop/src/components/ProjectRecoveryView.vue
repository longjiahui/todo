<script setup lang="ts">
import { AlertTriangle, RefreshCw } from "@lucide/vue";
import type { ProjectContext } from "@/types";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";

const props = defineProps<{ project: ProjectContext }>();
const emit = defineEmits<{ (e: "relocate"): void; (e: "close"): void }>();
</script>

<template>
  <div class="mx-auto flex w-full max-w-[1200px] justify-center px-4 pt-14 pb-8">
    <section class="w-full max-w-[560px] rounded-2xl border border-border/70 bg-card px-8 py-9 text-center text-card-foreground shadow-sm">
      <div class="mx-auto flex size-14 items-center justify-center rounded-full bg-destructive/10 text-destructive">
        <AlertTriangle class="size-6" aria-hidden="true" />
      </div>
      <Badge variant="destructive" class="mt-3 h-5 bg-destructive/10 px-2 text-[11px] text-destructive">文件丢失</Badge>
      <h2 class="mt-2 text-xl font-semibold break-words">找不到「{{ props.project.name }}」的数据库文件</h2>
      <p class="mx-auto mt-3 inline-block rounded-lg bg-muted px-3 py-2 font-mono text-xs break-all text-muted-foreground">
        {{ props.project.path }}
      </p>
      <p class="mx-auto mt-3 max-w-[46ch] text-[13.5px] leading-7 text-muted-foreground">
        窗口保留在这里，任务暂时不可读取。文件被移走或所在磁盘断开时，可以重新定位；如果文件回到了原路径，窗口会自动恢复。
      </p>
      <div class="mt-5 flex flex-wrap justify-center gap-2">
        <Button @click="emit('relocate')">
          <RefreshCw class="size-4" aria-hidden="true" /> 重新定位…
        </Button>
        <Button variant="outline" @click="emit('close')">关闭窗口</Button>
      </div>
    </section>
  </div>
</template>
