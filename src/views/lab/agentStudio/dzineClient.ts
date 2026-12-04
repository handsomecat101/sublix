//! HTTP client for local Dzine Automation v2.0 Studio API (127.0.0.1:8888).
//! Enforces strict timeouts, explicit dryRun defaults, maxCredits caps, and no auto-retry.

import type { AspectRatioId } from "./types.ts";

export const DZINE_BASE_URL = "http://127.0.0.1:8888";

export interface DzineStatus {
  online: boolean;
  loggedIn: boolean;
  creditsBalance: number | null;
  creditsText: string;
  activeJobs: number;
  error?: string;
}

export interface DzineJobRequest {
  prompt: string;
  modelName: string;
  aspectRatio: AspectRatioId;
  resolution: "1K" | "2K";
  preset?: string;
  referenceImage?: string;
  outputPath?: string;
  dryRun: boolean;
  maxCredits: number;
}

export interface DzineJobStatus {
  id: string;
  state:
    | "queued"
    | "submitting"
    | "generating"
    | "done"
    | "failed"
    | "timeout"
    | "cancelled";
  outputFile?: string;
  outputPath?: string;
  outputUrl?: string;
  canvasUrl?: string;
  error?: string;
  creditsEstimated?: number;
}

const TERMINAL_STATES = new Set<DzineJobStatus["state"]>([
  "done",
  "failed",
  "timeout",
  "cancelled",
]);

function normalizeBaseUrl(baseUrl?: string): string {
  const raw = (baseUrl ?? DZINE_BASE_URL).trim();
  return raw.replace(/\/+$/, "");
}

function isRecord(val: unknown): val is Record<string, unknown> {
  return typeof val === "object" && val !== null && !Array.isArray(val);
}

function asString(val: unknown): string | undefined {
  return typeof val === "string" && val.length > 0 ? val : undefined;
}

function asNumber(val: unknown): number | null {
  return typeof val === "number" && Number.isFinite(val) ? val : null;
}

async function fetchJsonWithTimeout(
  url: string,
  init: RequestInit,
  timeoutMs: number,
  externalSignal?: AbortSignal,
): Promise<{ ok: boolean; status: number; data: unknown; error?: string }> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), timeoutMs);

  const onExternalAbort = () => controller.abort();
  if (externalSignal) {
    if (externalSignal.aborted) {
      clearTimeout(timer);
      return { ok: false, status: 0, data: null, error: "Aborted" };
    }
    externalSignal.addEventListener("abort", onExternalAbort, { once: true });
  }

  try {
    const res = await fetch(url, { ...init, signal: controller.signal });
    const data = await res.json().catch(() => null);
    return { ok: res.ok, status: res.status, data };
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err);
    return { ok: false, status: 0, data: null, error: msg };
  } finally {
    clearTimeout(timer);
    if (externalSignal) {
      externalSignal.removeEventListener("abort", onExternalAbort);
    }
  }
}

/**
 * Checks local Dzine Automation server health, Chrome session login, and credit balance.
 * Never throws when server is offline (2500ms AbortController timeout).
 */
export async function checkDzineStatus(
  baseUrl = DZINE_BASE_URL,
): Promise<DzineStatus> {
  const root = normalizeBaseUrl(baseUrl);
  const res = await fetchJsonWithTimeout(`${root}/api/state`, { method: "GET" }, 2500);

  if (!res.ok || !isRecord(res.data)) {
    return {
      online: false,
      loggedIn: false,
      creditsBalance: null,
      creditsText: "Offline",
      activeJobs: 0,
      error: res.error || (res.status > 0 ? `HTTP ${res.status}` : "Không kết nối được Dzine 127.0.0.1:8888"),
    };
  }

  const session = isRecord(res.data.session) ? res.data.session : null;
  const loginObj = session && isRecord(session.login) ? session.login : null;
  const loggedIn = Boolean(
    (loginObj && (loginObj.loggedIn === true || loginObj.state === "logged_in")) ||
      (session && session.loggedIn === true),
  );

  const creditsObj = isRecord(res.data.credits) ? res.data.credits : null;
  let creditsBalance = creditsObj ? asNumber(creditsObj.balance) : null;
  let creditsText =
    (creditsObj ? asString(creditsObj.balanceText) : undefined) ??
    (creditsBalance !== null ? creditsBalance.toLocaleString("en-US") : "Chưa đọc");

  if (loggedIn && creditsBalance === null) {
    const credRes = await fetchJsonWithTimeout(
      `${root}/api/dzine/credits`,
      { method: "GET" },
      2500,
    );
    if (credRes.ok && isRecord(credRes.data)) {
      const inner = isRecord(credRes.data.credits) ? credRes.data.credits : credRes.data;
      const b = asNumber(inner.balance);
      if (b !== null) {
        creditsBalance = b;
        creditsText = asString(inner.balanceText) ?? b.toLocaleString("en-US");
      }
    }
  }

  const queue = isRecord(res.data.queue) ? res.data.queue : null;
  const running = queue ? asNumber(queue.running) ?? 0 : 0;
  const queued = queue ? asNumber(queue.queued) ?? 0 : 0;
  const activeJobs = Math.max(0, running + queued);

  return {
    online: true,
    loggedIn,
    creditsBalance,
    creditsText,
    activeJobs,
  };
}

/**
 * Enqueues a Dzine image generation job via POST /api/dzine/jobs,
 * enforcing maxCredits and explicit dryRun flag.
 */
