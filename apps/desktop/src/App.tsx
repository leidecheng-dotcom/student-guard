import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { desktopDir, join } from "@tauri-apps/api/path";
import { open, ask, message } from "@tauri-apps/plugin-dialog";
import { api, fmtTs, type Config, type EnforceEvent, type Proc, type ShotRecord, type Status, type UrlRecord, type Version } from "./api";
import { appCategory, appLabel, sortApps, CATEGORY_NAMES } from "./appNames";

type Tab = "status" | "apps" | "time" | "urls" | "shots" | "settings";
const DAYS = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];

function makeGrid(): boolean[][] {
  return Array.from({ length: 7 }, () => Array.from({ length: 48 }, (_, s) => s >= 16 && s < 42));
}
function remainingText(s: Status | null): string {
  if (!s) return "…";
  if (s.session_remaining_sec != null) {
    const sec = s.session_remaining_sec;
    return sec <= 60 ? `单次 ${sec} 秒` : `单次 ${Math.ceil(sec / 60)} 分钟`;
  }
  return s.remaining_minutes == null ? "不限" : `${s.remaining_minutes} 分钟`;
}

function VersionTag() {
  const [v, setV] = useState<Version | null>(null);
  useEffect(() => {
    api.getVersion().then(setV).catch(() => {});
  }, []);
  if (!v) return null;
  return <span className="version-tag" title={`版本 ${v.version} · 构建 ${v.build_time}`}>v{v.version} · {v.build_time}</span>;
}

