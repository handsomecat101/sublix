import React from "react";

interface ShortsStepBarProps {
  stepIndex: number;
  sourceName: string;
  profileSec: number;
  onBack: () => void;
}

const STEPS = ["1. Nguồn & tuỳ chọn", "2. Chọn clip", "3. Kết quả"];

export const ShortsStepBar: React.FC<ShortsStepBarProps> = ({ stepIndex, sourceName, profileSec, onBack }) => (
  <div className="lab-wizard-stepbar shorts-stepbar">
    <div className="shorts-stepbar-left">
      <button type="button" className="lab-btn-secondary" onClick={onBack}>
        ‹ Thư viện
      </button>
      <div className="shorts-stepbar-title">
        <strong>📱 Video ngắn</strong>
        <span>{sourceName || "Chưa chọn video"} · {profileSec} giây · 1080×1920</span>
      </div>
    </div>
    <nav className="lab-stepbar-nav" aria-label="Các bước video ngắn">
      {STEPS.map((step, index) => (
        <React.Fragment key={step}>
          {index > 0 && <div className={`lab-step-divider${index <= stepIndex ? " passed" : ""}`} />}
          <div className={`lab-step-item${index === stepIndex ? " active" : ""}${index < stepIndex ? " completed" : ""}`}>
            <div className="lab-step-circle">{index < stepIndex ? "✓" : index + 1}</div>
            <div className="lab-step-labels"><span className="lab-step-name">{step}</span></div>
          </div>
        </React.Fragment>
      ))}
    </nav>
  </div>
);
