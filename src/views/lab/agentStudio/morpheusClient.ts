//! Client for the Morpheus Desktop / Hermes Agent Core (`tui_gateway` JSON-RPC 2.0 over WebSocket
//! + loopback REST health & dashboard token discovery).
//! Pure TypeScript module — zero React, DOM, or Tauri imports.

import { buildExternalAgentHandoffPrompt } from "./externalAgentBridge.ts";
import { computeTimelineReadiness } from "./timelineMapper.ts";
import type { AgentVideoProject, VaultItem } from "./types.ts";

export const DEFAULT_MORPHEUS_BASE_URL = "http://127.0.0.1:9119";
export const DEFAULT_MORPHEUS_PROFILE = "morpheus";
export const MORPHEUS_CONFIG_STORAGE_KEY = "sublix.morpheus.config.v1";

export type MorpheusBrainMode = "morpheus" | "local";

export interface StorageLike {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem?(key: string): void;
}

export interface MorpheusConfig {
  baseUrl: string;
  profile: string;
  sessionToken?: string;
  autoApplyPatches: boolean;
}

export interface MorpheusStatus {
  online: boolean;
  baseUrl: string;
  profile: string;
  version?: string;
  authRequired?: boolean;
  hasToken?: boolean;
  error?: string;
}

export interface MorpheusStreamCallbacks {
  onStart?: () => void;
  onDelta?: (delta: string, accumulated: string) => void;
}

export interface WebSocketLike {
  readyState: number;
  send(data: string): void;
  close(code?: number, reason?: string): void;
  onopen: ((event: unknown) => void) | null;
  onmessage: ((event: { data: unknown }) => void) | null;
  onerror: ((event: unknown) => void) | null;
  onclose: ((event: { code?: number; reason?: string }) => void) | null;
}

export interface MorpheusGatewayClientOptions {
  wsFactory?: (url: string) => WebSocketLike;
}

interface MorpheusGatewayEvent {
  type: string;
  session_id?: string;
  profile?: string;
  payload?: Record<string, unknown>;
}

const DEFAULT_CONFIG: MorpheusConfig = {
  baseUrl: DEFAULT_MORPHEUS_BASE_URL,
  profile: DEFAULT_MORPHEUS_PROFILE,
  sessionToken: "",
  autoApplyPatches: true,
};

function getSafeStorage(storage?: StorageLike): StorageLike | null {
  if (storage) return storage;
  try {
    if (typeof globalThis !== "undefined" && "localStorage" in globalThis) {
      return globalThis.localStorage as unknown as StorageLike;
    }
  } catch {
    // Ignore storage access errors.
  }
  return null;
}

function isRecord(val: unknown): val is Record<string, unknown> {
  return typeof val === "object" && val !== null && !Array.isArray(val);
}

/**
 * Normalizes a Morpheus Gateway HTTP URL (`127.0.0.1:9119` -> `http://127.0.0.1:9119`).
 */
export function normalizeMorpheusBaseUrl(raw?: string): string {
  const trimmed = String(raw ?? "").trim();
  const withScheme = trimmed
    ? /^[a-zA-Z][a-zA-Z0-9+.-]*:\/\//.test(trimmed)
      ? trimmed
      : `http://${trimmed}`
    : DEFAULT_MORPHEUS_BASE_URL;

  const parsed = new URL(withScheme);
  if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
    throw new Error(`Unsupported Morpheus URL protocol: ${parsed.protocol}`);
  }
  return `${parsed.origin}${parsed.pathname.replace(/\/+$/, "")}`;
}

/**
 * Extracts `window.__HERMES_SESSION_TOKEN__` injected by the Morpheus / Hermes
 * local dashboard index HTML (mirrors `dashboard-token.ts`).
 */
export function extractMorpheusSessionTokenFromHtml(html: string): string | null {
  const match = /window\.__HERMES_SESSION_TOKEN__\s*=\s*("(?:\\.|[^"\\])*")/.exec(
    String(html ?? ""),
  );
  if (!match) return null;
  try {
    const parsed = JSON.parse(match[1]);
    return typeof parsed === "string" && parsed.trim() ? parsed.trim() : null;
  } catch {
    return null;
  }
}