export default function App() {
  const [status, setStatus] = useState<Status | null>(null);
  const [cfg, setCfg] = useState<Config | null>(null);
  const [authed, setAuthed] = useState(false);
  const [needPw, setNeedPw] = useState(false);
  const [tab, setTab] = useState<Tab>("status");
  const [pw, setPw] = useState("");
  const [err, setErr] = useState("");
  const [promptParent, setPromptParent] = useState(false);

  useEffect(() => {
    api.getStatus().then(setStatus);
    api.hasPassword().then(setNeedPw);
    const un = listen<Status>("guard://status", (e) => setStatus(e.payload));
    // 每次打开管理面板（托盘/热键/单实例）须重新验证密码，清除已解锁状态。
    const unPanel = listen("guard://show-panel", () => {
      setAuthed(false);
      setCfg(null);
      setTab("status");
      setPw("");
      setErr("");
      api.hasPassword().then(setNeedPw);
    });
    return () => {
      un.then((f) => f());
      unPanel.then((f) => f());
    };
  }, []);

  const mode = status?.mode ?? "student";
  const loadCfg = useCallback(async () => {
    try {
      setCfg(await api.getConfig());
    } catch {
      /* 未解锁 */
    }
  }, []);
  useEffect(() => {
    if (mode === "parent" && authed) loadCfg();
  }, [mode, authed, loadCfg]);

  async function unlock(password: string): Promise<boolean> {
    const ok = await api.authCheck(password);
    if (ok) {
      setAuthed(true);
      setErr("");
      await loadCfg();
    } else setErr("密码错误");
    return ok;
  }
  async function enterParent() {
    if (await api.authCheck(pw)) {
      setAuthed(true);
      await api.setMode("parent");
      setStatus(await api.getStatus());
      await loadCfg();
      setPromptParent(false);
      setPw("");
      setErr("");
    } else setErr("密码错误");
  }
  async function toStudent() {
    await api.setMode("student");
    await api.lockSession();
    setAuthed(false);
    setCfg(null);
    setStatus(await api.getStatus());
  }
  async function save(next: Config) {
    setCfg(await api.setConfig(next));
  }
  async function session(minutes: number | null) {
    setCfg(minutes == null ? await api.clearSession() : await api.setSession(minutes));
  }

  if (!status) return <div className="gate"><div className="box">加载中…</div></div>;

  if (mode === "student")
    return (
      <>
        <StudentView status={status} onEnterParent={() => { setPromptParent(true); setPw(""); setErr(""); }} />
        {promptParent && (
          <div className="gate overlay">
            <div className="box">
              <h2>进入家长模式</h2>
              <input type="password" autoFocus value={pw} placeholder="监护人密码" onChange={(e) => setPw(e.target.value)} onKeyDown={(e) => e.key === "Enter" && enterParent()} />
              <div className="row" style={{ justifyContent: "center" }}>
                <button className="btn" onClick={enterParent}>确认</button>
                <button className="btn ghost" onClick={() => setPromptParent(false)}>取消</button>
              </div>
              {err && <p className="err">{err}</p>}
            </div>
          </div>
        )}
      </>
    );

  if (needPw && !authed)
    return (
      <div className="gate">
        <div className="box">
          <h2>🔒 监护人验证</h2>
          <input type="password" autoFocus value={pw} placeholder="监护人密码" onChange={(e) => setPw(e.target.value)} onKeyDown={(e) => e.key === "Enter" && unlock(pw)} />
          <button className="btn" onClick={() => unlock(pw)}>进入面板</button>
          {err && <p className="err">{err}</p>}
        </div>
      </div>
    );
  if (!cfg) return <div className="gate"><div className="box">加载中…</div></div>;

  const tabs: [Tab, string][] = [
    ["status", "状态"],
    ["apps", "应用管控"],
    ["time", "时间管控"],
    ["urls", "网址记录"],
    ["shots", "截屏记录"],
    ["settings", "设置"],
  ];
  return (
    <div className="app-col">
      <header className="topbar">
        <span className="brand">🛡️ StudentGuard</span>
        <span className="tag ok">家长模式</span>
        <VersionTag />
        <span className="spacer" />
        <span className="muted">学生剩余</span>
        <span className="top-remaining">{remainingText(status)}</span>
        <button className="btn ghost" onClick={toStudent}>回到学生模式</button>
      </header>
      <div className="app">
        <div className="sidebar">
          <div className="nav">
            {tabs.map(([t, name]) => (
              <button key={t} className={tab === t ? "active" : ""} onClick={() => setTab(t)}>{name}</button>
            ))}
          </div>
        </div>
        <div className="main">
          {tab === "status" && <StatusTab />}
          {tab === "apps" && <AppsTab cfg={cfg} save={save} />}
          {tab === "time" && <TimeTab cfg={cfg} save={save} status={status} onSession={session} />}
          {tab === "urls" && <UrlsTab />}
          {tab === "shots" && <ShotsTab />}
          {tab === "settings" && <SettingsTab cfg={cfg} save={save} onPwSet={() => setNeedPw(true)} />}
        </div>
      </div>
    </div>
  );
}

function StudentView({ status, onEnterParent }: { status: Status; onEnterParent: () => void }) {
  return (
    <div className="student">
      <header className="topbar">
        <span className="brand">🛡️ StudentGuard</span>
        <span className="tag">学生模式</span>
        <VersionTag />
        <span className="spacer" />
        <span className="muted">剩余时间</span>
        <span className="top-remaining big">{remainingText(status)}</span>
        <button className="btn ghost" onClick={onEnterParent}>进入家长模式</button>
      </header>
      <div className="student-body">
        <div className="student-remaining">{remainingText(status)}</div>
        <div className="muted">今日已使用 {status.used_minutes} 分钟</div>
        <p className="muted student-hint">当前为学生模式，应用与时间按监护人规则管控。<br />如需调整，请由监护人进入家长模式。</p>
      </div>
    </div>
  );
}

