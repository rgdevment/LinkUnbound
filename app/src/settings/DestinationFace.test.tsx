import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import DestinationFace, { BrowserIcon, ProfileFace } from "./DestinationFace";

const ICON = "data:image/png;base64,AA==";
const PICTURE = "data:image/png;base64,BB==";
const WORK = { color: "#188038", initial: "T", picture: null };

describe("where a link opens", () => {
  it("has the browser's icon, the profile's initial on its colour, and one name", () => {
    const { container } = render(
      <DestinationFace label="Chrome · Trabajo" icon={ICON} profile={WORK} />,
    );
    expect(screen.getByText("Chrome · Trabajo")).toHaveClass("truncate");
    expect(container.querySelector("img")).toHaveAttribute("src", ICON);
    expect(container.querySelector("circle")).toHaveAttribute("fill", "#188038");
    expect(container.querySelector("text")).toHaveTextContent("T");
  });

  /// The initial is a drawing: read out loud it would be one more word in the name.
  it("says only its name to a screen reader", () => {
    render(
      <button type="button">
        <DestinationFace label="Chrome · Trabajo" icon={ICON} profile={WORK} />
      </button>,
    );
    expect(screen.getByRole("button")).toHaveAccessibleName("Chrome · Trabajo");
  });

  it("draws the profile's own picture where it has one", () => {
    const { container } = render(
      <BrowserIcon src={ICON} profile={{ ...WORK, picture: PICTURE }} />,
    );
    const drawn = [...container.querySelectorAll("img")].map((one) => one.getAttribute("src"));
    expect(drawn).toEqual([ICON, PICTURE]);
    expect(container.querySelector("text")).toBeNull();
  });

  /// The list draws it at 22 px and the detail at 28, where it is the button for its colour.
  it("draws a profile on its own at the size asked, with no words of its own", () => {
    const { container, rerender } = render(<ProfileFace profile={WORK} size={28} />);
    const face = container.firstElementChild;
    expect(face).toHaveAttribute("width", "28");
    expect(face).toHaveAttribute("aria-hidden", "true");
    expect(container.querySelector("circle")).toHaveAttribute("fill", "#188038");
    rerender(<ProfileFace profile={{ ...WORK, color: "" }} size={28} />);
    expect(container.querySelector("circle")).toHaveAttribute("fill", "var(--mut)");
    rerender(<ProfileFace profile={{ ...WORK, picture: PICTURE }} size={22} />);
    expect(container.firstElementChild).toHaveAttribute("width", "22");
    expect(container.firstElementChild).toHaveAttribute("alt", "");
  });

  it("draws a window for a browser the system gives no icon for, and no badge without a profile", () => {
    const { container } = render(<DestinationFace label="Firefox" icon={null} />);
    expect(container.querySelectorAll("svg")).toHaveLength(1);
    expect(container.querySelector("circle")).toBeNull();
  });

  it("keeps only the name of a browser that is gone", () => {
    const { container } = render(<DestinationFace label="Brave" icon={ICON} profile={WORK} gone />);
    expect(container).toHaveTextContent(/^Brave$/);
    expect(container.querySelector("img, svg")).toBeNull();
  });
});