/**
 * Builds the `ws://` or `wss://` gateway URL for `/api/ws` with token or ticket query auth.
 */
export function buildMorpheusWsUrl(
  baseUrl: string,
  auth?: { token?: string; ticket?: string },
): string {
  const clean = normalizeMorpheusBaseUrl(baseUrl);
  const parsed = new URL(`${clean}/api/ws`);
  parsed.protocol = parsed.protocol === "https:" ? "wss:" : "ws:";
  if (auth?.ticket?.trim()) {
    parsed.searchParams.set("ticket", auth.ticket.trim());
  } else if (auth?.token?.trim()) {
    parsed.searchParams.set("token", auth.token.trim());
  }
  return parsed.toString();
}

export function loadMorpheusConfig(storage?: StorageLike): MorpheusConfig {
  const store = getSafeStorage(storage);
  if (!store) return { ...DEFAULT_CONFIG };
  try {
    const raw = store.getItem(MORPHEUS_CONFIG_STORAGE_KEY);
    if (!raw) return { ...DEFAULT_CONFIG };
    const parsed = JSON.parse(raw);
    if (!isRecord(parsed)) return { ...DEFAULT_CONFIG };
    let baseUrl = DEFAULT_MORPHEUS_BASE_URL;
    try {
      baseUrl = normalizeMorpheusBaseUrl(
        typeof parsed.baseUrl === "string" ? parsed.baseUrl : undefined,
      );
    } catch {
      baseUrl = DEFAULT_MORPHEUS_BASE_URL;
    }
    const profile =
      typeof parsed.profile === "string" && parsed.profile.trim()
        ? parsed.profile.trim()
        : DEFAULT_MORPHEUS_PROFILE;
    const sessionToken =
      typeof parsed.sessionToken === "string" ? parsed.sessionToken : "";
    const autoApplyPatches =
      typeof parsed.autoApplyPatches === "boolean"
        ? parsed.autoApplyPatches
        : true;
    return { baseUrl, profile, sessionToken, autoApplyPatches };
  } catch {
    return { ...DEFAULT_CONFIG };
  }
}

export function saveMorpheusConfig(
  config: MorpheusConfig,
  storage?: StorageLike,
): MorpheusConfig {
  let cleanBase = DEFAULT_MORPHEUS_BASE_URL;
  try {
    cleanBase = normalizeMorpheusBaseUrl(config.baseUrl);
  } catch {
    cleanBase = DEFAULT_MORPHEUS_BASE_URL;
  }
  const normalized: MorpheusConfig = {
    baseUrl: cleanBase,
    profile: config.profile.trim() || DEFAULT_MORPHEUS_PROFILE,
    sessionToken: config.sessionToken ?? "",
    autoApplyPatches: Boolean(config.autoApplyPatches),
  };
  const store = getSafeStorage(storage);
  if (store) {
    try {
      store.setItem(MORPHEUS_CONFIG_STORAGE_KEY, JSON.stringify(normalized));
    } catch {
      // Ignore quota errors.
    }
  }
  return normalized;
}

async function fetchWithTimeout(
  fetchImpl: typeof fetch,
  url: string,
  init: RequestInit,
  timeoutMs: number,
): Promise<Response> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), timeoutMs);
  try {
    return await fetchImpl(url, { ...init, signal: controller.signal });
  } finally {
    clearTimeout(timer);
  }
}

/**
 * Probes the Morpheus / Hermes backend (`GET /api/health`, fallback `GET /api/status`).
 * Never throws; returns `{ online: false, error }` when unreachable.
 */
