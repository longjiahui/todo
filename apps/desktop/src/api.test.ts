import { describe, expect, it } from "vitest";
import { toTodoError } from "../src/api";

describe("toTodoError", () => {
  it("keeps structured backend errors", () => {
    const err = toTodoError({ code: "TASK_NOT_FOUND", message: "找不到任务：#9", details: { id: 9 } });
    expect(err.code).toBe("TASK_NOT_FOUND");
    expect(err.message).toContain("#9");
    expect(err.details).toEqual({ id: 9 });
  });

  it("normalizes unknown failures without leaking internals as codes", () => {
    expect(toTodoError("boom")).toEqual({ code: "INTERNAL", message: "boom", details: {} });
    expect(toTodoError(null).code).toBe("INTERNAL");
  });
});