function StatusTab() {
  const [minutes, setMinutes] = useState(0);
  const [events, setEvents] = useState<EnforceEvent[]>([]);
  const [test, setTest] = useState("");
  const load = useCallback(async () => {
    setMinutes(await api.usageMinutes());
    setEvents(await api.listEvents(50));
  }, []);
  useEffect(() => {
    load();
    const t = setInterval(load, 3000);
    return () => clearInterval(t);
  }, [load]);
  return (
    <div>
      <h2>状态</h2>
      <div className="card"><div className="muted">今日已使用</div><div className="stat">{minutes} 分钟</div></div>
      <div className="card">
        <div className="row">
          <button className="btn ghost" onClick={async () => setTest(JSON.stringify(await api.selftest(), null, 2))}>平台自检</button>
          <span className="muted">验证进程/截屏/网址/活动窗口</span>
        </div>
        {test && <pre style={{ fontSize: 11, overflow: "auto" }}>{test}</pre>}
      </div>
      <div className="card">
        <h2 style={{ fontSize: 15 }}>强制事件</h2>
        <table>
          <thead><tr><th>时间</th><th>类型</th><th>目标</th><th>原因</th></tr></thead>
          <tbody>
            {events.map((e) => (
              <tr key={e.id}><td>{fmtTs(e.ts)}</td><td><span className={`tag ${e.kind === "kill" ? "kill" : "ok"}`}>{e.kind}</span></td><td>{e.target}</td><td>{e.reason}</td></tr>
            ))}
            {events.length === 0 && <tr><td colSpan={4} className="muted">暂无事件</td></tr>}
          </tbody>
        </table>
      </div>
    </div>
  );
}

function ProcessPicker({ cfg, save }: { cfg: Config; save: (c: Config) => Promise<void> }) {
  const [procs, setProcs] = useState<Proc[]>([]);
  const [kw, setKw] = useState("");
  const [cat, setCat] = useState("全部");
  const [target, setTarget] = useState<"whitelist" | "denylist">("whitelist");
  const load = useCallback(async () => setProcs(await api.listProcesses()), []);
  useEffect(() => {
    load();
    const t = setInterval(load, 5000);
    return () => clearInterval(t);
  }, [load]);
  const list = target === "whitelist" ? cfg.whitelist : cfg.denylist;
  const k = kw.trim().toLowerCase();
  const filtered = procs.filter((p) => !k || p.name.toLowerCase().includes(k) || appLabel(p.name).toLowerCase().includes(k));
  const uniq = sortApps(Array.from(new Set(filtered.map((p) => p.name)))).filter((n) => cat === "全部" || appCategory(n) === cat);
  function toggle(name: string) {
    const next = list.includes(name) ? list.filter((x) => x !== name) : [...list, name];
    save(target === "whitelist" ? { ...cfg, whitelist: next } : { ...cfg, denylist: next });
  }
  function addName(name: string) {
    if (!name || list.includes(name)) return;
    const next = [...list, name];
    save(target === "whitelist" ? { ...cfg, whitelist: next } : { ...cfg, denylist: next });
  }
  async function pickFile() {
    const sel = await open({ multiple: false, filters: [{ name: "可执行文件", extensions: ["exe"] }] });
    if (typeof sel === "string") addName(sel.split(/[\\/]/).pop() ?? sel);
  }
  async function addActive() {
    const a = await api.getActiveApp();
    if (a) addName(a);
    else await message("未检测到当前活动应用", { title: "StudentGuard", kind: "warning" });
  }
  return (
    <div className="card">
      <div className="row">
        <strong style={{ fontSize: 14 }}>从当前进程选择</strong>
        <select value={target} onChange={(e) => setTarget(e.target.value as "whitelist" | "denylist")}>
          <option value="whitelist">加入白名单</option>
          <option value="denylist">加入黑名单</option>
        </select>
        <input type="text" placeholder="搜索应用名 / 进程名" value={kw} onChange={(e) => setKw(e.target.value)} />
        <select value={cat} onChange={(e) => setCat(e.target.value)}>
          <option value="全部">全部分类</option>
          {CATEGORY_NAMES.map((c) => <option key={c} value={c}>{c}</option>)}
        </select>
        <button className="btn ghost" onClick={load}>刷新</button>
      </div>
      <div className="row">
        <button className="btn" onClick={pickFile}>📁 选择文件(.exe)添加</button>
        <button className="btn" onClick={addActive}>⚡ 添加当前活动应用</button>
        <span className="muted">勾选下方列表可批量添加/移除多个在用应用</span>
      </div>
      <div className="row">
        <button className="btn ghost" onClick={() => save(target === "whitelist" ? { ...cfg, whitelist: Array.from(new Set([...list, ...uniq])) } : { ...cfg, denylist: Array.from(new Set([...list, ...uniq])) })}>全选当前</button>
        <button className="btn danger" onClick={async () => { if (await ask(`清空${target === "whitelist" ? "白" : "黑"}名单？`, { title: "StudentGuard", kind: "warning" })) save(target === "whitelist" ? { ...cfg, whitelist: [] } : { ...cfg, denylist: [] }); }}>清空</button>
        <span className="muted">已选 {list.length} · 显示 {uniq.length}</span>
      </div>
      <div className="picker">
        {uniq.map((n) => (
          <label key={n} className="pick">
            <input type="checkbox" checked={list.includes(n)} onChange={() => toggle(n)} />
            <span className="pick-text">
              <span className="pick-name">{appLabel(n)}</span>
              <span className="pick-exe">{n} · {appCategory(n)}</span>
            </span>
          </label>
        ))}
        {uniq.length === 0 && <p className="muted">无匹配进程</p>}
      </div>
    </div>
  );
}

