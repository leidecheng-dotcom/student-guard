import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";

// 锁屏前缓冲倒计时：屏幕中央超级大字，点击穿透，学生仍可继续操作。
export default function Countdown() {
  const [left, setLeft] = useState<number | null>(null);
  const [reason, setReason] = useState("");
  useEffect(() => {
    document.body.style.background = "transparent";
    const un = listen<{ left: number; reason: string }>("guard://countdown", (e) => {
      setLeft(e.payload.left);
      setReason(e.payload.reason);
    });
    return () => {
      un.then((f) => f());
    };
  }, []);
  if (left == null) return null;
  return (
    <div className="countdown-overlay">
      <div className="countdown-num">{left}</div>
      <div className="countdown-msg">时间到，{left} 秒后锁屏</div>
      <div className="countdown-reason">{reason} · 请保存好手头的操作</div>
    </div>
  );
}
