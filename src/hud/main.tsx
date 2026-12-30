import { createRoot } from "react-dom/client";
import "../tokens.css";
import "./pad.css";
import "./hud.css";
import { Hud } from "./Hud";

createRoot(document.getElementById("root")!).render(<Hud />);