export async function probeMorpheusStatus(
  config: MorpheusConfig,
  fetchImpl: typeof fetch = fetch,
): Promise<MorpheusStatus> {
  let baseUrl = DEFAULT_MORPHEUS_BASE_URL;
  try {
    baseUrl = normalizeMorpheusBaseUrl(config.baseUrl);
  } catch (err) {
    return {
      online: false,
      baseUrl: config.baseUrl,
      profile: config.profile || DEFAULT_MORPHEUS_PROFILE,
      error: err instanceof Error ? err.message : String(err),
    };
  }

  const profile = config.profile.trim() || DEFAULT_MORPHEUS_PROFILE;
  const token = config.sessionToken?.trim() ?? "";
  const headers: Record<string, string> = {};
  if (token) {
    headers["X-Hermes-Session-Token"] = token;
  }

  try {
    let res = await fetchWithTimeout(
      fetchImpl,
      `${baseUrl}/api/health`,
      { method: "GET", headers },
      3500,
    );
    if (res.status === 404) {
      res = await fetchWithTimeout(
        fetchImpl,
        `${baseUrl}/api/status`,
        { method: "GET", headers },
        3500,
      );
    }

    if (res.status === 401 || res.status === 403) {
      return {
        online: true,
        baseUrl,
        profile,
        authRequired: true,
        hasToken: Boolean(token),
        error: "Cần Session Token hợp lệ để kết nối WebSocket",
      };
    }

    if (!res.ok) {
      return {
        online: false,
        baseUrl,
        profile,
        error: `HTTP ${res.status}`,
      };
    }

    const body = (await res.json().catch(() => null)) as Record<string, unknown> | null;
    const version =
      typeof body?.version === "string"
        ? body.version
        : typeof body?.app_version === "string"
          ? body.app_version
          : undefined;
    const authRequired = Boolean(body?.auth_required);

    return {
      online: true,
      baseUrl,
      profile,
      version,
      authRequired,
      hasToken: Boolean(token),
    };
  } catch (err) {
    return {
      online: false,
      baseUrl,
      profile,
      error: err instanceof Error ? err.message : "Không thể kết nối Morpheus",
    };
  }
}

/**
 * Resolves a Morpheus dashboard session token either from explicit config
 * or by inspecting the HTML shell served at `GET /`.
 */
export async function resolveMorpheusSessionToken(
  config: MorpheusConfig,
  fetchImpl: typeof fetch = fetch,
): Promise<string | null> {
  if (config.sessionToken?.trim()) {
    return config.sessionToken.trim();
  }
  try {
    const baseUrl = normalizeMorpheusBaseUrl(config.baseUrl);
    const res = await fetchWithTimeout(
      fetchImpl,
      `${baseUrl}/`,
      { method: "GET" },
      3000,
    );
    if (!res.ok) return null;
    const html = await res.text();
    return extractMorpheusSessionTokenFromHtml(html);
  } catch {
    return null;
  }
}

/**
 * Wraps the current Sublix project, live timeline readiness, and vault locks
 * into a concise context prompt for the live Morpheus Agent.
 */
export function buildMorpheusProjectPrompt(
  project: AgentVideoProject,
  vault: VaultItem[],
  userInstruction: string,
): string {
  const readiness = computeTimelineReadiness(project);
  const handoff = buildExternalAgentHandoffPrompt(project, vault, userInstruction);

  return [
    `[Sublix Xưởng AI × Morpheus Agent Core]`,
    `Trạng thái Live Timeline hiện tại: ${readiness.totalScenes} trường đoạn (${readiness.totalDurationSec}s) · Có ảnh: ${readiness.withAssetCount}/${readiness.totalScenes} · Lock NV: ${readiness.lockedChars}/${readiness.totalChars} · Lock BC: ${readiness.lockedSettings}/${readiness.totalSettings} · Đã duyệt: ${readiness.approvedCount}/${readiness.totalScenes}.`,
    `Hãy trả lời bằng tiếng Việt ngắn gọn đúng vai Đạo diễn sản xuất. Nếu cần tạo/sửa trực tiếp nhân vật, bối cảnh, style hoặc thêm trường đoạn vào Live Timeline của Sublix, hãy kèm đúng 1 khối \`\`\`json\`\`\` theo Schema ExternalAgentPatch trong ngữ cảnh bên dưới.`,
    ``,
    handoff,
  ].join("\n");
}

/**
 * Minimal JSON-RPC 2.0 WebSocket client speaking the Morpheus / Hermes
 * `tui_gateway` protocol (`/api/ws`, `session.create`, `prompt.submit`, `session.interrupt`).
 */
