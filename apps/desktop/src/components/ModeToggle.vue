<script setup lang="ts">
import { computed } from "vue";
import { Monitor, Moon, Sun } from "@lucide/vue";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { useTheme } from "@/composables/useTheme";
import { normalizeThemeMode, type ThemeMode } from "@/lib/theme";

const { mode, setMode } = useTheme();

const items = [
  { value: "system", label: "跟随系统", icon: Monitor },
  { value: "light", label: "浅色", icon: Sun },
  { value: "dark", label: "深色", icon: Moon },
] as const;

const current = computed(() => items.find((item) => item.value === mode.value) ?? items[0]);

function onValueChange(value: unknown) {
  const next: ThemeMode = normalizeThemeMode(value);
  if (next !== mode.value) setMode(next);
}
</script>

<template>
  <DropdownMenu>
    <DropdownMenuTrigger as-child>
      <Button
        variant="ghost"
        size="icon-sm"
        class="text-muted-foreground hover:text-foreground"
        :aria-label="`主题：${current.label}`"
        :title="`主题：${current.label}`"
      >
        <component :is="current.icon" class="size-4" />
      </Button>
    </DropdownMenuTrigger>
    <DropdownMenuContent align="end" class="w-40">
      <DropdownMenuRadioGroup :model-value="mode" @update:model-value="onValueChange">
        <DropdownMenuRadioItem v-for="item in items" :key="item.value" :value="item.value">
          <component :is="item.icon" class="size-4" />
          {{ item.label }}
        </DropdownMenuRadioItem>
      </DropdownMenuRadioGroup>
    </DropdownMenuContent>
  </DropdownMenu>
</template>
