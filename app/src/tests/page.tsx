/// A settings page inside what the window gives it: the live region, the notices and `main`.
import { screen } from "@testing-library/react";
import type { ReactNode } from "react";
import Live from "../settings/Live";
import Toasts from "../settings/Toasts";

export function page(ui: ReactNode) {
  return (
    <Live>
      <Toasts>
        <main>{ui}</main>
      </Toasts>
    </Live>
  );
}

/// What a screen reader hears: the one status outside the page.
export function said(): string {
  const region = screen.getAllByRole("status").find((one) => !one.closest("main"));
  return region?.textContent ?? "";
}