export async function submitDzineJob(
  req: DzineJobRequest,
  baseUrl = DZINE_BASE_URL,
): Promise<{ ok: boolean; jobId?: string; error?: string }> {
  if (!req.prompt.trim()) {
    return { ok: false, error: "Prompt không được để trống" };
  }
  if (!Number.isFinite(req.maxCredits) || req.maxCredits < 0) {
    return { ok: false, error: "maxCredits phải là số không âm" };
  }

  const root = normalizeBaseUrl(baseUrl);
  const dryRun = req.dryRun === false ? false : true;

  const payload: Record<string, unknown> = {
    prompt: req.prompt,
    modelName: req.modelName,
    aspectRatio: req.aspectRatio,
    resolution: req.resolution,
    dryRun,
    maxCredits: req.maxCredits,
  };

  if (req.preset?.trim()) payload.preset = req.preset.trim();
  if (req.referenceImage?.trim()) {
    payload.referenceImage = req.referenceImage.trim();
    payload.inputImage = req.referenceImage.trim();
  }
  if (req.outputPath?.trim()) payload.outputPath = req.outputPath.trim();

  const res = await fetchJsonWithTimeout(
    `${root}/api/dzine/jobs`,
    {
      method: "POST",
      headers: { "Content-Type": "application/json; charset=utf-8" },
      body: JSON.stringify(payload),
    },
    10_000,
  );

  if (!res.ok || !isRecord(res.data)) {
    const errMsg =
      isRecord(res.data) && typeof res.data.error === "string"
        ? res.data.error
        : res.error || `HTTP ${res.status}`;
    return { ok: false, error: errMsg };
  }

  const jobId =
    asString(res.data.jobId) ??
    (isRecord(res.data.job) ? asString(res.data.job.id) : undefined);

  if (!jobId) {
    return { ok: false, error: "Dzine API không trả về jobId" };
  }

  return { ok: true, jobId };
}

function normalizeJobState(raw: unknown): DzineJobStatus["state"] {
  switch (raw) {
    case "queued":
    case "submitting":
    case "generating":
    case "done":
    case "failed":
    case "timeout":
    case "cancelled":
      return raw;
    default:
      return "failed";
  }
}

/**
 * Fetches status for a single Dzine job and resolves `outputUrl` when `outputFile` is present.
 */
export async function getDzineJob(
  jobId: string,
  baseUrl = DZINE_BASE_URL,
): Promise<DzineJobStatus> {
  const root = normalizeBaseUrl(baseUrl);
  const res = await fetchJsonWithTimeout(
    `${root}/api/dzine/jobs/${encodeURIComponent(jobId)}`,
    { method: "GET" },
    5000,
  );

  if (!res.ok || !isRecord(res.data)) {
    const errMsg =
      isRecord(res.data) && typeof res.data.error === "string"
        ? res.data.error
        : res.error || `HTTP ${res.status}`;
    return {
      id: jobId,
      state: "failed",
      error: errMsg,
    };
  }

  const rawJob = isRecord(res.data.job) ? res.data.job : res.data;
  const outputFile = asString(rawJob.outputFile);
  const outputPath = asString(rawJob.outputPath);
  const canvasUrl = asString(rawJob.canvasUrl);
  const error = asString(rawJob.error);
  const creditsEstimated = asNumber(rawJob.creditsEstimated) ?? undefined;
  const outputUrl = outputFile
    ? `${root}/output/${encodeURIComponent(outputFile)}`
    : undefined;

  return {
    id: asString(rawJob.id) ?? jobId,
    state: normalizeJobState(rawJob.state),
    ...(outputFile ? { outputFile } : {}),
    ...(outputPath ? { outputPath } : {}),
    ...(outputUrl ? { outputUrl } : {}),
    ...(canvasUrl ? { canvasUrl } : {}),
    ...(error ? { error } : {}),
    ...(creditsEstimated !== undefined ? { creditsEstimated } : {}),
  };
}

function sleep(ms: number, signal?: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    if (signal?.aborted) {
      resolve();
      return;
    }
    const timer = setTimeout(() => {
      if (signal) signal.removeEventListener("abort", onAbort);
      resolve();
    }, ms);
    const onAbort = () => {
      clearTimeout(timer);
      resolve();
    };
    if (signal) signal.addEventListener("abort", onAbort, { once: true });
  });
}

/**
 * Polls a Dzine job until terminal state (`done | failed | timeout | cancelled`).
 * Never auto-retries failed or timed-out jobs.
 */
export async function waitForDzineJob(
  jobId: string,
  opts?: {
    baseUrl?: string;
    intervalMs?: number;
    timeoutMs?: number;
    onPoll?: (status: DzineJobStatus) => void;
    signal?: AbortSignal;
  },
): Promise<DzineJobStatus> {
  const intervalMs = Math.max(250, opts?.intervalMs ?? 2000);
  const timeoutMs = Math.max(1000, opts?.timeoutMs ?? 240_000);
  const deadline = Date.now() + timeoutMs;

  while (true) {
    if (opts?.signal?.aborted) {
      return { id: jobId, state: "cancelled", error: "Đã hủy theo dõi job" };
    }

    const status = await getDzineJob(jobId, opts?.baseUrl);
    opts?.onPoll?.(status);

    if (TERMINAL_STATES.has(status.state)) {
      return status;
    }

    if (Date.now() >= deadline) {
      return {
        ...status,
        state: "timeout",
        error: "Hết thời gian chờ kết quả Dzine (không tự gửi lại)",
      };
    }

    await sleep(intervalMs, opts?.signal);
  }
}
