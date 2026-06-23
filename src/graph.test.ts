import { describe, expect, it } from "vitest";
import { EMPTY_GRAPH } from "./types/graph";

describe("graph types", () => {
  it("empty graph has zero connections", () => {
    expect(EMPTY_GRAPH.stats.total_connections).toBe(0);
    expect(EMPTY_GRAPH.nodes).toHaveLength(0);
  });
});

describe("hostname simplification", () => {
  function simplify(hostname: string): string {
    if (/^\d+\.\d+\.\d+\.\d+$/.test(hostname)) return hostname;
    const parts = hostname.split(".");
    return parts.slice(-2).join(".");
  }

  it("strips subdomains", () => {
    expect(simplify("www.google.com")).toBe("google.com");
  });

  it("preserves IPs", () => {
    expect(simplify("8.8.8.8")).toBe("8.8.8.8");
  });
});
