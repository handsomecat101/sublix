import React from "react";
import type { AnalyzeStageProgress } from "../labApi";
import { AnalyzeProgress } from "../recap/AnalyzeProgress";
import type { ShortsSetup } from "../../../lib/lab/shortsModel";
import { ShortsOptions } from "./ShortsOptions";

interface ShortsSourcePanelProps {
  setup: ShortsSetup;
  onChange: (patch: Partial<ShortsSetup>) => void;
  onPickSource: () => void;
  onAnalyze: () => void;
  isAnalyzing: boolean;
  progress?: AnalyzeStageProgress;
  onCancelAnalyze: () => void;
  error: string | null;
}

export const ShortsSourcePanel: React.FC<ShortsSourcePanelProps> = ({
  setup,
  onChange,
  onPickSource,
  onAnalyze,
  isAnalyzing,
  progress,
  onCancelAnalyze,
  error,
}) => {
  if (isAnalyzing) {
    return (
      <div className="shorts-panel">
        <AnalyzeProgress progress={progress} onCancel={onCancelAnalyze} />
      </div>
    );
  }

  const fileName = setup.sourcePath.split(/[\\/]/).filter(Boolean).pop() ?? "";

  return (
    <div className="shorts-panel">
      <div className="shorts-panel-head">
        <div>
          <h2 className="shorts-title">Chọn video dài</h2>
          <p className="shorts-sub">
            Một file MP4/MKV 5–180 phút. App phân tích trên máy rồi gợi ý các cửa sổ đắt giá.
          </p>
        </div>
      </div>

      <div className={`shorts-source-card${fileName ? " has-file" : ""}`}>
        <div className="shorts-source-icon">🎞</div>
        <div className="shorts-source-info">
          <strong>{fileName || "Chưa chọn video"}</strong>
          <span>{setup.sourcePath || "Chọn file để bắt đầu phân tích."}</span>
        </div>
        <button type="button" className="lab-btn-secondary" onClick={onPickSource}>
          {fileName ? "Đổi video" : "＋ Chọn video"}
        </button>
      </div>

      <label className="shorts-field">
        <span className="shorts-label">Thư mục đầu ra</span>
        <input
          type="text"
          className="shorts-input"
          value={setup.outputDir}
          onChange={(event) => onChange({ outputDir: event.target.value })}
          placeholder="VD: C:\\Users\\TTC\\Downloads\\Shorts"
        />
        <span className="shorts-hint">Mỗi clip là một MP4 1080×1920; manifest.json nằm cùng thư mục.</span>
      </label>

      <ShortsOptions setup={setup} onChange={onChange} />

      {error && (
        <div className="shorts-alert" role="alert">
          <strong>Chưa phân tích được</strong>
          <span>{error}</span>
        </div>
      )}

      <div className="shorts-panel-footer">
        <span className="shorts-hint">Phân tích chạy trên máy, không tự đăng lên nền tảng.</span>
        <button type="button" className="lab-btn-primary" onClick={onAnalyze}>
          Phân tích &amp; gợi ý clip ›
        </button>
      </div>
    </div>
  );
};
