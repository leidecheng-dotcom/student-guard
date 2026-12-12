import { createRoot } from "react-dom/client";
import App from "./App";
import Lock from "./Lock";
import Hud from "./Hud";
import Countdown from "./Countdown";
import Pause from "./Pause";
import "./styles.css";

const hash = window.location.hash;
const view = hash.includes("countdown") ? <Countdown /> : hash.includes("pause") ? <Pause /> : hash.includes("lock") ? <Lock /> : hash.includes("hud") ? <Hud /> : <App />;
createRoot(document.getElementById("root")!).render(view);