import { createRoot } from "react-dom/client";
import "../tokens.css";
import "./settings.css";
import { App } from "./App";

createRoot(document.getElementById("root")!).render(<App />);
