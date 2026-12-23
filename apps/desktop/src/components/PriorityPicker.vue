<script setup lang="ts">
import { cn } from "@/lib/utils";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";

const props = defineProps<{ modelValue: number; disabled?: boolean }>();
const emit = defineEmits<{ "update:modelValue": [value: number] }>();

const options = [
  {
    value: 1,
    hint: "高",
    selectedClass: "data-[state=on]:bg-primary data-[state=on]:text-primary-foreground hover:data-[state=on]:bg-primary",
  },
  {
    value: 2,
    hint: "中",
    selectedClass: "data-[state=on]:bg-secondary data-[state=on]:text-secondary-foreground hover:data-[state=on]:bg-secondary",
  },
  {
    value: 3,
    hint: "低",
    selectedClass: "data-[state=on]:bg-foreground/85 data-[state=on]:text-background hover:data-[state=on]:bg-foreground/85",
  },
];

function onChange(v: unknown) {
  const raw = Array.isArray(v) ? v[0] : v;
  if (raw === null || raw === undefined || raw === "") return;
  const n = Number(raw);
  if (n === 1 || n === 2 || n === 3) emit("update:modelValue", n);
}
</script>

<template>
  <ToggleGroup
    type="single"
    :model-value="String(props.modelValue)"
    :disabled="props.disabled"
    aria-label="优先级"
    class="gap-0 rounded-lg bg-muted p-0.5"
    @update:model-value="onChange"
  >
    <ToggleGroupItem
      v-for="opt in options"
      :key="opt.value"
      type="button"
      :value="String(opt.value)"
      :class="
        cn(
          'h-7 gap-0 rounded-md px-2 text-xs font-medium tabular-nums text-muted-foreground hover:bg-transparent hover:text-foreground data-[state=on]:shadow-none',
          opt.selectedClass,
        )
      "
      :aria-label="`P${opt.value} ${opt.hint}优先级`"
    >
      P{{ opt.value }}<span class="ml-0.5 text-[10px] font-normal opacity-80">{{ opt.hint }}</span>
    </ToggleGroupItem>
  </ToggleGroup>
</template>
