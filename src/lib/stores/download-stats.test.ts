import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

type DownloadStatsStore = typeof import("./download-stats.svelte");
let store: DownloadStatsStore;

function createStorage(initial: Record<string, string> = {}) {
  const data = new Map(Object.entries(initial));
  return {
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => { data.set(key, value); },
    removeItem: (key: string) => { data.delete(key); },
    clear: () => data.clear(),
  };
}

beforeEach(async () => {
  vi.resetModules();
  vi.stubGlobal("$state", <T>(value: T) => value);
  vi.stubGlobal("localStorage", createStorage());
  store = await import("./download-stats.svelte");
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("download-stats", () => {
  it("accumulates completed downloads", () => {
    store.recordDownloadComplete(1024);
    store.recordDownloadComplete(2048);
    expect(store.getDownloadStats()).toEqual({ totalDownloads: 2, totalBytes: 3072 });
    expect(localStorage.getItem("omniget_download_stats")).toBe(
      JSON.stringify({ totalDownloads: 2, totalBytes: 3072 }),
    );
  });

  it("clears the saved summary when the download history is cleared", () => {
    store.recordDownloadComplete(1024);
    store.resetDownloadStats();
    expect(store.getDownloadStats()).toEqual({ totalDownloads: 0, totalBytes: 0 });
    expect(localStorage.getItem("omniget_download_stats")).toBeNull();
  });
});
