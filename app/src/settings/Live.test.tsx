import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import Live, { useTell } from "./Live";

function Moves() {
  const tell = useTell();
  return (
    <button type="button" onClick={() => tell("Google Chrome, 2 of 5")}>
      move
    </button>
  );
}

it("is there before it has anything to say, and says the same words twice as two", async () => {
  const user = userEvent.setup();
  render(
    <Live>
      <Moves />
    </Live>,
  );
  const region = screen.getByRole("status");
  expect(region).toHaveTextContent("");
  const move = screen.getByRole("button");
  move.focus();
  await user.keyboard("{Enter}");
  expect(region).toHaveTextContent("Google Chrome, 2 of 5");
  const first = region.firstChild;
  await user.keyboard("{Enter}");
  expect(region).toHaveTextContent("Google Chrome, 2 of 5");
  expect(region.firstChild).not.toBe(first);
  expect(move).toHaveFocus();
});

it("lets a piece drawn without it work in silence", async () => {
  const user = userEvent.setup();
  render(<Moves />);
  await user.click(screen.getByRole("button"));
  expect(screen.queryByRole("status")).toBeNull();
});