function AppList({ items, onRemove }: { items: string[]; onRemove: (name: string) => void }) {
  const [kw, setKw] = useState("");
  const [cat, setCat] = useState("全部");
  if (items.length === 0) return <p className="muted">暂无应用，请用下方选择器勾选或手动添加。</p>;
  const k = kw.trim().toLowerCase();
  const filtered = sortApps(items).filter((n) => {
    const matchKw = !k || n.toLowerCase().includes(k) || appLabel(n).toLowerCase().includes(k);
    const matchCat = cat === "全部" || appCategory(n) === cat;
    return matchKw && matchCat;
  });
  return (
    <div>
      <div className="row">
        <input type="text" placeholder="搜索应用名 / 进程名" value={kw} onChange={(e) => setKw(e.target.value)} />
        <select value={cat} onChange={(e) => setCat(e.target.value)}>
          <option value="全部">全部分类</option>
          {CATEGORY_NAMES.map((c) => <option key={c} value={c}>{c}</option>)}
        </select>
        <span className="muted">显示 {filtered.length} / {items.length}</span>
      </div>
      <div className="appgrid">
        {filtered.map((n, i) => (
          <div key={n} className="appcard">
            <span className="appcard-idx">{i + 1}</span>
            <span className="appcard-body">
              <span className="appcard-name">{appLabel(n)}</span>
              <span className="appcard-exe">{n} · {appCategory(n)}</span>
            </span>
            <button className="btn ghost small" onClick={() => onRemove(n)}>移除</button>
          </div>
        ))}
        {filtered.length === 0 && <p className="muted">无匹配应用</p>}
      </div>
    </div>
  );
}

