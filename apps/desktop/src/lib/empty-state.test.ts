import { describe, expect, it } from "vitest";
import type { BoardView, StatusFilter } from "@/types";
import { deriveEmptyState } from "./empty-state";

function source(overrides: Partial<Pick<BoardView, "stats" | "completedToday" | "older" | "historyMatches">> = {}) {
  return {
    stats: { dueToday: 0, overdue: 0, doneToday: 0, total: 0, remaining: 0, percent: 0 },
    completedToday: [],
    older: { total: 0, items: [], nextCursor: null },
    historyMatches: 0,
    ...overrides,
  };
}

function input(overrides: Partial<{ status: StatusFilter; query: string; tag: string; upcomingCount: number }> = {}) {
  return { status: "all" as StatusFilter, query: "", tag: "", upcomingCount: 0, ...overrides };
}

describe("deriveEmptyState", () => {
  it("done view with nothing done and a search query", () => {
    const e = deriveEmptyState(source(), input({ status: "done", query: " 周报 " }));
    expect(e).toEqual({ title: "没有找到匹配的任务", text: "换个关键词，或清除搜索后再看看。" });
  });

  it("done view with nothing done and a tag", () => {
    const e = deriveEmptyState(source(), input({ status: "done", tag: "工作" }));
    expect(e).toEqual({ title: "标签 #工作 下没有完成的任务", text: "清除标签筛选后再看看。" });
  });

  it("done view with nothing done at all", () => {
    const e = deriveEmptyState(source(), input({ status: "done" }));
    expect(e).toEqual({ title: "还没有完成的任务", text: "完成一项后，它会出现在这里。" });
  });

  it("search hit only in older history", () => {
    const e = deriveEmptyState(source({ historyMatches: 2 }), input({ query: "周报" }));
    expect(e).toEqual({
      title: "没有找到匹配的任务",
      text: "今天和接下来里没有命中，但更早的已完成历史里有结果。",
      historyHint: true,
      showClearSearch: true,
    });
  });

  it("search or tag without results", () => {
    expect(deriveEmptyState(source(), input({ query: "x" }))).toEqual({
      title: "没有找到匹配的任务",
      text: "换个关键词，或清除筛选后再看看。",
      showClearSearch: true,
      showClearTag: false,
    });
    expect(deriveEmptyState(source(), input({ tag: "家" }))).toEqual({
      title: "标签 #家 下没有任务",
      text: "这个标签今天没有对应任务。",
      showClearSearch: false,
      showClearTag: true,
    });
  });

  it("open view where everything today is done", () => {
    const base = source();
    base.stats = { ...base.stats, doneToday: 2, total: 2, percent: 100 };
    expect(deriveEmptyState(base, input({ status: "open" }))).toEqual({
      title: "今天的任务都完成了",
      text: "没有逾期，也没有待办。给自己留一点空白。",
    });
  });

  it("done view with only older history absent falls back", () => {
    const base = source();
    base.stats = { ...base.stats, doneToday: 1, total: 1, percent: 100 };
    expect(deriveEmptyState(base, input({ status: "done" }))).toEqual({
      title: "还没有完成的任务",
      text: "完成一项后，它会出现在这里。",
    });
  });

  it("all view with upcoming tasks", () => {
    expect(deriveEmptyState(source(), input({ upcomingCount: 3 }))).toEqual({
      title: "今天没有待办",
      text: "未来的安排都在「接下来」里，或者安心享受今天。",
      showClearFilters: true,
    });
  });

  it("all view with nothing at all", () => {
    expect(deriveEmptyState(source(), input())).toEqual({
      title: "今天没有待办",
      text: "在下面写下第一件事，回车就行。",
      showAdd: true,
    });
  });
});
