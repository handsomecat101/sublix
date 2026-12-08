import React from "react";
import type { ShortsProgressEvent } from "../../../lib/tauri";
import { shortsStageLabel } from "../../../lib/lab/shortsModel";

interface ShortsProgressPanelProps {
  progress: ShortsProgressEvent | null;
  clips: number;
  cancelling: boolean;
  onCancel: () => void;
}

export const ShortsProgressPanel: React.FC<ShortsProgressPanelProps> = ({
  progress,
  clips,
  cancelling,
  onCancel,
}) => {
  const percent = Math.max(0, Math.min(100, progress?.percent ?? 0));
  const message = progress?.message || "Đang chuẩn bị render…";

  return (
    <div className="shorts-panel shorts-progress-panel">
      <div className="shorts-progress-icon">◐</div>
      <h2 className="shorts-title">Đang dựng {clips} clip dọc</h2>
      <p className="shorts-sub">
        {shortsStageLabel(progress?.stage ?? "")} · có thể rời tab, app báo khi xong.
      </p>

      <div className="shorts-progress-bar" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={percent}>
        <div className="shorts-progress-fill" style={{ width: `${percent}%` }} />
      </div>
      <div className="shorts-progress-meta">
        <span>{message}</span>
        <strong>{percent}%</strong>
      </div>

      <div className="shorts-panel-footer">
        <span className="shorts-hint">Huỷ sẽ dừng ffmpeg của lượt này; clip đã xong được giữ lại.</span>
        <button
          type="button"
          className="lab-btn-secondary shorts-danger"
          onClick={onCancel}
          disabled={cancelling}
        >
          {cancelling ? "Đang huỷ…" : "■ Huỷ render"}
        </button>
      </div>
    </div>
  );
};
