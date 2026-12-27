import { describe, expect, it } from "vitest";
import type { CoreResponse } from "../api/types";
import { cleanExample, exampleFromResponse, uniqueName } from "./examples";

function response(status: number, headers: [string, string][], body: string): CoreResponse {
  return {
    status,
    version: "HTTP/1.1",
    url: "http://a.test/",
    headers: headers.map(([name, value]) => ({ name, value })),
    body: { encoding: "utf8", data: body },
    timings: { total_ms: 1 },
    sizes: { request_headers: 0, request_body: 0, response_headers: 0, response_body: 0, response_body_decoded: 0 },
    trace: [],
  } as unknown as CoreResponse;
}

describe("examples", () => {
  it("names examples uniquely", () => {
    expect(uniqueName("ok", [])).toBe("ok");
    expect(uniqueName("ok", ["ok", "ok-2"])).toBe("ok-3");
  });

  it("keeps the content of a response, not its transfer details", () => {
    const e = exampleFromResponse(
      response(
        404,
        [
          ["Content-Type", "application/json"],
          ["Content-Length", "12"],
          ["Date", "today"],
          ["X-Trace", "a"],
          ["X-Trace", "b"],
        ],
        '{"error":1}',
      ),
      ["status-404"],
    );
    expect(e).toEqual({
      name: "status-404-2",
      status: 404,
      headers: { "Content-Type": "application/json", "X-Trace": ["a", "b"] },
      body: '{"error":1}',
    });
    expect(exampleFromResponse(response(200, [], ""), [])).toEqual({ name: "ok" });
  });

  it("drops empty fields", () => {
    expect(cleanExample({ name: "a", status: 200, headers: {}, body: "", delay_ms: 0, match: {} })).toEqual({ name: "a" });
    expect(cleanExample({ name: "a", body: "x", body_file: "f.json" })).toEqual({ name: "a", body_file: "f.json" });
  });
});
