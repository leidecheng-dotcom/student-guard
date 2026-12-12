import { invoke, convertFileSrc } from "@tauri-apps/api/core";

export interface TimeWindow {
  start: string;
  end: string;
}
export interface Config {
  whitelist: string[];
  enforce_whitelist: boolean;
  whitelist_grace_sec: number;
  denylist: string[];
  enforce_denylist: boolean;
  schedule: TimeWindow[][];
  enforce_schedule: boolean;
  daily_limit_minutes: number;
  enforce_daily_limit: boolean;
  break_every_minutes: number;
  break_duration_minutes: number;
  enforce_break: boolean;
  screenshot_enabled: boolean;
  screenshot_interval_sec: number;
  screenshot_keep_days: number;
  url_log_enabled: boolean;
  url_log_interval_sec: number;
  url_keep_days: number;
  password_hash: string;
  autostart: boolean;
  hide_tray: boolean;
  mode: string;
  boot_mode: string;
  url_whitelist: string[];
  url_blacklist: string[];
  url_keywords: string[];
  enforce_url_filter: boolean;
  url_whitelist_only: boolean;
  time_grid: boolean[][];
  disconnect_network: boolean;
  hide_notifications: boolean;
  lock_warn_sec: number;
  session_end_ts: number;
  paused: boolean;
}
export interface Status {
  mode: string;
  used_minutes: number;
  remaining_minutes: number | null;
  session_remaining_sec: number | null;
}
export interface Version {
  version: string;
  build_time: string;
}
export interface Proc {
  pid: number;
  name: string;
  path: string | null;
}
export interface UrlRecord {
  id: number;
  ts: number;
  url: string;
  title: string;
  browser: string;
  blocked: boolean;
}
export interface ShotRecord {
  id: number;
  ts: number;
  path: string;
  width: number;
  height: number;
}
export interface EnforceEvent {
  id: number;
  ts: number;
  kind: string;
  target: string;
  reason: string;
}
export interface UsageRecord {
  id: number;
  ts: number;
  app: string;
  title: string;
  duration_sec: number;
}

export const api = {
  getConfig: () => invoke<Config>("get_config"),
  setConfig: (cfg: Config) => invoke<Config>("set_config", { cfg }),
  hasPassword: () => invoke<boolean>("has_password"),
  authCheck: (password: string) => invoke<boolean>("auth_check", { password }),
  authSet: (password: string) => invoke<void>("auth_set", { password }),
  listProcesses: () => invoke<Proc[]>("list_processes"),
  listUrls: (keyword: string, limit = 500) => invoke<UrlRecord[]>("list_urls", { keyword, limit }),
  listShots: (limit = 200) => invoke<ShotRecord[]>("list_shots", { limit }),
  listEvents: (limit = 200) => invoke<EnforceEvent[]>("list_events", { limit }),
  listUsage: (limit = 200) => invoke<UsageRecord[]>("list_usage", { limit }),
  usageMinutes: () => invoke<number>("get_usage_minutes"),
  exportUrls: (path: string) => invoke<number>("export_urls", { path }),
  selftest: () => invoke<Record<string, unknown>>("selftest"),
  getStatus: () => invoke<Status>("get_status"),
  getVersion: () => invoke<Version>("get_version"),
  setMode: (mode: string) => invoke<Config>("set_mode", { mode }),
  setSession: (minutes: number) => invoke<Config>("set_session", { minutes }),
  clearSession: () => invoke<Config>("clear_session"),
  setPaused: (paused: boolean) => invoke<Config>("set_paused", { paused }),
  lockSession: () => invoke<void>("lock_session"),
  clearUrls: () => invoke<number>("clear_urls"),
  clearShots: () => invoke<number>("clear_shots"),
  saveShot: (path: string, dest: string) => invoke<void>("save_shot", { path, dest }),
  getActiveApp: () => invoke<string | null>("get_active_app"),
  fileSrc: (path: string) => convertFileSrc(path),
};

export function fmtTs(ts: number): string {
  return new Date(ts * 1000).toLocaleString("zh-CN", { hour12: false });
}