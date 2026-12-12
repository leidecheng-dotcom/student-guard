import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api, type Status } from "./api";

export default function Hud() {
  const [status, setStatus] = useState<Status | null>(null);
  useEffect(() => {
    document.body.style.background = "transparent";
    api.getStatus().then(setStatus);
    const un = listen<Status>("guard://status", (e) => setStatus(e.payload));
    return () => {
      un.then((f) => f());
    };
  }, []);
  const sess = status?.session_remaining_sec;
  const remaining = status?.remaining_minutes;
  let label = "剩余";
  let text: string;
  let low = false;
  if (sess != null) {
    label = "单次";
    if (sess <= 60) {
      text = `${sess} 秒`;
      low = sess <= 20;
    } else {
      const m = Math.ceil(sess / 60);
      text = `${m} 分钟`;
      low = m <= 5;
    }
  } else {
    text = remaining == null ? "不限" : `${remaining} 分钟`;
    low = remaining != null && remaining <= 5;
  }
  return (
    <div className="hud">
      <span className="hud-label">{label}</span>
      <span className={low ? "hud-value low" : "hud-value"}>{text}</span>
      <button className="hud-stop" title="停止：锁定遮挡、暂停计时、静音；点继续恢复" onClick={() => api.setPaused(true)}>⏸ 停止</button>
    </div>
  );
}