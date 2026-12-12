import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api, type Status } from "./api";

// 手动暂停遮挡罩：全屏遮挡，顶部仍显示剩余时间，中央「继续使用」按钮恢复。
export default function Pause() {
  const [status, setStatus] = useState<Status | null>(null);
  useEffect(() => {
    api.getStatus().then(setStatus);
    const un = listen<Status>("guard://status", (e) => setStatus(e.payload));
    return () => {
      un.then((f) => f());
    };
  }, []);
  const sess = status?.session_remaining_sec;
  const remaining = status?.remaining_minutes;
  const timeText =
    sess != null
      ? sess <= 60
        ? `${sess} 秒`
        : `${Math.ceil(sess / 60)} 分钟`
      : remaining == null
        ? "不限"
        : `${remaining} 分钟`;
  return (
    <div className="pause">
      <div className="pause-top">
        剩余时间 <strong>{timeText}</strong> <span className="pause-tag">已暂停 · 计时停止 · 已静音</span>
      </div>
      <div className="pause-center">
        <h1>⏸ 已暂停</h1>
        <p>屏幕已遮挡，使用计时与声音已停止。</p>
        <button className="btn pause-resume" onClick={() => api.setPaused(false)}>▶ 继续使用</button>
        <p className="pause-hint">点击继续：解开遮挡、恢复计时与声音</p>
      </div>
    </div>
  );
}
