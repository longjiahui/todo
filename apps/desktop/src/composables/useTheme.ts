import { computed, readonly, ref } from "vue";
import { emit, listen } from "@tauri-apps/api/event";
import {
  THEME_EVENT,
  THEME_STORAGE_KEY,
  normalizeThemeMode,
  resolveTheme,
  type ResolvedTheme,
  type ThemeMode,
} from "@/lib/theme";

const mode = ref<ThemeMode>("system");
const systemDark = ref(false);
let initialized = false;

const resolved = computed<ResolvedTheme>(() => resolveTheme(mode.value, systemDark.value));

function applyTheme() {
  if (typeof document === "undefined") return;
  const dark = resolved.value === "dark";
  document.documentElement.classList.toggle("dark", dark);
  document.documentElement.style.colorScheme = dark ? "dark" : "light";
}

function readStored(): ThemeMode {
  try {
    return normalizeThemeMode(window.localStorage.getItem(THEME_STORAGE_KEY));
  } catch {
    return "system";
  }
}

function setMode(next: ThemeMode) {
  const safe = normalizeThemeMode(next);
  mode.value = safe;
  try {
    window.localStorage.setItem(THEME_STORAGE_KEY, safe);
  } catch {
    /* storage unavailable: fall back to this window only */
  }
  applyTheme();
  void emit(THEME_EVENT, safe).catch(() => undefined);
}

function applyExternal(next: unknown) {
  mode.value = normalizeThemeMode(next);
  applyTheme();
}

export function initTheme() {
  if (initialized || typeof window === "undefined") return;
  initialized = true;
  const media = typeof window.matchMedia === "function" ? window.matchMedia("(prefers-color-scheme: dark)") : null;
  systemDark.value = media?.matches ?? false;
  mode.value = readStored();
  applyTheme();
  const onSystemChange = (e: MediaQueryListEvent) => {
    systemDark.value = e.matches;
    if (mode.value === "system") applyTheme();
  };
  if (media) {
    if (typeof media.addEventListener === "function") media.addEventListener("change", onSystemChange);
    else media.addListener(onSystemChange);
  }
  window.addEventListener("storage", (e) => {
    if (e.key === THEME_STORAGE_KEY) applyExternal(e.newValue);
  });
  window.addEventListener("focus", () => applyExternal(readStored()));
  void listen<string>(THEME_EVENT, (e) => applyExternal(e.payload)).catch(() => undefined);
}

export function useTheme() {
  initTheme();
  return { mode: readonly(mode), resolved, setMode };
}
