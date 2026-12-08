#!/usr/bin/env python3
"""Đo bench dịch: tuần tự (cũ) vs song song ≤4 lô (mới) — TSK-TTS-FAST phần C.

Chạy NGOÀI app qua MiniMax Cloud API với cấu hình trong sublix-config.json.
Dùng: python scripts/bench_translate_batch.py [--srt <path>] [--chunk-size 15]
"""

from __future__ import annotations

import argparse
import concurrent.futures
import json
import os
import re
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
DEFAULT_SRT = REPO / ".cache" / "test_90s.original.srt"
CONFIG_FILE = Path(os.environ.get("APPDATA", "")) / "com.sublix.desktop" / "sublix-config.json"


def load_config() -> dict:
    if CONFIG_FILE.exists():
        try:
            return json.loads(CONFIG_FILE.read_text(encoding="utf-8"))
        except Exception as e:
            print(f"WARN: Khong doc duoc sublix-config.json: {e}", file=sys.stderr)
    return {}


def read_srt_lines(path: Path) -> list[str]:
    raw = path.read_text(encoding="utf-8-sig")
    out: list[str] = []
    cur: list[str] = []
    for line in raw.splitlines():
        t = line.strip()
        if not t:
            if cur:
                out.append(" ".join(cur))
                cur = []
            continue
        if t.isdigit() or "-->" in t:
            continue
        cur.append(t)
    if cur:
        out.append(" ".join(cur))
    return [re.sub(r"\s+", " ", s).strip() for s in out if s.strip()]


def call_minimax_chunk(
    items: list[str],
    api_key: str,
    model: str = "MiniMax-M3.1-Flash",
    timeout: int = 60,
) -> tuple[float, list[str]]:
    """Gọi MiniMax API cho 1 chunk items (giống translate_batch_via_minimax trong Rust)."""
    if not items:
        return 0.0, []

    user_prompt = (
        "Translate the following English dialogue lines into natural, punchy, "
        "conversational spoken Vietnamese for a theatrical movie dubbing script.\n"
        "IMPORTANT: Output ONLY the translated lines with their index tags [1], [2], etc. "
        "No introductory remarks, no quotes, no explanations.\n\n"
        "Lines to translate:\n"
    )
    for idx, line in enumerate(items):
        user_prompt += f"[{idx + 1}] {line}\n"

    system_prompt = (
        "You are an expert movie scriptwriter and dialogue translator.\n"
        "RULE 1: Output MUST be natural, punchy, spoken Vietnamese (like in theatrical movie dubs).\n"
        "RULE 2: Output EXACTLY one line per dialogue with its tag [1], [2] matching the input numbers.\n"
        "RULE 3: Match the emotional tone and natural speech rhythm of each scene."
    )

    body = {
        "model": model,
        "messages": [
            {"role": "system", "content": system_prompt},
            {"role": "user", "content": user_prompt},
        ],
        "temperature": 0.2,
        "reasoning_split": True,
    }
    data = json.dumps(body).encode("utf-8")
    req = urllib.request.Request(
        "https://api.minimax.io/v1/chat/completions",
        data=data,
        method="POST",
        headers={
            "Authorization": f"Bearer {api_key.strip()}",
            "Content-Type": "application/json",
        },
    )

    t0 = time.perf_counter()
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        raw = resp.read().decode("utf-8")
        elapsed = time.perf_counter() - t0
        j = json.loads(raw)
        content = j.get("choices", [{}])[0].get("message", {}).get("content", "")

    # Parse tagged results
    results: list[str] = ["" for _ in items]
    for line in content.splitlines():
        line = line.strip()
        for idx in range(len(items)):
            tag = f"[{idx + 1}]"
            if line.startswith(tag):
                results[idx] = line[len(tag):].strip().lstrip(":- ")
                break

    return elapsed, results


