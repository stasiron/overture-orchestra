import { describe, expect, it } from "vitest";
import { notificationText, shouldNotify } from "./notify";

describe("shouldNotify", () => {
  it("notifies when a running session starts waiting", () => {
    expect(shouldNotify("running", "waiting")).toBe("waiting");
  });
  it("notifies when a session exits", () => {
    expect(shouldNotify("running", "exited")).toBe("exited");
    expect(shouldNotify("waiting", "exited")).toBe("exited");
  });
  it("stays quiet when the status does not change", () => {
    expect(shouldNotify("waiting", "waiting")).toBeNull();
  });
  it("stays quiet when work resumes", () => {
    expect(shouldNotify("waiting", "running")).toBeNull();
  });
  it("stays quiet for sessions it did not know", () => {
    expect(shouldNotify(undefined, "waiting")).toBeNull();
    expect(shouldNotify(undefined, "exited")).toBeNull();
  });
});

describe("notificationText", () => {
  it("names project and agent", () => {
    expect(notificationText("waiting", "Party Games", "Claude Opus")).toBe(
      "Party Games: Claude Opus is waiting for you",
    );
    expect(notificationText("exited", "Rivers of Power", "Gemini")).toBe(
      "Rivers of Power: Gemini finished",
    );
  });
});
