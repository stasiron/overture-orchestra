const HEX = /^#[0-9a-fA-F]{6}$/;

export function isHexColor(s: string): boolean {
  return HEX.test(s);
}

function channel(hex: string, start: number): number {
  const c = parseInt(hex.slice(start, start + 2), 16) / 255;
  return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
}

/** WCAG relative luminance of a "#RRGGBB" color. */
export function luminance(hex: string): number {
  return (
    0.2126 * channel(hex, 1) +
    0.7152 * channel(hex, 3) +
    0.0722 * channel(hex, 5)
  );
}

/** Black or white, whichever has the higher WCAG contrast on `hex`. */
export function readableTextColor(hex: string): "#000000" | "#ffffff" {
  if (!isHexColor(hex)) return "#ffffff";
  const l = luminance(hex);
  const contrastBlack = (l + 0.05) / 0.05;
  const contrastWhite = 1.05 / (l + 0.05);
  return contrastBlack >= contrastWhite ? "#000000" : "#ffffff";
}
