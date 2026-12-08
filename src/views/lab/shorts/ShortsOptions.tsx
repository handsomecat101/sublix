import React from "react";
import {
  SHORTS_CANVAS_OPTIONS,
  SHORTS_CAPTION_OPTIONS,
  SHORTS_PROFILE_OPTIONS,
  type ShortsSetup,
} from "../../../lib/lab/shortsModel";

interface ShortsOptionsProps {
  setup: ShortsSetup;
  onChange: (patch: Partial<ShortsSetup>) => void;
  disabled?: boolean;
}

export const ShortsOptions: React.FC<ShortsOptionsProps> = ({ setup, onChange, disabled = false }) => {
  return (
    <div className="shorts-options">
      <div className="shorts-field">
        <span className="shorts-label">Độ dài mỗi clip</span>
        <div className="shorts-segment" role="group" aria-label="Độ dài mỗi clip">
          {SHORTS_PROFILE_OPTIONS.map((seconds) => (
            <button
              key={seconds}
              type="button"
              className={`shorts-segment-btn${setup.profileSec === seconds ? " active" : ""}`}
              onClick={() => onChange({ profileSec: seconds })}
              disabled={disabled}
            >
              {seconds} giây
            </button>
          ))}
        </div>
        <span className="shorts-hint">Clip ngắn hơn 60 giây thường giữ chân tốt hơn.</span>
      </div>

      <div className="shorts-field">
        <span className="shorts-label">Khung dọc 9:16</span>
        <div className="shorts-canvas-grid">
          {SHORTS_CANVAS_OPTIONS.map((item) => (
            <button
              key={item.id}
              type="button"
              className={`shorts-choice${setup.canvasMode === item.id ? " active" : ""}`}
              onClick={() => onChange({ canvasMode: item.id })}
              disabled={disabled}
              title={item.hint}
            >
              <strong>{item.label}</strong>
              <span>{item.hint}</span>
            </button>
          ))}
        </div>
      </div>

      <div className="shorts-field">
        <span className="shorts-label">Kiểu phụ đề</span>
        <div className="shorts-segment" role="group" aria-label="Kiểu phụ đề">
          {SHORTS_CAPTION_OPTIONS.map((item) => (
            <button
              key={item.id}
              type="button"
              className={`shorts-segment-btn${setup.captionPreset === item.id ? " active" : ""}`}
              onClick={() => onChange({ captionPreset: item.id })}
              disabled={disabled}
            >
              {item.label}
            </button>
          ))}
        </div>
      </div>

      <label className="shorts-field shorts-hook-field">
        <span className="shorts-label">Hook 3 giây đầu</span>
        <input
          type="text"
          className="shorts-input"
          value={setup.hookText}
          maxLength={120}
          disabled={disabled}
          placeholder="VD: Bạn sẽ không tin nổi chuyện gì xảy ra tiếp theo…"
          onChange={(event) => onChange({ hookText: event.target.value })}
        />
        <span className="shorts-hint">Hiện 0–3 giây, tối đa 2 dòng; để trống nếu không muốn hook.</span>
      </label>
    </div>
  );
};
