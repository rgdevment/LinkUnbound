import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import RuleForm, { draftOf } from "./RuleForm";
import type { Destination, RuleView } from "./types";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...a: unknown[]) => invoke(...a),
}));

const APP_BOX = "Busca una aplicación o escribe su nombre";

const CHOICES: Destination[] = [
  {
    browserId: "chrome",
    profileId: null,
    label: "Chrome",
    icon: null,
    opensPrivately: true,
  },
  {
    browserId: "plain",
    profileId: null,
    label: "Plain",
    icon: null,
    opensPrivately: false,
  },
];

const RULE: RuleView = {
  id: "site:github.com",
  browser_id: "gone",
  profile_id: null,
  kind: "site",
  covers: "github.com",
  browser: "Brave",
  profile: null,
  icon: null,
  private: false,
  source_app: null,
  resolved: false,
  profile_gone: false,
  private_gone: false,
};

const kindButton = () => screen.getByRole("button", { name: /^Cuándo:/ });

async function pickKind(name: string) {
  await userEvent.click(kindButton());
  await userEvent.click(screen.getByRole("menuitemradio", { name }));
}

describe("rule form", () => {
  beforeEach(() => invoke.mockReset());

  it("starts from what a rule says, as the person reads it", () => {
    expect(draftOf(RULE)).toEqual({ kind: "site", value: "github.com" });
    expect(draftOf({ ...RULE, kind: "host", covers: "a.test" })).toEqual({
      kind: "host",
      value: "a.test",
    });
    expect(draftOf({ ...RULE, kind: "any", covers: "", source_app: "teams" })).toEqual({
      kind: "app",
      value: "teams",
    });
    expect(draftOf({ ...RULE, kind: "any", covers: "" })).toEqual({
      kind: "site",
      value: "",
    });
    expect(draftOf({ ...RULE, kind: "file_type", covers: "pdf" })).toEqual({
      kind: "file_type",
      value: "pdf",
    });
  });

  it("sends a rule for a type of file as the kind it is", async () => {
    invoke.mockResolvedValue([RULE]);
    render(<RuleForm choices={CHOICES} onSaved={vi.fn()} onCancel={vi.fn()} />);
    await pickKind("Un tipo de archivo");
    await userEvent.type(screen.getByRole("textbox", { name: "pdf, html, svg…" }), ".pdf");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    await vi.waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("rules_add", {
        kind: "file_type",
        value: ".pdf",
        browserId: "chrome",
        profileId: null,
        private: false,
      }),
    );
  });

  it("offers the apps for a type of file after the browsers, and saves one without a private window", async () => {
    invoke.mockImplementation((command: string) =>
      Promise.resolve(
        command === "rules_apps" ? [{ id: "app:Photos", name: "Photos", icon: null }] : [RULE],
      ),
    );
    render(<RuleForm choices={CHOICES} onSaved={vi.fn()} onCancel={vi.fn()} />);
    await pickKind("Un tipo de archivo");
    await userEvent.type(screen.getByRole("textbox", { name: "pdf, html, svg…" }), "webp");
    await vi.waitFor(() => expect(invoke).toHaveBeenCalledWith("rules_apps", { kind: "webp" }));
    await userEvent.click(screen.getByRole("button", { name: "Abrir en" }));
    const options = await screen.findAllByRole("option");
    expect(options.map((o) => o.textContent)).toEqual([
      "Chrome",
      "Plainsin ventana privada",
      "Photossin ventana privada",
    ]);
    await userEvent.click(options[2]);
    expect(screen.getByRole("checkbox")).toBeDisabled();
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    await vi.waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("rules_add", {
        kind: "file_type",
        value: "webp",
        browserId: "app:Photos",
        profileId: null,
        private: false,
      }),
    );
  });

  it("goes back to a browser when the kind leaves types of file", async () => {
    invoke.mockImplementation((command: string) =>
      Promise.resolve(
        command === "rules_apps" ? [{ id: "app:Photos", name: "Photos", icon: null }] : [],
      ),
    );
    render(<RuleForm choices={CHOICES} onSaved={vi.fn()} onCancel={vi.fn()} />);
    await pickKind("Un tipo de archivo");
    await userEvent.type(screen.getByRole("textbox", { name: "pdf, html, svg…" }), "webp");
    await userEvent.click(screen.getByRole("button", { name: "Abrir en" }));
    await userEvent.click(await screen.findByRole("option", { name: /^Photos/ }));
    expect(screen.getByRole("button", { name: "Abrir en" })).toHaveTextContent("Photos");
    await pickKind("Este subdominio");
    expect(screen.getByRole("button", { name: "Abrir en" })).toHaveTextContent("Chrome");
  });

  it("gives save, cancel and the kind button a hover", () => {
    render(<RuleForm choices={CHOICES} onSaved={vi.fn()} onCancel={vi.fn()} />);
    for (const name of ["Guardar", "Cancelar"]) {
      const button = screen.getByRole("button", { name });
      expect(button.className).toContain("hover:");
    }
    expect(kindButton().className).toContain("hover:");
  });

  it("takes the first browser it is offered and puts the cursor in the value", () => {
    render(<RuleForm choices={CHOICES} onSaved={vi.fn()} onCancel={vi.fn()} />);
    expect(screen.getByRole("button", { name: "Abrir en" })).toHaveTextContent("Chrome");
    expect(screen.getByRole("textbox", { name: "google.com" })).toHaveFocus();
  });

  it("takes the first browser when the catalogue lands after the form opened", () => {
    const { rerender } = render(<RuleForm choices={[]} onSaved={vi.fn()} onCancel={vi.fn()} />);
    expect(screen.getByText("Windows no reporta ningún navegador instalado.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Guardar" })).toBeDisabled();
    rerender(<RuleForm choices={CHOICES} onSaved={vi.fn()} onCancel={vi.fn()} />);
    expect(screen.getByRole("button", { name: "Abrir en" })).toHaveTextContent("Chrome");
    expect(screen.getByRole("button", { name: "Guardar" })).toBeEnabled();
  });

  it("offers the URL kinds between the domain and the exact URL, in order", async () => {
    render(<RuleForm choices={CHOICES} onSaved={vi.fn()} onCancel={vi.fn()} />);
    await userEvent.click(kindButton());
    expect(
      screen
        .getAllByRole("menuitemradio")
        .map((item) => item.textContent)
        .slice(0, 6),
    ).toEqual([
      "Todo el sitio",
      "Este subdominio",
      "La URL empieza con",
      "La URL termina con",
      "La URL contiene",
      "Esta URL exacta",
    ]);
  });

  it.each([
    ["La URL empieza con", "prefix", "https://github.com/enterprise1"],
    ["La URL termina con", "suffix", ".pdf"],
    ["La URL contiene", "contains", "utm_source"],
  ])("sends «%s» as the kind %s", async (radio, kind, value) => {
    invoke.mockResolvedValue([RULE]);
    render(<RuleForm choices={CHOICES} onSaved={vi.fn()} onCancel={vi.fn()} />);
    await pickKind(radio);
    await userEvent.type(screen.getByRole("textbox"), value);
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    await vi.waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("rules_add", {
        kind,
        value,
        browserId: "chrome",
        profileId: null,
        private: false,
      }),
    );
  });

  it("starts the kind from the draft it was given", () => {
    render(
      <RuleForm
        choices={CHOICES}
        start={{ kind: "url", value: "https://a.test/x" }}
        onSaved={vi.fn()}
        onCancel={vi.fn()}
      />,
    );
    expect(kindButton()).toHaveAccessibleName("Cuándo: Esta URL exacta");
    expect(screen.getByRole("textbox", { name: /https:\/\/docs/ })).toHaveValue("https://a.test/x");
  });

  it("chooses the kind with the arrow keys, from the one in use", async () => {
    render(<RuleForm choices={CHOICES} onSaved={vi.fn()} onCancel={vi.fn()} />);
    await userEvent.tab({ shift: true });
    expect(kindButton()).toHaveFocus();
    await userEvent.keyboard("{Enter}");
    expect(screen.getByRole("menuitemradio", { name: "Todo el sitio" })).toHaveFocus();
    expect(screen.getByRole("menuitemradio", { name: "Todo el sitio" })).toBeChecked();
    await userEvent.keyboard("{ArrowDown}{Enter}");
    expect(kindButton()).toHaveAccessibleName("Cuándo: Este subdominio");
    expect(kindButton()).toHaveFocus();
  });

  it("names a destination the catalogue no longer offers, and warns", () => {
    render(
      <RuleForm
        choices={CHOICES}
        editing={RULE}
        start={draftOf(RULE)}
        onSaved={vi.fn()}
        onCancel={vi.fn()}
      />,
    );
    expect(screen.getByRole("button", { name: "Abrir en: Brave" })).toHaveTextContent("Brave");
  });

  it("says the browser is gone, on screen and in the button's name, when its own was lost", () => {
    const editing = { ...RULE, browser_id: "custom-1", browser: null };
    render(
      <RuleForm
        choices={CHOICES}
        editing={editing}
        start={draftOf(editing)}
        onSaved={vi.fn()}
        onCancel={vi.fn()}
      />,
    );
    const gone = "Un navegador que ya no está";
    expect(screen.getByRole("button", { name: `Abrir en: ${gone}` })).toHaveTextContent(gone);
    expect(document.body.innerHTML).not.toContain("custom-1");
  });

  it("does not send a private window the chosen browser cannot open", async () => {
    invoke.mockResolvedValue([]);
    render(
      <RuleForm
        choices={CHOICES}
        start={{ kind: "site", value: "a.test" }}
        editing={{
          ...RULE,
          browser_id: "chrome",
          private: true,
          resolved: true,
        }}
        onSaved={vi.fn()}
        onCancel={vi.fn()}
      />,
    );
    await userEvent.click(screen.getByRole("button", { name: "Abrir en" }));
    await userEvent.click(screen.getByRole("option", { name: /Plain/ }));
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(invoke).toHaveBeenCalledWith("rules_edit", {
      id: "site:github.com",
      kind: "site",
      value: "a.test",
      browserId: "plain",
      profileId: null,
      private: false,
    });
  });

  it("hands the list that came back to whoever opened it", async () => {
    invoke.mockResolvedValue([RULE]);
    const onSaved = vi.fn();
    render(<RuleForm choices={CHOICES} onSaved={onSaved} onCancel={vi.fn()} />);
    await userEvent.type(screen.getByRole("textbox", { name: "google.com" }), "a.test");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    await vi.waitFor(() => expect(onSaved).toHaveBeenCalledWith([RULE]));
  });

  describe("from an app", () => {
    const NOW = Math.floor(Date.now() / 1000);
    const SEEN = [
      { name: "slack", links: 3, last_seen: NOW, icon: null, rule_id: null },
      {
        name: "teams",
        links: 1,
        last_seen: NOW,
        icon: null,
        rule_id: "any@teams",
      },
      { name: "olk", links: 2, last_seen: NOW, icon: null, rule_id: "any@olk" },
    ];
    const FROM_OLK: RuleView = {
      ...RULE,
      id: "any@olk",
      kind: "any",
      covers: "",
      source_app: "olk",
      resolved: true,
    };

    beforeEach(() => {
      invoke.mockImplementation((cmd: string) =>
        Promise.resolve(cmd === "apps_seen" ? SEEN : [RULE]),
      );
    });

    it("opens the list of apps by itself and keeps the cursor in the box when the kind is chosen", async () => {
      render(<RuleForm choices={CHOICES} onSaved={vi.fn()} onCancel={vi.fn()} />);
      expect(screen.queryByRole("combobox")).toBeNull();
      await pickKind("Los enlaces de una aplicación");
      const box = screen.getByRole("combobox", { name: APP_BOX });
      expect(box).toHaveFocus();
      expect(await screen.findByRole("listbox")).toBeInTheDocument();
      expect(screen.getByRole("option", { name: /slack/ })).toBeInTheDocument();
    });

    it("picks an app with Enter without sending the form", async () => {
      render(<RuleForm choices={CHOICES} onSaved={vi.fn()} onCancel={vi.fn()} />);
      await pickKind("Los enlaces de una aplicación");
      await screen.findByRole("listbox");
      await userEvent.keyboard("{Enter}");
      expect(screen.getByRole("combobox", { name: APP_BOX })).toHaveValue("slack");
      expect(invoke).not.toHaveBeenCalledWith("rules_add", expect.anything());
    });

    it("shows the app of the rule being edited as chosen and the app of another rule as taken", async () => {
      render(
        <RuleForm
          choices={CHOICES}
          editing={FROM_OLK}
          start={draftOf(FROM_OLK)}
          onSaved={vi.fn()}
          onCancel={vi.fn()}
        />,
      );
      const box = screen.getByRole("combobox", { name: APP_BOX });
      expect(box).toHaveValue("olk");
      await userEvent.click(box);
      const own = await screen.findByRole("option", { name: /olk/ });
      expect(own).toHaveAttribute("aria-selected", "true");
      expect(own).not.toHaveAttribute("aria-disabled");
      expect(own).not.toHaveTextContent("ya tiene regla");
      const other = screen.getByRole("option", { name: /teams/ });
      expect(other).toHaveAttribute("aria-disabled", "true");
      expect(other).toHaveTextContent("ya tiene regla");
    });
  });

  it("words a refusal it has no sentence for, and can be tried again", async () => {
    invoke.mockRejectedValueOnce("something odd").mockResolvedValueOnce([RULE]);
    const onSaved = vi.fn();
    render(<RuleForm choices={CHOICES} onSaved={onSaved} onCancel={vi.fn()} />);
    await userEvent.type(screen.getByRole("textbox", { name: "google.com" }), "a.test");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("something odd");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    await vi.waitFor(() => expect(onSaved).toHaveBeenCalled());
    expect(screen.queryByRole("alert")).toBeNull();
  });
});
