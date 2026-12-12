import { describe, expect, it } from "vitest";
import { fmtTs } from "./api";

describe("fmtTs", () => {
  it("把 unix 秒格式化为非空字符串", () => {
    const s = fmtTs(1_700_000_000);
    expect(typeof s).toBe("string");
    expect(s.length).toBeGreaterThan(0);
  });
  it("epoch 0 可格式化", () => {
    expect(fmtTs(0).length).toBeGreaterThan(0);
  });
});