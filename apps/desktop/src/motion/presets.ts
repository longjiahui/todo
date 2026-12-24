import type { AutoAnimateOptions } from "@formkit/auto-animate";

/** 列表增删/跨区移动参数，与 tokens.css 的 base 与 ease-out 对齐。 */
export const listMotion = {
  duration: 180,
  easing: "cubic-bezier(0.23, 1, 0.32, 1)",
} satisfies Partial<AutoAnimateOptions>;
