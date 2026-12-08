// TSK-DL-CAPTURE: danh sách video bắt được từ cửa sổ trình duyệt của Sublix.
// Chỉ hiển thị; việc tải do DownloaderView xếp vào hàng đợi có sẵn.
import { useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { sublix, type CaptureCandidate } from "../lib/tauri";

const KIND_LABEL: Record<CaptureCandidate["kind"], string> = {
  hls: "HLS",
  dash: "DASH",
  file: "File",
};

function formatBytes(kind: CaptureCandidate["kind"], size?: number | null): string {
  if (kind !== "file") return "luồng video";
  if (!size) return "chưa rõ dung lượng";
  const mb = size / (1024 * 1024);
  return mb >= 1024 ? `${(mb / 1024).toFixed(1)} GB` : `${mb.toFixed(1)} MB`;
}

function hostOf(url: string): string {
  try {
    return new URL(url).host;
  } catch {
    return url;
  }
}

/**
 * Manifest trước, trong cùng loại thì file lớn trước. Sắp xếp ổn định nên manifest
 * giữ thứ tự bắt được: danh sách tổng (đủ mọi chất lượng) luôn được tải trước tiên.
 */
export function sortCandidates(list: CaptureCandidate[]): CaptureCandidate[] {
  const rank = (c: CaptureCandidate) => (c.kind === "file" ? 1 : 0);
  return [...list].sort((a, b) => rank(a) - rank(b) || (b.size ?? 0) - (a.size ?? 0));
}

interface CapturePanelProps {
  /** Tăng lên mỗi khi mở trang mới để xoá danh sách cũ. */
  session: number;
  onDownload: (candidate: CaptureCandidate) => void | Promise<void>;
  onClose: () => void;
}

export function CapturePanel({ session, onDownload, onClose }: CapturePanelProps) {
  const [found, setFound] = useState<CaptureCandidate[]>([]);
  const [windowOpen, setWindowOpen] = useState(true);

  useEffect(() => {
    let active = true;
    setFound([]);
    setWindowOpen(true);
    const merge = (candidate: CaptureCandidate) =>
      setFound((prev) =>
        prev.some((c) => c.id === candidate.id)
          ? prev.map((c) => (c.id === candidate.id ? candidate : c))
          : [...prev, candidate],
      );
    const pFound = listen<CaptureCandidate>("capture:found", (e) => merge(e.payload));
    const pClosed = listen("capture:closed", () => setWindowOpen(false));
    // Sự kiện có thể tới trước khi listener gắn xong: lấy lại danh sách từ backend.
    sublix.captureCandidates().then((list) => {
      if (active) list.forEach(merge);
    });
    return () => {
      active = false;
      pFound.then((un) => un());
      pClosed.then((un) => un());
    };
  }, [session]);

  const sorted = useMemo(() => sortCandidates(found), [found]);

  return (
    <div className="capture-panel" aria-live="polite">
      <div className="capture-head">
        <strong>🌐 Bắt video từ trang</strong>
        <span className="capture-status">
          {windowOpen
            ? "Hãy bấm phát video trong cửa sổ vừa mở, link sẽ hiện ở đây."
            : "Cửa sổ đã đóng. Link bắt được vẫn tải được cho tới khi hết hạn."}
        </span>
        <button type="button" className="capture-close" onClick={onClose}>
          Đóng
        </button>
      </div>
      {sorted.length === 0 ? (
        <div className="capture-empty">
          Chưa thấy video. Nếu đã phát mà vẫn trống, trang này có thể dùng DRM hoặc chưa tải được trong cửa sổ.
        </div>
      ) : (
        <ul className="capture-list">
          {sorted.map((c) => (
            <li key={c.id} className="capture-item">
              <span className={`capture-kind capture-kind-${c.kind}`}>{KIND_LABEL[c.kind]}</span>
              <span className="capture-info">
                <span className="capture-title">{c.page_title || hostOf(c.page_url)}</span>
                <span className="capture-meta">
                  {hostOf(c.url)} · {formatBytes(c.kind, c.size)}
                </span>
              </span>
              <button type="button" className="capture-get" onClick={() => void onDownload(c)}>
                ⬇ Tải
              </button>
            </li>
          ))}
        </ul>
      )}
      <div className="capture-note">Chỉ tải nội dung bạn có quyền sử dụng. Video có DRM không tải được.</div>
    </div>
  );
}
