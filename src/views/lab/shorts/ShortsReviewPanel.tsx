import React from "react";
import type { ShortsSetup, ShortsSuggestion } from "../../../lib/lab/shortsModel";
import { formatWindow } from "../../../lib/lab/shortsModel";
import { ShortsOptions } from "./ShortsOptions";

interface ShortsReviewPanelProps {
  setup: ShortsSetup;
  suggestions: ShortsSuggestion[];
  selectedKeys: Set<string>;
  notes: string[];
  error: string | null;
  onChange: (patch: Partial<ShortsSetup>) => void;
  onToggle: (key: string) => void;
  onSelectAll: () => void;
  onClear: () => void;
  onBack: () => void;
  onBuild: () => void;
}

export const ShortsReviewPanel: React.FC<ShortsReviewPanelProps> = ({
  setup,
  suggestions,
  selectedKeys,
  notes,
  error,
  onChange,
  onToggle,
  onSelectAll,
  onClear,
  onBack,
  onBuild,
}) => {
  const selectedCount = suggestions.filter((window) => selectedKeys.has(window.key)).length;

  return (
    <div className="shorts-panel">
      <div className="shorts-panel-head">
        <div>
          <h2 className="shorts-title">Chọn clip để dựng</h2>
          <p className="shorts-sub">
            {suggestions.length} cửa sổ gợi ý · đã chọn {selectedCount} · mỗi clip {setup.profileSec} giây.
          </p>
        </div>
        <div className="shorts-head-actions">
          <button type="button" className="lab-btn-secondary" onClick={onSelectAll}>
            Chọn tất cả
          </button>
          <button type="button" className="lab-btn-secondary" onClick={onClear}>
            Bỏ chọn
          </button>
        </div>
      </div>

      <ShortsOptions setup={setup} onChange={onChange} />

      <div className="shorts-clip-list" role="list">
        {suggestions.map((window, index) => {
          const checked = selectedKeys.has(window.key);
          return (
            <label key={window.key} className={`shorts-clip-row${checked ? " selected" : ""}`} role="listitem">
              <input
                type="checkbox"
                checked={checked}
                onChange={() => onToggle(window.key)}
                aria-label={`Chọn clip ${index + 1} ${formatWindow(window)}`}
              />
              <span className="shorts-clip-index">{index + 1}</span>
              <span className="shorts-clip-main">
                <strong>{formatWindow(window)}</strong>
                <span className="shorts-clip-duration">{Math.round(window.end - window.start)} giây</span>
                <span className="shorts-clip-reasons">{window.reasons.join(" · ")}</span>
              </span>
              <span className="shorts-score" title="Điểm gợi ý 0–100">
                {Math.round(window.score * 100)}
              </span>
            </label>
          );
        })}
      </div>

      {notes.length > 0 && (
        <div className="shorts-note">
          {notes.map((note) => <span key={note}>{note}</span>)}
        </div>
      )}

      {error && (
        <div className="shorts-alert" role="alert">
          <strong>Chưa dựng được</strong>
          <span>{error}</span>
        </div>
      )}

      <div className="shorts-panel-footer">
        <button type="button" className="lab-btn-secondary" onClick={onBack}>
          ‹ Đổi video
        </button>
        <button type="button" className="lab-btn-primary" onClick={onBuild} disabled={selectedCount === 0}>
          Dựng {selectedCount} clip ›
        </button>
      </div>
    </div>
  );
};
