import type { BoardView, StatusFilter } from "@/types";

export interface EmptyState {
  title: string;
  text: string;
  historyHint?: boolean;
  showClearSearch?: boolean;
  showClearTag?: boolean;
  showAdd?: boolean;
  showClearFilters?: boolean;
}

export interface EmptyStateInput {
  status: StatusFilter;
  query: string;
  tag: string;
  upcomingCount: number;
}

type EmptyStateSource = Pick<BoardView, "stats" | "completedToday" | "older" | "historyMatches">;

export function deriveEmptyState(b: EmptyStateSource, input: EmptyStateInput): EmptyState {
  const q = input.query.trim();
  const tag = input.tag;
  if (input.status === "done" && !b.completedToday.length && !(b.older.total > 0)) {
    return {
      title: q ? "没有找到匹配的任务" : tag ? `标签 #${tag} 下没有完成的任务` : "还没有完成的任务",
      text: q
        ? "换个关键词，或清除搜索后再看看。"
        : tag
          ? "清除标签筛选后再看看。"
          : "完成一项后，它会出现在这里。",
    };
  }
  if (q && b.historyMatches > 0 && input.status !== "done") {
    return {
      title: "没有找到匹配的任务",
      text: "今天和接下来里没有命中，但更早的已完成历史里有结果。",
      historyHint: true,
      showClearSearch: true,
    };
  }
  if (q || tag) {
    return {
      title: q ? "没有找到匹配的任务" : `标签 #${tag} 下没有任务`,
      text: q ? "换个关键词，或清除筛选后再看看。" : "这个标签今天没有对应任务。",
      showClearSearch: !!q,
      showClearTag: !!tag,
    };
  }
  if (input.status === "open" && b.stats.doneToday > 0) {
    return { title: "今天的任务都完成了", text: "没有逾期，也没有待办。给自己留一点空白。" };
  }
  if (input.status === "done") {
    return { title: "还没有更早完成的任务", text: "更早完成的任务会按完成时间出现在这里。" };
  }
  if (input.upcomingCount > 0) {
    return { title: "今天没有待办", text: "未来的安排都在「接下来」里，或者安心享受今天。", showClearFilters: true };
  }
  return { title: "今天没有待办", text: "在下面写下第一件事，回车就行。", showAdd: true };
}