export class MorpheusGatewayClient {
  private ws: WebSocketLike | null = null;
  private reqCounter = 0;
  private readonly wsFactory: (url: string) => WebSocketLike;
  private readonly pending = new Map<
    string,
    {
      resolve: (value: unknown) => void;
      reject: (err: Error) => void;
      timer: ReturnType<typeof setTimeout>;
    }
  >();
  private readonly eventListeners = new Set<(ev: MorpheusGatewayEvent) => void>();
  private readonly closeListeners = new Set<(err: Error) => void>();

  constructor(options: MorpheusGatewayClientOptions = {}) {
    if (options.wsFactory) {
      this.wsFactory = options.wsFactory;
    } else {
      this.wsFactory = (url: string) => {
        if (typeof WebSocket === "undefined") {
          throw new Error("WebSocket is not available in this environment");
        }
        return new WebSocket(url) as unknown as WebSocketLike;
      };
    }
  }

  get isOpen(): boolean {
    return this.ws !== null && this.ws.readyState === 1;
  }

  onEvent(listener: (ev: MorpheusGatewayEvent) => void): () => void {
    this.eventListeners.add(listener);
    return () => {
      this.eventListeners.delete(listener);
    };
  }

  onClose(listener: (err: Error) => void): () => void {
    this.closeListeners.add(listener);
    return () => {
      this.closeListeners.delete(listener);
    };
  }

  async connect(wsUrl: string, timeoutMs = 10000): Promise<void> {
    if (this.isOpen) return;
    this.disconnect();

    await new Promise<void>((resolve, reject) => {
      let settled = false;
      const ws = this.wsFactory(wsUrl);
      this.ws = ws;

      const timer = setTimeout(() => {
        if (settled) return;
        settled = true;
        this.disconnect();
        reject(new Error(`Morpheus WebSocket connect timeout (${timeoutMs}ms)`));
      }, timeoutMs);

      ws.onopen = () => {
        if (settled) return;
        settled = true;
        clearTimeout(timer);
        resolve();
      };

      ws.onmessage = (msg) => {
        this.handleRawMessage(msg.data);
      };

      ws.onerror = () => {
        if (!settled) {
          settled = true;
          clearTimeout(timer);
          reject(new Error("Không thể mở kết nối WebSocket tới Morpheus Gateway"));
        }
      };

      ws.onclose = (ev) => {
        if (!settled) {
          settled = true;
          clearTimeout(timer);
          reject(
            new Error(
              `Morpheus WebSocket đóng kết nối (code ${ev?.code ?? "unknown"})`,
            ),
          );
        }
        this.flushPending(new Error("Morpheus WebSocket đã ngắt kết nối"));
        if (this.ws === ws) {
          this.ws = null;
        }
      };
    });
  }

  private handleRawMessage(rawData: unknown): void {
    if (typeof rawData !== "string") return;
    let frame: Record<string, unknown>;
    try {
      const parsed = JSON.parse(rawData);
      if (!isRecord(parsed)) return;
      frame = parsed;
    } catch {
      return;
    }

    if (
      frame.id !== undefined &&
      frame.id !== null &&
      this.pending.has(String(frame.id))
    ) {
      const entry = this.pending.get(String(frame.id))!;
      this.pending.delete(String(frame.id));
      clearTimeout(entry.timer);
      if (isRecord(frame.error)) {
        const msg =
          typeof frame.error.message === "string"
            ? frame.error.message
            : "Morpheus RPC error";
        entry.reject(new Error(msg));
      } else {
        entry.resolve(frame.result);
      }
      return;
    }

    if (frame.method === "event" && isRecord(frame.params)) {
      const evType = typeof frame.params.type === "string" ? frame.params.type : "";
      if (!evType) return;
      const ev: MorpheusGatewayEvent = {
        type: evType,
        session_id:
          typeof frame.params.session_id === "string"
            ? frame.params.session_id
            : undefined,
        profile:
          typeof frame.params.profile === "string" ? frame.params.profile : undefined,
        payload: isRecord(frame.params.payload) ? frame.params.payload : undefined,
      };
      for (const listener of this.eventListeners) {
        listener(ev);
      }
    }
  }

