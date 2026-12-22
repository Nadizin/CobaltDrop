import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const native = vi.hoisted(() => ({
  invoke: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: native.invoke }));

let store: typeof import("./update-store.svelte");
let updater: typeof import("$lib/updater");

beforeEach(async () => {
  vi.resetModules();
  vi.resetAllMocks();
  vi.stubGlobal("$state", <T>(value: T) => value);
  native.invoke.mockResolvedValue({ kind: "portable", self_update: false, download_url: "" });
  store = await import("./update-store.svelte");
  updater = await import("$lib/updater");
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("update store (updater plugin removed)", () => {
  it("resolves refreshUpdateInfo cleanly to unavailable without calling native updater", async () => {
    await store.refreshUpdateInfo();
    expect(store.getUpdateInfo()).toEqual({ available: false });
    expect(native.invoke).not.toHaveBeenCalled();
  });

  it("treats installAvailableUpdate as a safe no-op", async () => {
    await store.installAvailableUpdate();
    expect(store.getUpdateInfo()).toEqual({ available: false });
    expect(native.invoke).not.toHaveBeenCalled();
  });

  it("reports self_update false from getInstallInfo even if backend says otherwise", async () => {
    native.invoke.mockResolvedValueOnce({ kind: "installer", self_update: true, download_url: "" });
    const info = await updater.getInstallInfo();
    expect(info).toEqual({ kind: "installer", self_update: false, download_url: "" });
  });

  it("keeps signature error detection and blockedUpdate helpers working", () => {
    expect(updater.DOWNLOAD_PAGE).toBe("");
    expect(updater.isUpdateSignatureError(new Error("The signature verification failed"))).toBe(true);
    expect(updater.isUpdateSignatureError(new Error("Network timeout"))).toBe(false);
    expect(updater.blockedUpdate()).toEqual({
      available: false,
      signatureBlocked: true,
      selfUpdate: false,
      downloadUrl: "",
    });
  });
});
