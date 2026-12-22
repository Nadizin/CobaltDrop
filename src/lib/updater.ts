import { invoke } from "@tauri-apps/api/core";

export interface InstallInfo {
  kind: string;
  self_update: boolean;
  download_url: string;
}

export interface UpdateInfo {
  available: boolean;
  signatureBlocked?: boolean;
  version?: string;
  body?: string;
  selfUpdate?: boolean;
  installKind?: string;
  downloadUrl?: string;
}

export const DOWNLOAD_PAGE = "";

export function isUpdateSignatureError(error: unknown): boolean {
  const message = error instanceof Error ? error.message : String(error);
  return /\b(?:signatures?|minisign)\b|\bsigned for version\b/i.test(message.replace(/https?:\/\/\S+/gi, ""))
    || /^Invalid (?:padding|input length: \d+|(?:last )?symbol \d+, offset \d+\.)$/i.test(message);
}

export function blockedUpdate(downloadUrl?: string): UpdateInfo {
  return { available: false, signatureBlocked: true, selfUpdate: false, downloadUrl: downloadUrl ?? DOWNLOAD_PAGE };
}

export async function getInstallInfo(): Promise<InstallInfo> {
  try {
    const info = await invoke<InstallInfo>("get_install_info");
    return {
      kind: info.kind || "portable",
      self_update: false,
      download_url: info.download_url ?? DOWNLOAD_PAGE,
    };
  } catch {
    return {
      kind: "unknown",
      self_update: false,
      download_url: DOWNLOAD_PAGE,
    };
  }
}

export async function checkForUpdate(): Promise<UpdateInfo> {
  return { available: false };
}

export async function installUpdate(_onProgress?: (percent: number | null) => void): Promise<InstallInfo | void> {
  return getInstallInfo();
}
