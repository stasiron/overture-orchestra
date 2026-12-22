import { describe, expect, it } from "vitest";
import {
  BAD_BRANCH,
  BAD_FILE,
  BAD_HASH,
  BAD_MESSAGE,
  BAD_URL,
  MAX_FILES,
  NO_FILES,
  NO_MESSAGE,
  TOO_MANY,
  checkHash,
  messageFlags,
  quoteBranch,
  quoteFiles,
  quotePath,
  quoteUrl,
} from "./gitQuote";
import { ATTACKS } from "./skillCommands.test-helpers";

const refused = (error: string) => ({ ok: false, error });
const ok = (value: string) => ({ ok: true, value });

describe("quoteBranch", () => {
  it("quotes names people use", () => {
    for (const name of ["main", "2o/a/step-4", "_x", "żółw", "a@b+c#1.2"]) {
      expect(quoteBranch(name)).toEqual(ok(`'${name}'`));
    }
  });

  it("refuses shell code, options, ranges and refspecs", () => {
    const bad = ["x';calc;'", "$(x)", "-f", "a..b", "", " x", "a b", "@{-1}"];
    bad.push("+main", ":main", "a:b", "x@{1}", "HEAD~1", "x^", "x\n", "/x");
    for (const name of [...bad, ...ATTACKS.map((a) => `x${a}`)]) {
      expect(quoteBranch(name), name).toEqual(refused(BAD_BRANCH));
    }
  });
});

describe("quotePath and quoteFiles", () => {
  it("quotes spaces, Polish letters and brackets", () => {
    expect(quoteFiles(["src/zażółć gęś.txt", "-f", "a..b", "new/"])).toEqual({
      ...ok("'src/zażółć gęś.txt' '-f' 'a..b' 'new/'"),
      literal: false,
    });
  });

  it("marks names Git would read as a pattern", () => {
    for (const file of ["a [1].txt", "x]", "*", "a?", ":(top)x", ":/"]) {
      expect(quoteFiles(["a.txt", file]), file).toMatchObject({
        ok: true,
        literal: true,
      });
    }
  });

  it("refuses paths outside the repository or of all of it", () => {
    const bad = ["", ".", "./", "..", "../x", "a/../b", "a/./b", "a//b", "/x"];
    bad.push("C:/x", "C:", "a\\b", "..\\x", "a b\\", "a:b", "x';calc;'");
    for (const file of [...bad, ...ATTACKS.map((a) => `x${a}`)]) {
      expect(quotePath(file), file).toEqual(refused(BAD_FILE));
      expect(quoteFiles(["ok.txt", file])).toEqual(
        refused(`${BAD_FILE}: ${file}`),
      );
    }
  });

  it("needs 1 to 50 files", () => {
    const files = Array.from({ length: MAX_FILES }, (_, i) => `f${i}`);
    expect(quoteFiles([])).toEqual(refused(NO_FILES));
    expect(quoteFiles(files).ok).toBe(true);
    expect(quoteFiles([...files, "x"])).toEqual(refused(TOO_MANY));
  });
});

describe("messageFlags", () => {
  it("doubles apostrophes and keeps shell characters as text", () => {
    expect(messageFlags("  fix: it's $(x) `n; & #1  ")).toEqual(
      ok("-m 'fix: it''s $(x) `n; & #1'"),
    );
  });

  it("splits the subject from a one-line description", () => {
    expect(messageFlags("Subject\r\n\r\nfirst\n  second\n")).toEqual(
      ok("-m 'Subject' -m 'first second'"),
    );
  });

  it("refuses quotes, control characters and a final backslash", () => {
    const quotes = [...'"‘’‚‛“”„'].map((q) => `a${q}b`);
    const bad = ["a\\", "a \\  ", "a\\\nbody", "a\nbody\\", "a\u001bb", "a\tb"];
    for (const text of [...quotes, ...bad, "a\rb", "a\u0000", "a\u2028b"]) {
      expect(messageFlags(text), text).toEqual(refused(BAD_MESSAGE));
    }
    for (const text of ["", " \n "]) {
      expect(messageFlags(text)).toEqual(refused(NO_MESSAGE));
    }
  });
});

describe("checkHash", () => {
  it("takes 7 to 64 hexadecimal digits", () => {
    for (const hash of ["1234567", "aBcDeF0", "f".repeat(64)]) {
      expect(checkHash(hash)).toEqual(ok(hash));
    }
    for (const hash of ["", "123456", "f".repeat(65), "HEAD", "1234567;x"]) {
      expect(checkHash(hash)).toEqual(refused(BAD_HASH));
    }
  });
});

describe("quoteUrl", () => {
  it("takes https and git@ addresses", () => {
    for (const url of [
      "https://github.com/o/r.git",
      "https://git.example.com:8443/a/~b/r",
      "git@github.com:o/r.git",
    ]) {
      expect(quoteUrl(` ${url} `)).toEqual(ok(`'${url}'`));
    }
  });

  it("refuses logins, other protocols and options", () => {
    for (const url of [
      "",
      "https://user:secret@github.com/o/r",
      "https://token@github.com/o/r",
      "https://github.com",
      "https://-x/o",
      "https://h/o?token=x",
      "http://github.com/o/r",
      "ext::sh -c calc",
      "file:///C:/x",
      "ssh://git@h/x",
      "C:/x",
      "../x",
      "--upload-pack=calc",
      "root@h:x",
      "git@-oProxyCommand=calc:x",
      "git@h:-x",
      "git@h:",
      ...ATTACKS.map((a) => `https://github.com/o/r${a}`),
      ...ATTACKS.map((a) => `git@github.com:o/r${a}`),
    ]) {
      expect(quoteUrl(url), url).toEqual(refused(BAD_URL));
    }
  });
});
