export interface Task {
  id: number;
  title: string;
  due: string;
  priority: number;
  tags: string[];
  note: string;
  done: boolean;
  completedAt: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface ProjectRecord {
  id: string;
  name: string;
  path: string;
  exists: boolean;
  isOpen: boolean;
  total: number;
  done: number;
  lastOpenedAt: string | null;
  lastActive: boolean;
  revision: number;
}

export interface ProjectContext {
  id: string;
  name: string;
  path: string;
  exists: boolean;
  revision: number;
}

export interface WindowContext {
  label: string;
  projectId: string | null;
  project: ProjectContext | null;
  projects: ProjectRecord[];
  trayNoticeSeen: boolean;
  defaultProjectsDir: string;
}

export interface RouteResult {
  outcome: "opened" | "focused" | "switched";
  label: string;
  projectId: string;
}

export interface Stats {
  dueToday: number;
  overdue: number;
  doneToday: number;
  total: number;
  remaining: number;
  percent: number;
}

export interface FilterCounts {
  all: number;
  open: number;
  done: number;
}

export interface OlderPage {
  total: number;
  items: Task[];
  nextCursor: string | null;
}

export interface UpcomingGroup {
  date: string;
  label: string;
  human: string;
  tasks: Task[];
}

export interface TagOption {
  name: string;
  openCount: number;
  total: number;
}

export interface BoardView {
  project: { id: string; name: string; path: string; revision: number };
  date: string;
  weekday: string;
  dateLabel: string;
  dayNumber: string;
  monthCn: string;
  year: string;
  stats: Stats;
  counts: FilterCounts;
  overdue: Task[];
  today: Task[];
  completedToday: Task[];
  upcomingGroups: UpcomingGroup[];
  older: OlderPage;
  tagOptions: TagOption[];
  historyMatches: number;
  allTags: TagOption[];
}

export type StatusFilter = "all" | "open" | "done";

export interface BoardQuery {
  status: StatusFilter;
  tag?: string;
  query?: string;
  olderCursor?: string;
}

export interface NewTaskInput {
  title: string;
  due?: string;
  priority?: number;
  tags?: string[];
  note?: string;
}

export interface TaskPatch {
  title?: string;
  due?: string;
  priority?: number;
  tags?: string[];
  note?: string;
}

export interface TodoErrorShape {
  code: string;
  message: string;
  details?: Record<string, unknown>;
}
