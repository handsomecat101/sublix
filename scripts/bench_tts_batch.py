#!/usr/bin/env python3
"""Đo baseline TTS Kokoro: per-line (cũ) vs batch (mới) — TSK-TTS-FAST.

Chạy NGOÀI app (sidecar Python trực tiếp), KHÔNG kill/đụng tiến trình nào.
Dùng: python scripts/bench_tts_batch.py --srt <file.srt> --count 30 --voice hung_thinh
Kết quả: JSON ra stdout + bảng giây/câu.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
SCRIPT = REPO / "src-tauri" / "scripts" / "kokoro_vi_tts.py"
MODEL_DIR = REPO / "src-tauri" / "models" / "voice" / "kokoro-vi"


def read_srt_lines(path: Path) -> list[str]:
    """Đọc .srt → danh sách text (bỏ chỉ số + timestamp, gộp dòng của 1 cue)."""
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


def run_per_line(python: str, lines: list[str], voice: str, out_dir: Path) -> dict:
    """Đường CŨ: mỗi câu 1 tiến trình Python (nạp model 325 MB mỗi lần)."""
    per = []
    t0 = time.perf_counter()
    for i, text in enumerate(lines):
        out = out_dir / f"per_{i:03d}.wav"
        t1 = time.perf_counter()
        proc = subprocess.run(
            [python, str(SCRIPT), "--text", text, "--voice", voice,
             "--out", str(out), "--model-dir", str(MODEL_DIR), "--device", "cpu"],
            capture_output=True, text=True, encoding="utf-8", errors="replace",
        )
        dt = time.perf_counter() - t1
        per.append({"i": i, "sec": round(dt, 3), "ok": proc.returncode == 0 and out.exists()})
    total = time.perf_counter() - t0
    return {"mode": "per_line", "total_sec": round(total, 2),
            "per_sentence_sec": per,
            "sec_per_sentence": round(total / max(len(lines), 1), 3)}


def run_batch(python: str, lines: list[str], voice: str, out_dir: Path) -> dict:
    """ĐườNG MỚI: 1 tiến trình Python cho cả lô (nạp model 1 lần)."""
    manifest = out_dir / "manifest.json"
    items = [{"text": t, "voice": voice, "out": str(out_dir / f"batch_{i:03d}.wav")}
             for i, t in enumerate(lines)]
    manifest.write_text(json.dumps(items, ensure_ascii=False), encoding="utf-8")
    t0 = time.perf_counter()
    proc = subprocess.run(
        [python, str(SCRIPT), "--batch", str(manifest),
         "--model-dir", str(MODEL_DIR), "--device", "cpu",
         "--speed", "1.0", "--crossfade-ms", "50"],
        capture_output=True, text=True, encoding="utf-8", errors="replace",
    )
    total = time.perf_counter() - t0
    ok = sum(1 for i in range(len(lines)) if (out_dir / f"batch_{i:03d}.wav").exists())
    return {"mode": "batch", "total_sec": round(total, 2), "ok_items": ok,
            "n_items": len(lines), "returncode": proc.returncode,
            "stderr_tail": proc.stderr[-800:] if proc.returncode != 0 else "",
            "sec_per_sentence": round(total / max(len(lines), 1), 3)}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--srt", default=str(REPO / ".cache" / "test_90s.vi.srt"))
    ap.add_argument("--count", type=int, default=30)
    ap.add_argument("--voice", default="hung_thinh")
    ap.add_argument("--python", default=sys.executable)
    ap.add_argument("--out", default="")
    ap.add_argument("--skip-per-line", action="store_true")
    args = ap.parse_args()

    srt = Path(args.srt)
    if not srt.exists():
        print(json.dumps({"error": f"khong tim thay srt: {srt}"}))
        return 2
    lines = read_srt_lines(srt)[: args.count]
    if not lines:
        print(json.dumps({"error": "srt rong"}))
        return 2

    out_dir = Path(args.out) if args.out else Path(tempfile.mkdtemp(prefix="sublix_tts_bench_"))
    out_dir.mkdir(parents=True, exist_ok=True)

    result: dict = {
        "srt": str(srt), "n": len(lines), "voice": args.voice,
        "python": args.python, "out_dir": str(out_dir),
    }
    if not args.skip_per_line:
        result["per_line"] = run_per_line(args.python, lines, args.voice, out_dir)
    result["batch"] = run_batch(args.python, lines, args.voice, out_dir)

    if "per_line" in result:
        pl = result["per_line"]["sec_per_sentence"]
        bt = result["batch"]["sec_per_sentence"]
        result["speedup_x"] = round(pl / bt, 2) if bt else 0
        result["speedup_note"] = "per_line_sec / batch_sec"
    print(json.dumps(result, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
