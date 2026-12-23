type Box = { left: number; top: number; bottom: number };
type Size = { width: number; height: number };

const GAP = 4;
const MARGIN = 8;

/// Under the button while it fits there, else over it, else on the roomier side and cut to the
/// room there is. Never past the window's sides.
export function placed(button: Box, menu: Size, view: Size) {
  const left = Math.max(MARGIN, Math.min(button.left, view.width - menu.width - MARGIN));
  const below = view.height - button.bottom - GAP - MARGIN;
  const above = button.top - GAP - MARGIN;
  const up = menu.height > below && above > below;
  const maxHeight = Math.max(0, Math.min(menu.height, up ? above : below));
  const top = up ? button.top - GAP - maxHeight : button.bottom + GAP;
  return { left, top, maxHeight };
}
