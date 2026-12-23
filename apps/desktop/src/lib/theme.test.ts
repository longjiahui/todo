import { describe, expect, it } from "vitest";
import { normalizeThemeMode, resolveTheme } from "./theme";

describe("normalizeThemeMode", () => {
  it("keeps valid modes", () => {
    expect(normalizeThemeMode("system")).toBe("system");
    expect(normalizeThemeMode("light")).toBe("light");
    expect(normalizeThemeMode("dark")).toBe("dark");
  });

  it("falls back to system for missing or invalid values", () => {
    expect(normalizeThemeMode(null)).toBe("system");
    expect(normalizeThemeMode(undefined)).toBe("system");
    expect(normalizeThemeMode("")).toBe("system");
    expect(normalizeThemeMode("midnight")).toBe("system");
    expect(normalizeThemeMode(1)).toBe("system");
  });
});

describe("resolveTheme", () => {
  it("explicit modes ignore the system preference", () => {
    expect(resolveTheme("light", true)).toBe("light");
    expect(resolveTheme("light", false)).toBe("light");
    expect(resolveTheme("dark", false)).toBe("dark");
    expect(resolveTheme("dark", true)).toBe("dark");
  });

  it("system mode follows the system preference", () => {
    expect(resolveTheme("system", true)).toBe("dark");
    expect(resolveTheme("system", false)).toBe("light");
  });
});
