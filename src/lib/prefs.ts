import { load, type Store } from "@tauri-apps/plugin-store";

let store: Promise<Store> | null = null;

function open() {
  store ??= load("prefs.json", { autoSave: 300, defaults: {} });
  return store;
}

function isPlainObject(v: unknown): v is Record<string, unknown> {
  return typeof v === "object" && v !== null && !Array.isArray(v);
}

export async function getPref<T>(key: string, fallback: T): Promise<T> {
  try {
    const value = await (await open()).get<T>(key);
    if (value === undefined || value === null) return fallback;
    return isPlainObject(fallback) && isPlainObject(value) ? { ...fallback, ...value } : value;
  } catch {
    return fallback;
  }
}

export async function setPref(key: string, value: unknown) {
  try {
    await (await open()).set(key, value);
  } catch {
    return;
  }
}