  private flushPending(err: Error): void {
    for (const [id, entry] of this.pending.entries()) {
      clearTimeout(entry.timer);
      entry.reject(err);
      this.pending.delete(id);
    }
    for (const listener of this.closeListeners) {
      listener(err);
    }
  }

  request<T = unknown>(
    method: string,
    params: Record<string, unknown> = {},
    timeoutMs = 30000,
  ): Promise<T> {
    if (!this.ws || this.ws.readyState !== 1) {
      return Promise.reject(new Error("Morpheus Gateway chưa kết nối"));
    }

    this.reqCounter += 1;
    const id = `sublix-${this.reqCounter}`;
    const payload = JSON.stringify({
      jsonrpc: "2.0",
      id,
      method,
      params,
    });

    return new Promise<T>((resolve, reject) => {
      const timer = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error(`Morpheus RPC timeout: ${method}`));
      }, timeoutMs);

      this.pending.set(id, {
        resolve: resolve as (val: unknown) => void,
        reject,
        timer,
      });

      try {
        this.ws!.send(payload);
      } catch (err) {
        clearTimeout(timer);
        this.pending.delete(id);
        reject(err instanceof Error ? err : new Error(String(err)));
      }
    });
  }

  async createSession(profile: string, title: string): Promise<string> {
    const res = await this.request<{ session_id?: string }>("session.create", {
      profile,
      title,
      source: "sublix",
    });
    if (!res || typeof res.session_id !== "string" || !res.session_id) {
      throw new Error("Morpheus không trả về session_id hợp lệ");
    }
    return res.session_id;
  }

  async submitPrompt(
    sessionId: string,
    profile: string,
    text: string,
    callbacks?: MorpheusStreamCallbacks,
  ): Promise<string> {
    return await new Promise<string>((resolve, reject) => {
      let accumulated = "";
      let finished = false;
      let started = false;
      let offEvent = () => {};
      let offClose = () => {};

      const cleanup = () => {
        offEvent();
        offClose();
      };

      offClose = this.onClose((err) => {
        if (finished) return;
        finished = true;
        cleanup();
        reject(err);
      });

      offEvent = this.onEvent((ev) => {
        if (finished) return;
        if (ev.session_id && ev.session_id !== sessionId) return;

        if (ev.type === "message.start") {
          if (!started) {
            started = true;
            callbacks?.onStart?.();
          }
          return;
        }

        if (ev.type === "message.delta") {
          const chunk = ev.payload?.text;
          if (typeof chunk === "string" && chunk.length > 0) {
            if (!started) {
              started = true;
              callbacks?.onStart?.();
            }
            accumulated += chunk;
            callbacks?.onDelta?.(chunk, accumulated);
          }
          return;
        }

        if (ev.type === "message.complete") {
          finished = true;
          cleanup();
          const finalText = ev.payload?.text;
          const failureReason = ev.payload?.failure_reason;
          if (typeof failureReason === "string" && failureReason.trim()) {
            reject(new Error(failureReason));
            return;
          }
          if (typeof finalText === "string" && finalText.length > 0) {
            resolve(finalText);
          } else {
            resolve(accumulated);
          }
        }
      });

      this.request(
        "prompt.submit",
        {
          session_id: sessionId,
          profile,
          text,
          surface: "sublix",
        },
        180_000,
      ).catch((err) => {
        if (finished) return;
        finished = true;
        cleanup();
        reject(err instanceof Error ? err : new Error(String(err)));
      });
    });
  }

  async interrupt(sessionId: string, profile: string): Promise<void> {
    if (!this.isOpen) return;
    try {
      await this.request(
        "session.interrupt",
        { session_id: sessionId, profile },
        5000,
      );
    } catch {
      // Best-effort interrupt.
    }
  }

  disconnect(): void {
    this.flushPending(new Error("Morpheus Gateway đã đóng"));
    if (this.ws) {
      const socket = this.ws;
      this.ws = null;
      socket.onopen = null;
      socket.onmessage = null;
      socket.onerror = null;
      socket.onclose = null;
      try {
        socket.close(1000, "sublix-disconnect");
      } catch {
        // Ignore close errors.
      }
    }
  }
}
