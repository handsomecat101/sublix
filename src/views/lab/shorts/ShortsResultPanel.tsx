import React from "react";
import type { ShortsSetup, ShortsSuggestion } from "../../../lib/lab/shortsModel";
import { formatWindow, makeOutputName } from "../../../lib/lab/shortsModel";

export interface ShortsBuildResult {
  manifestPath: string;
  clips: number;
}

interface ShortsResultPanelProps {
  result: ShortsBuildResult;
  setup: ShortsSetup;
  suggestions: ShortsSuggestion[];
  selectedKeys: Set<string>;
  error?: string | null;
  onOpenFolder: () => void;
  onRebuild: () => void;
  onNew: () => void;
}

export const ShortsResultPanel: React.FC<ShortsResultPanelProps> = ({
  result,
  setup,
  suggestions,
  selectedKeys,
  error,
  onOpenFolder,
  onRebuild,
  onNew,
}) => {
  const selected = suggestions.filter((window) => selectedKeys.has(window.key));
  const folder = setup.outputDir.replace(/[\\/]+$/, "");

  return (
    <div className="shorts-panel">
      <div className="shorts-result-hero">
        <div className="shorts-result-icon">✓</div>
        <div>
          <h2 className="shorts-title">Đã dựng xong {result.clips} clip</h2>
          <p className="shorts-sub">
            1080×1920 · 30 fps · phụ đề burn · hook 3 giây
          </p>
        </div>
      </div>

      <div className="shorts-result-list">
        {selected.map((window, index) => {
          const name = makeOutputName(index, window.start, window.end);
          return (
            <div key={window.key} className="shorts-result-row">
              <span className="shorts-result-number">{index + 1}</span>
              <div className="shorts-result-main">
                <strong>{name}</strong>
                <span>{formatWindow(window)} · {Math.round(window.end - window.start)} giây</span>
              </div>
              <code className="shorts-result-path">{folder}</code>
            </div>
          );
        })}
      </div>

      {error && (
        <div className="shorts-alert" role="alert">
          <strong>Lưu ý</strong>
          <span>{error}</span>
        </div>
      )}

      <div className="shorts-note">
        <span>Manifest: <code>{result.manifestPath}</code></span>
        <span>QA từng clip (lỗi/cảnh báo) nằm trong <code>manifest.json</code> — mở thư mục để xem.</span>
      </div>

      <div className="shorts-panel-footer">
        <button type="button" className="lab-btn-secondary" onClick={onNew}>
          ＋ Video khác
        </button>
        <div className="shorts-head-actions">
          <button type="button" className="lab-btn-secondary" onClick={onRebuild}>
            ↻ Dựng lại
          </button>
          <button type="button" className="lab-btn-primary" onClick={onOpenFolder}>
            📁 Mở thư mục
          </button>
        </div>
      </div>
    </div>
  );
};
