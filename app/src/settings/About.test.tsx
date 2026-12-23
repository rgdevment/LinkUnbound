import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import About from "./About";
import { downloadPage, type Ready, type Underway } from "./update";

const opened: string[] = [];
const invoke = vi.fn();

vi.mock("@tauri-apps/plugin-opener", () => ({
  openUrl: (url: string) => {
    opened.push(url);
    return Promise.resolve();
  },
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));

const BUILD = {
  version: "2.0.0",
  license: "GPL-3.0-only",
  repository: "https://github.com/rgdevment/LinkUnbound",
  candidates: false,
  candidatesApply: true,
  keptByTheStore: false,
};

const NEWER: Ready = {
  version: "2.1.0",
  route: "download",
  package: null,
  installs: true,
};

/// The Store can install what the Store itself offered, so this route installs too.
const FROM_STORE: Ready = { ...NEWER, route: "store" };

const settled = vi.fn();

/// Stands in for the window that owns the offer, so a look really does move what the screen
/// reads instead of the test asserting against a copy only it can see.
function Host({
  from,
  step,
  starring = false,
}: {
  from: Ready | null;
  step: Underway | null;
  starring?: boolean;
}) {
  const [ready, setReady] = useState(from);
  const [nothingNewer, setNothingNewer] = useState(false);
  const [asking, setAsking] = useState(starring);
  return (
    <About
      ready={ready}
      nothingNewer={nothingNewer}
      step={step}
      starring={asking}
      onStarSettled={() => setAsking(false)}
      onSettled={settled}
      onLook={(pressed) =>
        invoke("update_ready", { pressed }).then((one: unknown) => {
          const said = (one ?? null) as Ready | null;
          setReady(said);
          setNothingNewer(!!pressed && !said);
          return said;
        })
      }
    />
  );
}

function show(ready: Ready | null = null, step: Underway | null = null) {
  render(<Host from={ready} step={step} />);
}

function showAsking() {
  render(<Host from={null} step={null} starring />);
}

function answers(overrides: Record<string, (args?: unknown) => Promise<unknown>> = {}) {
  invoke.mockImplementation((cmd: string, args?: unknown) => {
    if (cmd in overrides) return overrides[cmd](args);
    if (cmd === "about") return Promise.resolve(BUILD);
    return Promise.resolve(null);
  });
}

describe("about", () => {
  beforeEach(() => {
    opened.length = 0;
    invoke.mockReset();
    settled.mockReset();
    answers();
  });

  it("names the licence, the ways to give and the sibling tools", async () => {
    show();
    expect(await screen.findByText("GPL-3.0-only")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Invítame un café/ })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Patrocinar en GitHub/ })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /CoPanda/ })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Tisty/ })).toBeInTheDocument();
  });

  it("brings the welcome back whenever it is asked for", async () => {
    show();
    await userEvent.click(
      await screen.findByRole("button", { name: "Ver la bienvenida de nuevo" }),
    );
    expect(invoke).toHaveBeenCalledWith("welcome_show");
  });

  it("puts the bear and the motto beside the name", async () => {
    show();
    const name = await screen.findByRole("heading", { name: "TaBear" });
    expect(name.parentElement?.previousElementSibling?.matches("img")).toBeTruthy();
    expect(screen.getByText("Cada enlace, donde tú decides.")).toBeInTheDocument();
  });

  /// Version and licence sit in separate nodes with a dot drawn between them, so the screen is
  /// asked for each fact rather than for one string that happens to contain both.
  it("reads the version from the build instead of a number typed into the screen", async () => {
    show();
    expect(await screen.findByText("2.0.0")).toBeInTheDocument();
    expect(screen.getByText("GPL-3.0-only")).toBeInTheDocument();
  });

  /// A link that navigates the webview would trap the user in the settings window with no way
  /// back, and one that reaches nothing at all is what a plain anchor does here.
  it("hands every link to the system browser", async () => {
    show();
    for (const name of [
      "Patrocinar en GitHub",
      "Invítame un café",
      "Tisty",
      "CoPanda",
      "Abrir el repositorio",
      "Informar de un problema",
    ]) {
      await userEvent.click(screen.getByRole("button", { name: new RegExp(name) }));
    }

    expect(opened).toEqual([
      "https://github.com/sponsors/rgdevment",
      "https://buymeacoffee.com/rgdevment",
      "https://www.tisty.app/",
      "https://www.copanda.app/",
      "https://github.com/rgdevment/LinkUnbound",
      "https://github.com/rgdevment/LinkUnbound/issues",
    ]);
  });

  it("says what the copy is before asking anything of the reader", async () => {
    show();
    expect(await screen.findByText("Sin telemetría")).toBeInTheDocument();
    expect(screen.getByText("Código abierto")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Dar una estrella en GitHub/ })).toBeInTheDocument();
  });

  it("asks for a rating only from a copy the store keeps", async () => {
    show();
    expect(await screen.findByText("2.0.0")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Valorar en la Store/ })).toBeNull();
    cleanup();

    answers({ about: () => Promise.resolve({ ...BUILD, keptByTheStore: true }) });
    show();
    await userEvent.click(await screen.findByRole("button", { name: /Valorar en la Store/ }));
    expect(opened).toEqual(["ms-windows-store://review/?ProductId=9N9F7C8Q43KC"]);
  });

  it("asks for the star in the card instead of twice on the same screen", async () => {
    showAsking();
    expect(await screen.findByRole("status")).toHaveTextContent("Gracias por usar TaBear");
    expect(screen.queryByRole("button", { name: /Dar una estrella en GitHub/ })).toBeNull();

    await userEvent.click(screen.getByRole("button", { name: "Ahora no" }));
    expect(screen.queryByRole("status")).toBeNull();
    expect(screen.getByRole("button", { name: /Dar una estrella en GitHub/ })).toBeInTheDocument();
  });

  it("says the copy is current when nothing newer was found", async () => {
    show();
    expect(screen.getByText("Estás en la última versión")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Actualizar" })).toBeNull();
  });

  it("looks again when asked, and says so while it does", async () => {
    let answer: (one: Ready) => void = () => {};
    answers({ update_ready: () => new Promise<Ready>((give) => (answer = give)) });
    show();

    await userEvent.click(screen.getByRole("button", { name: "Buscar ahora" }));
    expect(invoke).toHaveBeenCalledWith("update_ready", { pressed: true });
    expect(screen.getByText("Buscando…")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Buscar ahora" })).toBeDisabled();

    answer(NEWER);
    expect(await screen.findByText("Versión 2.1.0 disponible")).toBeInTheDocument();
  });

  /// No button, and a sentence that says what to do instead — not one promising an install that
  /// nothing here can perform.
  it("says what to do when the copy cannot install what it found", () => {
    show({ ...NEWER, route: "store", installs: false });
    expect(screen.queryByRole("button", { name: "Actualizar" })).toBeNull();
    expect(screen.getByText(/Ya está en este equipo/)).toBeInTheDocument();
    cleanup();

    show({ ...NEWER, route: "brew", installs: false });
    expect(screen.queryByRole("button", { name: "Actualizar" })).toBeNull();
    expect(screen.getByText(/Mueve TaBear a Aplicaciones/)).toBeInTheDocument();
  });

  it("offers what the store has even when nobody can say its number", () => {
    show({ ...FROM_STORE, version: "" });
    expect(screen.getByText("Microsoft Store tiene una versión nueva")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Actualizar" })).toBeEnabled();
  });

  it("tells a store copy why it can only wait, and opens the store for it", async () => {
    const waiting: Ready = { ...FROM_STORE, version: "", installs: false };

    show({ ...waiting, coming: "queued" });
    expect(screen.getByText("Microsoft Store está trayendo una versión nueva")).toBeInTheDocument();
    expect(screen.getByText(/ni el icono de la bandeja/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Actualizar" })).toBeNull();
    cleanup();

    show({ ...waiting, coming: "notYet", version: "2.1.0" });
    expect(screen.getByText("Versión 2.1.0 disponible")).toBeInTheDocument();
    expect(screen.getByText(/todavía no se la ofrece a este equipo/)).toBeInTheDocument();
    cleanup();

    show({ ...waiting, coming: "paused" });
    expect(screen.getByText("Microsoft Store tiene una versión nueva")).toBeInTheDocument();
    expect(screen.getByText(/la tiene en pausa/)).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Abrir Microsoft Store" }));
    expect(opened).toEqual(["ms-windows-store://downloadsandupdates"]);
  });

  it("says the store has nothing newer only once the store said so", async () => {
    answers({ about: () => Promise.resolve({ ...BUILD, keptByTheStore: true }) });
    show();
    expect(
      await screen.findByText(/Microsoft Store mantiene esta copia al día/),
    ).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "Buscar ahora" }));
    expect(
      await screen.findByText(
        "Microsoft Store no tiene nada más nuevo para esta copia ahora mismo",
      ),
    ).toBeInTheDocument();
  });

  it("tells a copy the store did not sell that the store does not update it", async () => {
    answers({
      about: () => Promise.resolve({ ...BUILD, keptByTheStore: true, notSold: true }),
    });
    show();
    expect(await screen.findByText(/Esta copia no vino de Microsoft Store/)).toBeInTheDocument();
  });

  it("says plainly when the store did not answer a press", async () => {
    answers({ update_ready: () => Promise.reject("updateUnanswered") });
    show();
    await userEvent.click(screen.getByRole("button", { name: "Buscar ahora" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Microsoft Store no respondió");
  });

  it("says there is no connection, not the latest version, when a press cannot reach the feed", async () => {
    answers({ update_ready: () => Promise.reject("updateOffline") });
    show();
    await userEvent.click(screen.getByRole("button", { name: "Buscar ahora" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Sin conexión");
    expect(screen.queryByText("Estás en la última versión")).not.toBeInTheDocument();
  });

  it("looks again when the offer it pressed is off the feed, and shows what is out now", async () => {
    answers({
      update_install: () => Promise.reject("updateMoved:2.1.1"),
      update_ready: () => Promise.resolve({ ...NEWER, version: "2.1.1" }),
    });
    show(NEWER);
    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("ahora se ofrece la 2.1.1");
    expect(await screen.findByText("Versión 2.1.1 disponible")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Actualizar" })).toBeEnabled();
  });

  it("installs the version it showed, and only once", async () => {
    show(NEWER);
    const update = screen.getByRole("button", { name: "Actualizar" });
    await userEvent.click(update);
    await userEvent.click(update);

    expect(invoke.mock.calls.filter(([cmd]) => cmd === "update_install")).toHaveLength(1);
  });

  /// The gap between the press and the first progress event is the whole signature check: with
  /// nothing said, the screen looked like the press had not registered.
  it("says something is underway before any progress arrives", async () => {
    answers({ update_install: () => new Promise(() => {}) });
    show(NEWER);
    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));

    expect(await screen.findByText("Preparando la actualización…")).toBeInTheDocument();
  });

  /// The Store installs without the window going anywhere, so the same button does the errand
  /// and the wording is the only thing that changes.
  it("installs a store copy from the store itself, without leaving the window", async () => {
    show(FROM_STORE);
    expect(screen.getByText(/La instala Microsoft Store/)).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));
    expect(invoke).toHaveBeenCalledWith("update_install");
  });

  /// Every other route is taken down by its own installer, so only this one comes back to a
  /// window that is still standing — and what it comes back to has to be the truth.
  it("says the copy is current once the store is done with it", async () => {
    show(FROM_STORE);
    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));

    expect(await screen.findByText("Estás en la última versión")).toBeInTheDocument();
    expect(settled, "the progress has to be cleared or it hides the button").toHaveBeenCalled();
  });

  it("names the store while it installs, rather than talking about an installer", async () => {
    show(FROM_STORE, { stage: "installing", far: 100 });
    expect(screen.getByText(/Microsoft Store está instalando/)).toBeInTheDocument();
  });

  it("reports how far the download has got to a screen reader too", async () => {
    show(NEWER, { stage: "getting", far: 40 });
    expect(screen.getByText("Descargando… 40 %")).toBeInTheDocument();
    expect(screen.getByRole("progressbar")).toHaveAttribute("aria-valuenow", "40");
    expect(screen.queryByRole("button", { name: "Actualizar" })).toBeNull();
  });

  /// A cancelled store update stopped sending progress but never said so, and the button stayed
  /// hidden behind the stale progress for the rest of the session.
  it("clears the progress when an update fails, so it can be tried again", async () => {
    answers({ update_install: () => Promise.reject("updateStopped") });
    show(FROM_STORE);
    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("La actualización se detuvo");
    expect(settled).toHaveBeenCalled();
  });

  /// The refusals travel as catalogue keys, or a Spanish window shows English prose from Rust.
  it("says a refusal in the reader's language", async () => {
    answers({ update_install: () => Promise.reject("updateElsewhere") });
    show(NEWER);
    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "La dirección de descarga no es la de nuestras versiones",
    );
    expect(
      screen.getByRole("button", { name: "Actualizar" }),
      "a failed attempt has to be retryable",
    ).toBeEnabled();
  });

  /// A fault nobody wrote a sentence for is worth showing raw; swallowing it leaves a dead button.
  it("shows an unexpected fault as it came", async () => {
    answers({ update_install: () => Promise.reject("the disk is full") });
    show(NEWER);
    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("the disk is full");
  });

  it("offers the download from the web after an install that failed on a download route", async () => {
    answers({ update_install: () => Promise.reject("the disk is full") });
    show(NEWER);
    expect(screen.queryByRole("button", { name: "Descargar desde la web" })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));

    await userEvent.click(await screen.findByRole("button", { name: "Descargar desde la web" }));
    expect(invoke).toHaveBeenCalledWith("system_open_elsewhere", { url: downloadPage("es") });
  });

  it("hides the download from the web again once install is pressed", async () => {
    answers({ update_install: () => Promise.reject("the disk is full") });
    show(NEWER);
    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));
    await screen.findByRole("button", { name: "Descargar desde la web" });

    answers({ update_install: () => new Promise(() => {}) });
    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));
    expect(screen.queryByRole("button", { name: "Descargar desde la web" })).toBeNull();
  });

  it("does not offer the download when the offer it pressed has moved", async () => {
    answers({
      update_install: () => Promise.reject("updateMoved:2.1.1"),
      update_ready: () => Promise.resolve({ ...NEWER, version: "2.1.1" }),
    });
    show(NEWER);
    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));

    await screen.findByText("Versión 2.1.1 disponible");
    expect(screen.queryByRole("button", { name: "Descargar desde la web" })).toBeNull();
  });

  it("does not offer the download after a failure on a store copy", async () => {
    answers({ update_install: () => Promise.reject("the disk is full") });
    show(FROM_STORE);
    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("the disk is full");
    expect(screen.queryByRole("button", { name: "Descargar desde la web" })).toBeNull();
  });

  it("clears a previous complaint when something new is tried", async () => {
    answers({ update_install: () => Promise.reject("updateBusy") });
    show(NEWER);
    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));
    expect(await screen.findByRole("alert")).toBeInTheDocument();

    answers();
    await userEvent.click(screen.getByRole("button", { name: "Actualizar" }));
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("offers the candidate track", async () => {
    show();
    const wants = await screen.findByRole("switch", { name: "Recibir versiones candidatas" });
    await userEvent.click(wants);

    expect(invoke).toHaveBeenCalledWith("update_candidates", { wants: true });
    expect(wants).toBeChecked();
  });

  /// The store carries no candidates, so offering the choice there would change nothing.
  it("keeps the candidate track from a copy the store keeps", async () => {
    answers({ about: () => Promise.resolve({ ...BUILD, candidatesApply: false }) });
    show();

    expect(await screen.findByText(/2\.0\.0/)).toBeInTheDocument();
    expect(screen.queryByRole("switch", { name: "Recibir versiones candidatas" })).toBeNull();
  });

  /// Changing track throws away what the old one found, so an offer left on screen would install
  /// nothing and complain about it.
  it("drops the standing offer when the track changes", async () => {
    show(NEWER);
    expect(screen.getByText("Versión 2.1.0 disponible")).toBeInTheDocument();

    await userEvent.click(
      await screen.findByRole("switch", { name: "Recibir versiones candidatas" }),
    );
    expect(await screen.findByText("Estás en la última versión")).toBeInTheDocument();
  });

  /// A switch left on after the backend refused would claim a track the copy is not on.
  it("puts the switch back when the choice is refused", async () => {
    answers({ update_candidates: () => Promise.reject("the file could not be written") });
    show();
    const wants = await screen.findByRole("switch", { name: "Recibir versiones candidatas" });
    await userEvent.click(wants);

    expect(await screen.findByRole("alert")).toHaveTextContent("could not be written");
    expect(wants).not.toBeChecked();
  });

  /// Two `<About>` in the DOM at once made an earlier version of this suite assert against the
  /// wrong tree, so the guard belongs here rather than in a comment.
  it("leaves nothing behind between renders", async () => {
    show();
    expect(await screen.findByText(/GPL-3.0/)).toBeInTheDocument();
    cleanup();
    expect(screen.queryByText(/GPL-3.0/)).toBeNull();
  });

  /// The report is meant to be pasted into a public issue, so the screen has to
  /// promise what the core actually redacts.
  it("saves a report and says where it landed", async () => {
    answers({
      report_save: () => Promise.resolve("C:/Users/x/Desktop/tabear-report-2026-12-08.txt"),
    });
    show();
    await userEvent.click(await screen.findByRole("button", { name: "Guardar informe…" }));
    expect(invoke).toHaveBeenCalledWith("report_save");
    expect(await screen.findByText(/tabear-report-2026-12-08\.txt/)).toBeInTheDocument();
  });

  it("saves the report without asking, since it destroys nothing", async () => {
    show();
    await userEvent.click(await screen.findByRole("button", { name: "Guardar informe…" }));
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it("says a refusal instead of leaving the report looking saved", async () => {
    answers({ report_save: () => Promise.reject("the folder refused the write") });
    show();
    await userEvent.click(await screen.findByRole("button", { name: "Guardar informe…" }));
    expect(await screen.findByText(/folder refused/)).toBeInTheDocument();
    expect(screen.queryByText(/Guardado en/)).toBeNull();
  });

  it("shows the report as text, and hides it when pressed again", async () => {
    answers({ report_text: () => Promise.resolve("TaBear report, format 1\napp: 2.0.0") });
    show();
    const button = await screen.findByRole("button", { name: "Ver informe" });
    expect(button).toHaveAttribute("aria-expanded", "false");

    await userEvent.click(button);
    expect(invoke).toHaveBeenCalledWith("report_text");
    const pre = await screen.findByText(/TaBear report, format 1/);
    expect(pre.tagName).toBe("PRE");
    expect(pre).toHaveTextContent("app: 2.0.0");

    await userEvent.click(await screen.findByRole("button", { name: "Ocultar informe" }));
    expect(screen.queryByText(/TaBear report, format 1/)).toBeNull();
    expect(screen.getByRole("button", { name: "Ver informe" })).toBeInTheDocument();
  });

  it("says a refusal when the report cannot be shown", async () => {
    answers({ report_text: () => Promise.reject("the log is unreadable") });
    show();
    await userEvent.click(await screen.findByRole("button", { name: "Ver informe" }));
    expect(await screen.findByText(/log is unreadable/)).toBeInTheDocument();
    expect(screen.queryByText(/TaBear report, format 1/)).toBeNull();
  });

  it("copies the report through the app and says it was copied", async () => {
    const copy = vi.fn(() => Promise.resolve());
    answers({ report_copy: copy });
    show();
    expect(screen.queryByText("Copiado. Pégalo en el issue.")).toBeNull();

    await userEvent.click(await screen.findByRole("button", { name: "Copiar informe" }));
    expect(invoke).toHaveBeenCalledWith("report_copy");
    expect(await screen.findByText("Copiado. Pégalo en el issue.")).toBeInTheDocument();
  });

  it("says a refusal instead of claiming the report was copied", async () => {
    answers({ report_copy: () => Promise.reject("the clipboard is busy") });
    show();
    await userEvent.click(await screen.findByRole("button", { name: "Copiar informe" }));
    expect(await screen.findByText(/clipboard is busy/)).toBeInTheDocument();
    expect(screen.queryByText("Copiado. Pégalo en el issue.")).toBeNull();
  });
});