def run_sequential(chunks: list[list[str]], api_key: str, model: str) -> dict:
    t0 = time.perf_counter()
    chunk_times = []
    all_translated = []
    for i, c in enumerate(chunks):
        dt, trans = call_minimax_chunk(c, api_key, model)
        chunk_times.append({"chunk": i, "size": len(c), "sec": round(dt, 3)})
        all_translated.extend(trans)
    total = time.perf_counter() - t0
    n = sum(len(c) for c in chunks)
    return {
        "mode": "sequential",
        "chunks": len(chunks),
        "total_sec": round(total, 3),
        "sec_per_sentence": round(total / max(n, 1), 3),
        "chunk_times": chunk_times,
        "ok_count": sum(1 for t in all_translated if t.strip()),
    }


def run_parallel(chunks: list[list[str]], api_key: str, model: str, max_workers: int = 4) -> dict:
    t0 = time.perf_counter()
    chunk_times = [None] * len(chunks)
    all_translated = [None] * len(chunks)

    def worker(idx: int, c: list[str]):
        dt, trans = call_minimax_chunk(c, api_key, model)
        return idx, dt, trans

    workers = min(len(chunks), max_workers)
    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        futures = [pool.submit(worker, i, c) for i, c in enumerate(chunks)]
        for f in concurrent.futures.as_completed(futures):
            i, dt, trans = f.result()
            chunk_times[i] = {"chunk": i, "size": len(chunks[i]), "sec": round(dt, 3)}
            all_translated[i] = trans

    total = time.perf_counter() - t0
    flat_trans = [t for group in all_translated if group for t in group]
    n = sum(len(c) for c in chunks)
    return {
        "mode": "parallel",
        "chunks": len(chunks),
        "max_workers": workers,
        "total_sec": round(total, 3),
        "sec_per_sentence": round(total / max(n, 1), 3),
        "chunk_times": chunk_times,
        "ok_count": sum(1 for t in flat_trans if t.strip()),
    }


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--srt", default=str(DEFAULT_SRT))
    ap.add_argument("--chunk-size", type=int, default=15)
    ap.add_argument("--api-key", default="")
    ap.add_argument("--model", default="")
    args = ap.parse_args()

    cfg = load_config()
    api_key = args.api_key or cfg.get("minimax_api_key", "")
    model = args.model or cfg.get("minimax_model", "MiniMax-M3.1-Flash")

    if not api_key:
        print(json.dumps({"error": "Khong co MiniMax API Key"}))
        return 2

    srt = Path(args.srt)
    if not srt.exists():
        print(json.dumps({"error": f"Khong tim thay srt: {srt}"}))
        return 2

    lines = read_srt_lines(srt)
    if not lines:
        print(json.dumps({"error": "SRT rong"}))
        return 2

    # Chia chunks
    cs = args.chunk_size
    chunks = [lines[i:i + cs] for i in range(0, len(lines), cs)]

    print(f"=== Bắt đầu bench dịch MiniMax ({len(lines)} câu, {len(chunks)} chunks, model {model}) ===")
    seq = run_sequential(chunks, api_key, model)
    print(f"1. Tuần tự: {seq['total_sec']}s ({seq['sec_per_sentence']}s/câu, {seq['ok_count']}/{len(lines)} câu dịch thành công)")

    # Đợi 1 chút tránh rate limit
    time.sleep(1.0)

    par = run_parallel(chunks, api_key, model, max_workers=4)
    print(f"2. Song song (≤4 luồng): {par['total_sec']}s ({par['sec_per_sentence']}s/câu, {par['ok_count']}/{len(lines)} câu dịch thành công)")

    speedup = round(seq["total_sec"] / max(par["total_sec"], 0.001), 2)
    print(f"==> Tốc độ tăng: {speedup}x")

    result = {
        "srt": str(srt),
        "n_sentences": len(lines),
        "chunk_size": cs,
        "n_chunks": len(chunks),
        "model": model,
        "sequential": seq,
        "parallel": par,
        "speedup_x": speedup,
    }
    print(json.dumps(result, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
