/** Text that must never reach the PowerShell terminal through a skill or plugin command. */
export const ATTACKS = [
  "; rm x",
  "& calc",
  "| calc",
  "`n calc",
  "$(calc)",
  "$env:USERPROFILE",
  '" calc',
  "' calc",
  "’; calc",
  "\ncalc",
  "\r\ncalc",
  "%USERPROFILE%",
  "> x",
  "^x",
];
