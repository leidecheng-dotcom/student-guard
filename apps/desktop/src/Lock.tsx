import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "./api";

export default function Lock() {
  const [reason, setReason] = useState("已锁定");
  const [remaining, setRemaining] = useState(0);
  const [pw, setPw] = useState("");
  const [err, setErr] = useState("");
  useEffect(() => {
    const un = listen<{ reason: string; breakRemainingSec: number }>("guard://lock-info", (e) => {
      setReason(e.payload.reason);
      setRemaining(e.payload.breakRemainingSec);
    });
    return () => {
      un.then((f) => f());
    };
  }, []);
  useEffect(() => {
    const t = setInterval(() => setRemaining((r) => Math.max(0, r - 1)), 1000);
    return () => clearInterval(t);
  }, []);
  async function unlock() {
    const ok = await api.authCheck(pw);
    if (ok) {
      setErr("");
      await api.setMode("parent");
    } else {
      setErr("密码错误");
    }
  }
  const mm = Math.floor(remaining / 60);
  const ss = String(remaining % 60).padStart(2, "0");
  return (
    <div className="lock">
      <h1>🔒 StudentGuard</h1>
      <p className="lock-reason">{reason}</p>
      {remaining > 0 && <p className="countdown">休息倒计时 {mm}:{ss}</p>}
      <div className="lock-unlock">
        <input
          type="password"
          autoFocus
          value={pw}
          placeholder="监护人密码"
          onChange={(e) => setPw(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && unlock()}
        />
        <button className="btn" onClick={unlock}>解锁</button>
      </div>
      {err && <p className="err">{err}</p>}
      <p className="lock-hint">输入监护人密码解锁，进入家长模式</p>
    </div>
  );
}
