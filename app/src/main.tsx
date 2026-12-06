import React from "react";
import ReactDOM from "react-dom/client";
import { platform } from "./platform";
import Settings from "./Settings";
import { follow } from "./theme";
import Welcome from "./Welcome";
import "./index.css";

follow();
document.documentElement.classList.toggle("no-blur", !platform().blursBehind);

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    {window.location.hash === "#welcome" ? <Welcome /> : <Settings />}
  </React.StrictMode>,
);