describe("third-party notices", () => {
  beforeEach(() => {
    opened.length = 0;
    invoke.mockReset();
    answers();
  });

  function noticesSay(text: () => Promise<string>) {
    answers({ notices: text });
  }

  function asked() {
    return invoke.mock.calls.filter(([cmd]) => cmd === "notices").length;
  }

  it("are read from the binary only when opened, and close again", async () => {
    noticesSay(() => Promise.resolve("MIT License\n\nCopyright (c) someone"));
    show();

    const button = await screen.findByRole("button", { name: "Avisos de terceros" });
    expect(asked()).toBe(0);
    expect(button).toHaveAttribute("aria-expanded", "false");

    await userEvent.click(button);
    expect(await screen.findByText(/Copyright \(c\) someone/)).toBeInTheDocument();
    expect(asked()).toBe(1);
    expect(button).toHaveAttribute("aria-expanded", "true");

    await userEvent.click(button);
    expect(screen.queryByText(/Copyright \(c\) someone/)).not.toBeInTheDocument();
    expect(button).toHaveAttribute("aria-expanded", "false");
    expect(opened).toEqual([]);
  });

  it("are drawn as text and tables, not as the markdown they are written in", async () => {
    noticesSay(() =>
      Promise.resolve(
        "# Notices\n\n<!-- Written by `npm run notices`. Do not edit by hand. -->\n\n## In the window\n\n| Package | Licence |\n| --- | --- |\n| react | MIT |",
      ),
    );
    show();

    await userEvent.click(await screen.findByRole("button", { name: "Avisos de terceros" }));

    const cell = await screen.findByRole("cell", { name: "react" });
    expect(cell.closest("table")).not.toBeNull();
    expect(screen.queryByText(/\| --- \|/)).not.toBeInTheDocument();
    expect(screen.queryByText(/^## /)).not.toBeInTheDocument();
    expect(screen.queryByText(/Do not edit by hand/)).not.toBeInTheDocument();
  });

  it("never run what they carry written as html", async () => {
    noticesSay(() => Promise.resolve("<img src=x onerror=alert(1)> and nothing else"));
    show();

    await userEvent.click(await screen.findByRole("button", { name: "Avisos de terceros" }));

    const section = await screen.findByRole("region", { name: "Avisos de terceros" });
    expect(section).toHaveTextContent("and nothing else");
    expect(section.querySelector("img")).toBeNull();
  });

  it("open a link inside them in the system browser, not in the window", async () => {
    noticesSay(() => Promise.resolve("See https://crates.io/crates/slint"));
    show();

    await userEvent.click(await screen.findByRole("button", { name: "Avisos de terceros" }));
    await userEvent.click(
      await screen.findByRole("link", { name: "https://crates.io/crates/slint" }),
    );

    expect(opened).toEqual(["https://crates.io/crates/slint"]);
  });

  it("are asked for once while the first answer is still on its way", async () => {
    let answer: (text: string) => void = () => {};
    noticesSay(
      () =>
        new Promise<string>((resolve) => {
          answer = resolve;
        }),
    );
    show();

    const button = await screen.findByRole("button", { name: "Avisos de terceros" });
    await userEvent.click(button);
    await userEvent.click(button);
    expect(asked()).toBe(1);

    answer("MIT License");
    expect(await screen.findByText("MIT License")).toBeInTheDocument();
    expect(button).toHaveAttribute("aria-expanded", "true");
  });

  it("say so when they cannot be read", async () => {
    noticesSay(() => Promise.reject(new Error("no")));
    show();

    await userEvent.click(await screen.findByRole("button", { name: "Avisos de terceros" }));

    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("No se pudieron leer los avisos de terceros");
    expect(alert.previousElementSibling).toContainElement(
      screen.getByRole("button", { name: "Avisos de terceros" }),
    );
    expect(screen.queryByRole("region", { name: "Avisos de terceros" })).not.toBeInTheDocument();
  });
});

describe("licence texts", () => {
  beforeEach(() => {
    opened.length = 0;
    invoke.mockReset();
  });

  function shelvesSay(fail = false) {
    answers({
      notices: (args) => {
        if ((args as { licences: boolean }).licences) {
          return fail ? Promise.reject(new Error("no")) : Promise.resolve("Apache License 2.0");
        }
        return Promise.resolve("MIT License");
      },
    });
  }

  it("are asked for on their own button, and only when it is pressed", async () => {
    shelvesSay();
    show();

    const texts = await screen.findByRole("button", { name: "Textos de las licencias" });
    expect(invoke.mock.calls.some(([cmd]) => cmd === "notices")).toBe(false);

    await userEvent.click(texts);
    const shelf = await screen.findByRole("region", { name: "Textos de las licencias" });
    expect(shelf).toHaveTextContent("Apache License 2.0");
    expect(invoke).toHaveBeenCalledWith("notices", { licences: true });
    expect(texts).toHaveAttribute("aria-expanded", "true");
    expect(screen.getByRole("button", { name: "Avisos de terceros" })).toHaveAttribute(
      "aria-expanded",
      "false",
    );
  });

  it("give way to the notices when those are opened instead", async () => {
    shelvesSay();
    show();

    await userEvent.click(await screen.findByRole("button", { name: "Textos de las licencias" }));
    await screen.findByRole("region", { name: "Textos de las licencias" });
    await userEvent.click(screen.getByRole("button", { name: "Avisos de terceros" }));

    const shelf = await screen.findByRole("region", { name: "Avisos de terceros" });
    expect(shelf).toHaveTextContent("MIT License");
    expect(invoke).toHaveBeenCalledWith("notices", { licences: false });
    expect(
      screen.queryByRole("region", { name: "Textos de las licencias" }),
    ).not.toBeInTheDocument();
  });

  it("say so when they cannot be read", async () => {
    shelvesSay(true);
    show();

    await userEvent.click(await screen.findByRole("button", { name: "Textos de las licencias" }));

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "No se pudieron leer los textos de las licencias",
    );
  });
});

describe("about on Linux", () => {
  beforeEach(() => {
    invoke.mockReset();
    answers();
    Object.defineProperty(navigator, "platform", { value: "Linux x86_64", configurable: true });
  });
  afterEach(() => {
    Object.defineProperty(navigator, "platform", { value: "", configurable: true });
  });

  it("offers the update and says beforehand that the system asks for the password", async () => {
    show(NEWER);
    expect(
      await screen.findByText(
        "Se descarga, el sistema te pide tu contraseña para instalarla y TaBear se reinicia solo",
      ),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Actualizar" })).toBeInTheDocument();
    expect(screen.queryByText("Tu gestor de paquetes mantiene TaBear al día")).toBeNull();
  });

  it("tells a copy that no package installed where to get one", async () => {
    show({ ...NEWER, installs: false });
    expect(
      await screen.findByText(
        "Esta copia no se instaló desde el paquete .deb o .rpm, así que no puede actualizarse sola; descarga el paquete desde la web",
      ),
    ).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Actualizar" })).toBeNull();
  });

  it("says the password is being asked for while it installs", async () => {
    show(NEWER, { stage: "installing", far: 100 });
    expect(
      await screen.findByText("Instalando… el sistema te pide tu contraseña"),
    ).toBeInTheDocument();
  });

  it("says what to do when the password was not given or never asked for", async () => {
    answers({ update_install: () => Promise.reject("updateNotInstalled:package install failed") });
    show(NEWER);
    await userEvent.click(await screen.findByRole("button", { name: "Actualizar" }));

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "no se dio la contraseña o el sistema no pudo pedirla",
    );
    expect(screen.getByRole("button", { name: "Descargar desde la web" })).toBeInTheDocument();
  });
});
