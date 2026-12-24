import { describe, expect, it } from "vitest";
import { downloadPackCommand, isPackOutdated } from "./learningDownload";

const VALID_URL =
  "https://github.com/stasiron/overture-orchestra/releases/download/v0.5.0/learning-pack.json";
const VALID_PATH =
  "C:\\Users\\Alice\\AppData\\Local\\app.overture.orchestra\\learning\\learning-pack.json";

describe("downloadPackCommand", () => {
  it("builds a curl.exe command for valid inputs", () => {
    expect(downloadPackCommand(VALID_PATH, VALID_URL)).toBe(
      `curl.exe -fL --create-dirs -o "${VALID_PATH}" "${VALID_URL}"`,
    );
  });

  it("rejects URLs outside the allowed repository", () => {
    expect(() =>
      downloadPackCommand(VALID_PATH, "https://example.com/learning-pack.json"),
    ).toThrow(/URL/);
    expect(() =>
      downloadPackCommand(
        VALID_PATH,
        "http://github.com/stasiron/overture-orchestra/releases/download/v1/learning-pack.json",
      ),
    ).toThrow(/URL/);
    expect(() =>
      downloadPackCommand(
        VALID_PATH,
        "https://github.com/stasiron/overture-orchestra.evil/learning-pack.json",
      ),
    ).toThrow(/URL/);
  });

  it("rejects unsafe characters in the URL", () => {
    for (const bad of ['"', "$", "`", "\n", "\r", " "]) {
      expect(() =>
        downloadPackCommand(VALID_PATH, `${VALID_URL}${bad}`),
      ).toThrow(/URL/);
    }
  });

  it("rejects empty paths and unsafe characters in the path", () => {
    expect(() => downloadPackCommand("", VALID_URL)).toThrow(/path/);
    for (const bad of ['"', "$", "`", "\n", "\r"]) {
      expect(() =>
        downloadPackCommand(`C:\\tmp\\a${bad}b.json`, VALID_URL),
      ).toThrow(/path/);
    }
  });
});

describe("isPackOutdated", () => {
  it("returns true only when both versions are set and differ", () => {
    expect(isPackOutdated("0.4.0", "0.5.0")).toBe(true);
    expect(isPackOutdated("0.5.0", "0.5.0")).toBe(false);
    expect(isPackOutdated("", "0.5.0")).toBe(false);
    expect(isPackOutdated("0.5.0", "")).toBe(false);
  });
});
