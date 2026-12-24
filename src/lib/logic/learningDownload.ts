const ALLOWED_URL_PREFIX = "https://github.com/stasiron/overture-orchestra/";
const BAD_PATH_CHARS = /["$`\r\n]/;
const BAD_URL_CHARS = /["$`\r\n\s]/;

/** Builds the visible terminal command to download the learning pack. */
export function downloadPackCommand(path: string, url: string): string {
  if (!path || BAD_PATH_CHARS.test(path)) {
    throw new Error("Invalid learning pack destination path.");
  }
  if (!url.startsWith(ALLOWED_URL_PREFIX) || BAD_URL_CHARS.test(url)) {
    throw new Error("Invalid learning pack download URL.");
  }
  return `curl.exe -fL --create-dirs -o "${path}" "${url}"`;
}

/** True when the installed pack version differs from the running app version. */
export function isPackOutdated(
  packVersion: string,
  appVersion: string,
): boolean {
  return Boolean(packVersion && appVersion && packVersion !== appVersion);
}
