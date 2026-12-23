import { invoke } from "@tauri-apps/api/core";
import type {
  BoardQuery,
  BoardView,
  NewTaskInput,
  ProjectContext,
  RouteResult,
  Task,
  TaskPatch,
  TodoErrorShape,
  WindowContext,
} from "./types";

export function toTodoError(error: unknown): TodoErrorShape {
  if (error && typeof error === "object" && "code" in error && "message" in error) {
    const e = error as { code: unknown; message: unknown; details?: Record<string, unknown> };
    return { code: String(e.code), message: String(e.message), details: e.details ?? {} };
  }
  return { code: "INTERNAL", message: typeof error === "string" ? error : "操作失败，请稍后重试", details: {} };
}

export const api = {
  getContext: () => invoke<WindowContext>("get_context"),
  switchProject: (projectId: string) => invoke<RouteResult>("switch_project", { projectId }),
  openProjectInWindow: (projectId: string) => invoke<RouteResult>("open_project_in_window", { projectId }),
  createAndOpenProject: (name: string, path: string) =>
    invoke<RouteResult>("create_and_open_project", { name, path }),
  openProjectPath: (path: string) => invoke<RouteResult>("open_project_path", { path }),
  renameProject: (projectId: string, name: string) =>
    invoke<ProjectContext>("rename_project_cmd", { projectId, name }),
  unregisterProject: (projectId: string) => invoke<void>("unregister_project_cmd", { projectId }),
  relocateProject: (projectId: string, path: string) =>
    invoke<ProjectContext>("relocate_project_cmd", { projectId, path }),
  trashProject: (projectId: string, confirmName: string) =>
    invoke<void>("trash_project_cmd", { projectId, confirmName }),
  getBoard: (projectId: string, query: BoardQuery) =>
    invoke<BoardView>("get_board", { projectId, query }),
  createTask: (projectId: string, input: NewTaskInput) =>
    invoke<Task>("create_task_cmd", { projectId, input }),
  updateTask: (projectId: string, id: number, patch: TaskPatch) =>
    invoke<Task>("update_task_cmd", { projectId, id, patch }),
  setTaskDone: (projectId: string, id: number, done: boolean) =>
    invoke<Task>("set_task_done", { projectId, id, done }),
  rescheduleTask: (projectId: string, id: number, due: string) =>
    invoke<Task>("reschedule_task_cmd", { projectId, id, due }),
  deleteTask: (projectId: string, id: number) =>
    invoke<Task>("delete_task_cmd", { projectId, id }),
  setWindowDirty: (dirty: boolean) => invoke<void>("set_window_dirty", { dirty }),
  setTrayNoticeSeen: () => invoke<void>("set_tray_notice_seen"),
  finalizeClose: () => invoke<void>("finalize_close"),
  performQuit: () => invoke<void>("perform_quit"),
};
