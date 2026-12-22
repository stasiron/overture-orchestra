import { describe, expect, it } from "vitest";
import { promptFolder, sameFolder } from "./gitTerminal";

// Shapes recorded from Windows PowerShell 5.1 in a pseudo terminal.
const START =
  "\x1b[?9001h\x1b[?1004h\x1b[m\x1b]0;C:\\WINDOWS\\powershell.exe\x07\x1b[?25h";
const PROMPT = `${START}PS C:\\work\\app> `;
const TYPED =
  "\x1b[?25l\x1b[93mg\x1b[m\x1b[?25h\x1b[?25l\x1b[93m\x08git \x1b[37msta";
const BLANK = "\x1b[K\r\n".repeat(10);

describe("promptFolder", () => {
  it("reads the folder of an empty prompt", () => {
    expect(promptFolder(PROMPT)).toBe("C:\\work\\app");
    expect(promptFolder("PS C:\\Zażółć (kopia) & x> ")).toBe(
      "C:\\Zażółć (kopia) & x",
    );
    expect(promptFolder("(base) PS C:\\work> ")).toBe("C:\\work");
  });

  it("reads network and WSL folders and other drives", () => {
    expect(promptFolder("PS \\\\srv\\share> ")).toBe("\\\\srv\\share");
    expect(
      promptFolder(
        "PS Microsoft.PowerShell.Core\\FileSystem::\\\\wsl$\\Ubuntu\\x> ",
      ),
    ).toBe("\\\\wsl$\\Ubuntu\\x");
    expect(promptFolder("PS HKLM:\\> ")).toBe("HKLM:\\");
  });

  it("uses the last prompt, after a command or cd", () => {
    expect(promptFolder(`${PROMPT}cd ..\r\n\x1b[mPS C:\\work> `)).toBe(
      "C:\\work",
    );
    expect(promptFolder(`${PROMPT}x\r\nReceiving 100%\rPS C:\\b> `)).toBe(
      "C:\\b",
    );
  });

  it("joins a long path broken over lines", () => {
    expect(promptFolder("ok\r\nPS C:\\work\\very-lo\r\nng-name> ")).toBe(
      "C:\\work\\very-long-name",
    );
  });

  it("survives the repaint after a resize and after cls", () => {
    const repaint = `\x1b[?25l\x1b[8;12;80t\x1b[HPS C:\\work\\app>${BLANK}\x1b[K\x1b[1;17H\x1b[?25h`;
    expect(promptFolder(PROMPT + repaint)).toBe("C:\\work\\app");
    expect(
      promptFolder(`${PROMPT}cls\x1b[H${BLANK}\x1b[H\x1b[?25hPS C:\\a> `),
    ).toBe("C:\\a");
  });

  it("is null while a command runs, also after a resize", () => {
    const run = `${PROMPT}\x1b[93mgit \x1b[37mfetch\x1b[m\r\n`;
    expect(promptFolder(run)).toBeNull();
    expect(
      promptFolder(
        `${run}\x1b[HPS C:\\work\\app> \x1b[93mgit fetch${BLANK}\x1b[3;1H`,
      ),
    ).toBeNull();
    expect(
      promptFolder(`${PROMPT}cls; sleep 60\r\n\x1b[H${BLANK}\x1b[H`),
    ).toBeNull();
  });

  it("is null when text is typed and not sent", () => {
    expect(promptFolder(PROMPT + TYPED)).toBeNull();
    // The cursor went back to the start of the text (Home).
    expect(promptFolder(`${PROMPT}${TYPED}\x1b[1;17H`)).toBeNull();
  });

  it("is null at questions and other prompts", () => {
    for (const end of [
      "Password for 'https://me@example.com': ",
      "Enter passphrase for key 'C:\\Users\\me/.ssh/id_ed25519': ",
      "Are you sure you want to continue connecting (yes/no)? ",
      ">> ",
      "PS C:\\work\\app>> ",
      "remote: PS C:\\work\\app> ",
    ])
      expect(promptFolder(`${PROMPT}git push\r\n${end}`), end).toBeNull();
    expect(promptFolder("")).toBeNull();
  });
});

describe("sameFolder", () => {
  it("ignores case, slash direction and a trailing slash", () => {
    expect(sameFolder("c:/Work/App/", "C:\\work\\app")).toBe(true);
    expect(sameFolder("C:\\", "c:/")).toBe(true);
    expect(sameFolder("C:\\work", "C:\\work\\app")).toBe(false);
  });
});