function ManualAdd({ onAdd }: { onAdd: (name: string) => void }) {
  const [v, setV] = useState("");
  const submit = () => { if (v.trim()) { onAdd(v.trim()); setV(""); } };
  return (
    <div className="row">
      <input type="text" placeholder="手动输入进程名（如 notepad.exe）" value={v} onChange={(e) => setV(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") submit(); }} />
      <button className="btn ghost" onClick={submit}>添加</button>
    </div>
  );
}

function AppsTab({ cfg, save }: { cfg: Config; save: (c: Config) => Promise<void> }) {
  const setList = (target: "whitelist" | "denylist", next: string[]) =>
    save(target === "whitelist" ? { ...cfg, whitelist: next } : { ...cfg, denylist: next });
  const add = (target: "whitelist" | "denylist", name: string) => {
    const list = target === "whitelist" ? cfg.whitelist : cfg.denylist;
    if (!name || list.includes(name)) return;
    setList(target, [...list, name]);
  };
  const remove = (target: "whitelist" | "denylist", name: string) => {
    const list = target === "whitelist" ? cfg.whitelist : cfg.denylist;
    setList(target, list.filter((x) => x !== name));
  };
  return (
    <div>
      <h2>应用管控</h2>
      <p className="muted">黑白名单同时启用时，同一应用如有冲突，<strong>以黑名单为准</strong>（会被终止）。</p>
      <div className="card">
        <div className="switch"><input type="checkbox" checked={cfg.enforce_whitelist} onChange={(e) => save({ ...cfg, enforce_whitelist: e.target.checked })} /><label>启用白名单模式（学生模式仅允许列表内应用）</label></div>
        <div className="row"><label>宽限期(秒)</label><input type="number" value={cfg.whitelist_grace_sec} onChange={(e) => save({ ...cfg, whitelist_grace_sec: Number(e.target.value) })} /></div>
        <div className="switch"><input type="checkbox" checked={cfg.enforce_denylist} onChange={(e) => save({ ...cfg, enforce_denylist: e.target.checked })} /><label>启用黑名单模式（终止列表内应用，优先于白名单）</label></div>
      </div>
      <ProcessPicker cfg={cfg} save={save} />
      <div className="card">
        <label>白名单应用（按固定顺序显示）</label>
        <AppList items={cfg.whitelist} onRemove={(n) => remove("whitelist", n)} />
        <ManualAdd onAdd={(n) => add("whitelist", n)} />
      </div>
      <div className="card">
        <label>黑名单应用（按固定顺序显示）</label>
        <AppList items={cfg.denylist} onRemove={(n) => remove("denylist", n)} />
        <ManualAdd onAdd={(n) => add("denylist", n)} />
      </div>
    </div>
  );
}

function TimeTab({ cfg, save, status, onSession }: { cfg: Config; save: (c: Config) => Promise<void>; status: Status | null; onSession: (m: number | null) => Promise<void> }) {
  const grid = cfg.time_grid.length ? cfg.time_grid : makeGrid();
  const [mins, setMins] = useState(30);
  const sessSet = cfg.session_end_ts > 0;
  const sess = status?.session_remaining_sec;
  function setCell(d: number, s: number, v: boolean) {
    const g = grid.map((row, i) => (i === d ? row.map((c, j) => (j === s ? v : c)) : row));
    save({ ...cfg, time_grid: g });
  }
  function preset(kind: "all" | "none" | "work") {
    const g = kind === "work" ? makeGrid() : Array.from({ length: 7 }, () => Array.from({ length: 48 }, () => kind === "all"));
    save({ ...cfg, time_grid: g });
  }
  return (
    <div>
      <h2>时间管控</h2>
      <div className="card">
        <strong style={{ fontSize: 14 }}>单次使用（临时场景）</strong>
        <p className="muted">家长一次性设定可用时长，到点先屏幕中央大字倒计时缓冲（可继续操作）再锁屏；独立于每日/时段管控，适合临时借用电脑。</p>
        {sessSet ? (
          <div className="row">
            <span className={sess != null && sess > 0 ? "tag ok" : "tag warn"}>{sess != null && sess > 0 ? "进行中" : "已到点锁定"}</span>
            <span className="top-remaining">{sess != null ? (sess <= 60 ? `${sess} 秒` : `${Math.ceil(sess / 60)} 分钟`) : "…"}</span>
            <button className="btn danger" onClick={() => onSession(null)}>取消单次</button>
          </div>
        ) : (
          <div className="row">
            <label>时长(分钟)</label>
            <input type="number" min={1} value={mins} onChange={(e) => setMins(Number(e.target.value))} />
            <button className="btn" onClick={() => onSession(mins)}>开始单次使用</button>
            {[15, 30, 60].map((m) => <button key={m} className="btn ghost" onClick={() => onSession(m)}>{m} 分钟</button>)}
          </div>
        )}
      </div>
      <div className="card">
        <div className="switch"><input type="checkbox" checked={cfg.enforce_daily_limit} onChange={(e) => save({ ...cfg, enforce_daily_limit: e.target.checked })} /><label>启用每日时长上限</label></div>
        <div className="row"><label>上限(分钟，0=不限)</label><input type="number" value={cfg.daily_limit_minutes} onChange={(e) => save({ ...cfg, daily_limit_minutes: Number(e.target.value) })} /></div>
        <p className="muted">超期先大字倒计时缓冲，再锁屏阻断，不自动关机。</p>
      </div>
      <div className="card">
        <div className="switch"><input type="checkbox" checked={cfg.enforce_break} onChange={(e) => save({ ...cfg, enforce_break: e.target.checked })} /><label>启用视力保护</label></div>
        <div className="row"><label>每使用(分钟)</label><input type="number" value={cfg.break_every_minutes} onChange={(e) => save({ ...cfg, break_every_minutes: Number(e.target.value) })} /><label>休息(分钟)</label><input type="number" value={cfg.break_duration_minutes} onChange={(e) => save({ ...cfg, break_duration_minutes: Number(e.target.value) })} /></div>
      </div>
      <div className="card">
        <div className="switch"><input type="checkbox" checked={cfg.enforce_schedule} onChange={(e) => save({ ...cfg, enforce_schedule: e.target.checked })} /><label>启用允许时段（7×48 半小时网格，蓝=允许）</label></div>
        <div className="row">
          <button className="btn ghost" onClick={() => preset("work")}>预设 08–21</button>
          <button className="btn ghost" onClick={() => preset("all")}>全允许</button>
          <button className="btn ghost" onClick={() => preset("none")}>全禁止</button>
          <div className="switch"><input type="checkbox" checked={cfg.disconnect_network} onChange={(e) => save({ ...cfg, disconnect_network: e.target.checked })} /><label>禁止时段自动断网</label></div>
        </div>
        <div className="gridwrap">
          <div className="gridhead"><span className="gridhead-corner" />{Array.from({ length: 24 }, (_, h) => <span key={h} className="gridhead-hour">{h}</span>)}</div>
          {DAYS.map((d, di) => (
            <div className="gridrow" key={d}>
              <span className="gridlabel">{d}</span>
              {Array.from({ length: 48 }, (_, s) => (
                <button key={s} className={`cell ${grid[di]?.[s] ? "on" : ""}`} title={`${d} ${Math.floor(s / 2)}:${s % 2 ? "30" : "00"}`} onClick={() => setCell(di, s, !grid[di]?.[s])} />
              ))}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

function UrlsTab() {
  const [kw, setKw] = useState("");
  const [onlyBlocked, setOnlyBlocked] = useState(false);
  const [urls, setUrls] = useState<UrlRecord[]>([]);
  const load = useCallback(async () => setUrls(await api.listUrls(kw, 1000)), [kw]);
  useEffect(() => {
    load();
  }, [load]);
  const shown = onlyBlocked ? urls.filter((u) => u.blocked) : urls;
  return (
    <div>
      <h2>网址记录</h2>
      <div className="card">
        <div className="row">
          <input type="text" placeholder="按网址/标题过滤" value={kw} onChange={(e) => setKw(e.target.value)} />
          <div className="switch"><input type="checkbox" checked={onlyBlocked} onChange={(e) => setOnlyBlocked(e.target.checked)} /><label>只看违禁</label></div>
          <button className="btn ghost" onClick={load}>刷新</button>
          <button className="btn ghost" onClick={async () => { const n = await api.exportUrls("studentguard-urls.tsv"); await message(`已导出 ${n} 条`, { title: "StudentGuard" }); }}>导出 TSV</button>
          <button className="btn danger" onClick={async () => { if (await ask("清除全部网址记录？", { title: "StudentGuard", kind: "warning" })) { await api.clearUrls(); load(); } }}>清除</button>
        </div>
        <table>
          <thead><tr><th>时间</th><th>网址</th><th>标题</th><th>浏览器</th><th>违禁</th></tr></thead>
          <tbody>
            {shown.map((u) => (
              <tr key={u.id}><td>{fmtTs(u.ts)}</td><td>{u.url}</td><td className="muted">{u.title}</td><td>{u.browser}</td><td>{u.blocked ? <span className="tag kill">违禁</span> : ""}</td></tr>
            ))}
            {shown.length === 0 && <tr><td colSpan={5} className="muted">暂无记录</td></tr>}
          </tbody>
        </table>
      </div>
    </div>
  );
}

function ShotsTab() {
  const [shots, setShots] = useState<ShotRecord[]>([]);
  const [idx, setIdx] = useState(0);
  const [playing, setPlaying] = useState(false);
  const load = useCallback(async () => setShots(await api.listShots(500)), []);
  useEffect(() => {
    load();
  }, [load]);
  useEffect(() => {
    if (!playing || shots.length === 0) return;
    const t = setInterval(() => setIdx((i) => (i + 1) % shots.length), 2000);
    return () => clearInterval(t);
  }, [playing, shots.length]);
  const cur = shots[idx];
  async function saveCur() {
    if (!cur) return;
    const dest = await join(await desktopDir(), `studentguard-${cur.ts}.jpg`);
    await api.saveShot(cur.path, dest);
    await message(`已另存到桌面：${dest}`, { title: "StudentGuard" });
  }
  return (
    <div>
      <h2>截屏记录</h2>
      <div className="card">
        <div className="row">
          <button className="btn ghost" onClick={load}>刷新</button>
          <button className="btn ghost" onClick={() => setPlaying((p) => !p)}>{playing ? "停止回放" : "幻灯片回放"}</button>
          <button className="btn ghost" onClick={saveCur} disabled={!cur}>另存当前</button>
          <button className="btn danger" onClick={async () => { if (await ask("清除全部截屏？", { title: "StudentGuard", kind: "warning" })) { await api.clearShots(); load(); setIdx(0); } }}>清除</button>
          <span className="muted">{shots.length} 张 {cur ? `· 第 ${idx + 1} 张` : ""}</span>
        </div>
        {cur && <img src={api.fileSrc(cur.path)} style={{ width: "100%", borderRadius: 8 }} onClick={() => setPlaying(false)} />}
      </div>
      <div className="grid">
        {shots.map((s, i) => (
          <div className="shot" key={s.id}>
            <img src={api.fileSrc(s.path)} onClick={() => { setIdx(i); setPlaying(false); }} />
            <div className="cap">{fmtTs(s.ts)} · {s.width}×{s.height}</div>
          </div>
        ))}
        {shots.length === 0 && <p className="muted">暂无截屏（需在设置启用）</p>}
      </div>
    </div>
  );
}

function SettingsTab({ cfg, save, onPwSet }: { cfg: Config; save: (c: Config) => Promise<void>; onPwSet: () => void }) {
  const [pw, setPw] = useState("");
  return (
    <div>
      <h2>设置</h2>
      <div className="card">
        <h2 style={{ fontSize: 15 }}>监护人密码</h2>
        <div className="row">
          <input type="password" placeholder="设置/修改密码" value={pw} onChange={(e) => setPw(e.target.value)} />
          <button className="btn" onClick={async () => { await api.authSet(pw); setPw(""); onPwSet(); await message("密码已设置", { title: "StudentGuard" }); }}>保存密码</button>
        </div>
        <p className="muted">所有配置与记录查看均需密码。</p>
      </div>
      <div className="card">
        <h2 style={{ fontSize: 15 }}>网址过滤</h2>
        <div className="switch"><input type="checkbox" checked={cfg.enforce_url_filter} onChange={(e) => save({ ...cfg, enforce_url_filter: e.target.checked })} /><label>启用网址过滤</label></div>
        <div className="switch"><input type="checkbox" checked={cfg.url_whitelist_only} onChange={(e) => save({ ...cfg, url_whitelist_only: e.target.checked })} /><label>只允许访问网址白名单</label></div>
        <label>网址白名单（每行一个域名/片段）</label>
        <textarea value={cfg.url_whitelist.join("\n")} onChange={(e) => save({ ...cfg, url_whitelist: e.target.value.split("\n").map((s) => s.trim()).filter(Boolean) })} />
        <label>网址黑名单</label>
        <textarea value={cfg.url_blacklist.join("\n")} onChange={(e) => save({ ...cfg, url_blacklist: e.target.value.split("\n").map((s) => s.trim()).filter(Boolean) })} />
        <label>关键词（命中即违禁）</label>
        <textarea value={cfg.url_keywords.join("\n")} onChange={(e) => save({ ...cfg, url_keywords: e.target.value.split("\n").map((s) => s.trim()).filter(Boolean) })} />
      </div>
      <div className="card">
        <h2 style={{ fontSize: 15 }}>截屏</h2>
        <div className="switch"><input type="checkbox" checked={cfg.screenshot_enabled} onChange={(e) => save({ ...cfg, screenshot_enabled: e.target.checked })} /><label>启用定时截屏</label></div>
        <div className="row"><label>间隔(秒，≥10)</label><input type="number" min={10} value={cfg.screenshot_interval_sec} onChange={(e) => save({ ...cfg, screenshot_interval_sec: Math.max(10, Number(e.target.value)) })} /><label>保留(天)</label><input type="number" value={cfg.screenshot_keep_days} onChange={(e) => save({ ...cfg, screenshot_keep_days: Number(e.target.value) })} /></div>
      </div>
      <div className="card">
        <h2 style={{ fontSize: 15 }}>网址记录</h2>
        <div className="switch"><input type="checkbox" checked={cfg.url_log_enabled} onChange={(e) => save({ ...cfg, url_log_enabled: e.target.checked })} /><label>启用网址记录</label></div>
        <div className="row"><label>采集间隔(秒)</label><input type="number" value={cfg.url_log_interval_sec} onChange={(e) => save({ ...cfg, url_log_interval_sec: Number(e.target.value) })} /><label>保留(天)</label><input type="number" value={cfg.url_keep_days} onChange={(e) => save({ ...cfg, url_keep_days: Number(e.target.value) })} /></div>
      </div>
      <div className="card">
        <div className="switch"><input type="checkbox" checked={cfg.autostart} onChange={(e) => save({ ...cfg, autostart: e.target.checked })} /><label>开机自启</label></div>
        <div className="row"><label>开机默认模式</label>
          <select value={cfg.boot_mode} onChange={(e) => save({ ...cfg, boot_mode: e.target.value })}>
            <option value="student">学生模式（受控）</option>
            <option value="parent">家长模式（需密码进入配置）</option>
          </select>
        </div>
        <div className="switch"><input type="checkbox" checked={cfg.hide_tray} onChange={(e) => save({ ...cfg, hide_tray: e.target.checked })} /><label>隐藏托盘图标（热键 Ctrl+Alt+B 调出）</label></div>
        <div className="switch"><input type="checkbox" checked={cfg.hide_notifications} onChange={(e) => save({ ...cfg, hide_notifications: e.target.checked })} /><label>隐藏通知提示</label></div>
        <div className="row"><label>锁屏缓冲倒计时(秒)</label><input type="number" min={0} value={cfg.lock_warn_sec} onChange={(e) => save({ ...cfg, lock_warn_sec: Number(e.target.value) })} /><span className="muted">到点后先大字提醒，期间可继续操作</span></div>
      </div>
    </div>
  );
}