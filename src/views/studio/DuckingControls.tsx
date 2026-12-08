import { memo } from "react";
import {
  DUCKING_LEVEL_PRESETS,
  DUCK_LEVEL_MAX,
  DUCK_LEVEL_MIN,
  DUCK_LEVEL_STEP,
  duckLevelPercent,
  isDuckLevelPresetActive,
} from "../../lib/audio/duckingLevelPresets";
import "./DuckingControls.css";

/**
 * Smart Ducking — 2 thanh trượt + 4 nấc hạ nhanh, dùng CHUNG cho:
 * - bước "Lồng tiếng" của panel quy trình (`StudioVoiceStep`)
 * - hộp thoại "Xuất video" khi chọn "Trộn 1 đường tiếng" (`SublixStudioView`)
 *
 * Component thuần hiển thị: state + hàm lưu nằm ở file cha (MỘT nguồn `duckParams`),
 * nhờ vậy kéo ở đâu cũng đổi ngay bản xem thử và lần xuất kế tiếp.
 */
export interface DuckingControlsProps {
  /** Âm lượng nền còn lại khi có thoại (0–1). */
  level: number;
  /** Hai câu cách nhau dưới số giây này → nền giữ thấp suốt. */
  bridgeSec: number;
  onLevelChange: (value: number) => void;
  onBridgeChange: (value: number) => void;
  /** "panel" = bước Lồng tiếng · "export" = hộp thoại Xuất video (chữ to hơn). */
  variant?: "panel" | "export";
  /** Tiêu đề nhóm. */
  title?: string;
  /** Gợi ý nhỏ bên phải tiêu đề. */
  hint?: string;
}

function DuckingControlsInner({
  level,
  bridgeSec,
  onLevelChange,
  onBridgeChange,
  variant = "panel",
  title = "Hạ tiếng nền khi có thoại",
  hint = "xem thử = video xuất ra",
}: DuckingControlsProps) {
  const pct = duckLevelPercent(level);

  return (
    <div className={`duck-ctl duck-ctl--${variant}`}>
      <div className="duck-ctl-head">
        <span className="duck-ctl-title">{title}</span>
        <span className="duck-ctl-hint">{hint}</span>
      </div>

      <div className="duck-ctl-presets" role="group" aria-label="Nấc hạ tiếng nền nhanh">
        {DUCKING_LEVEL_PRESETS.map((preset) => {
          const active = isDuckLevelPresetActive(level, preset);
          return (
            <button
              key={preset.id}
              type="button"
              className={`duck-ctl-preset${active ? " active" : ""}`}
              aria-pressed={active}
              title={`${preset.label}: còn ${duckLevelPercent(preset.value)} % âm lượng nền khi có thoại`}
              onClick={() => onLevelChange(preset.value)}
            >
              {preset.label} {duckLevelPercent(preset.value)}%
            </button>
          );
        })}
      </div>

      <label className="duck-ctl-row">
        <span className="duck-ctl-name">Mức hạ</span>
        <input
          type="range"
          className="duck-ctl-range"
          min={DUCK_LEVEL_MIN}
          max={DUCK_LEVEL_MAX}
          step={DUCK_LEVEL_STEP}
          value={level}
          onChange={(event) => onLevelChange(Number(event.target.value))}
          aria-label="Mức hạ tiếng nền"
          title="Âm lượng nền khi có thoại (0 % = tắt hẳn, 100 % = không hạ)"
        />
        <span className="duck-ctl-value">{pct}%</span>
      </label>

      <label className="duck-ctl-row">
        <span className="duck-ctl-name">Nối khoảng nghỉ dưới</span>
        <input
          type="range"
          className="duck-ctl-range"
          min={0.5}
          max={10}
          step={0.5}
          value={bridgeSec}
          onChange={(event) => onBridgeChange(Number(event.target.value))}
          aria-label="Nối khoảng nghỉ dưới số giây"
          title="Hai câu cách nhau ít hơn số giây này thì nền giữ thấp suốt (kéo tối đa ≈ hạ cả video)"
        />
        <span className="duck-ctl-value">{bridgeSec.toFixed(1)} giây</span>
      </label>

      <div className="duck-ctl-note">
        0 % = tắt hẳn tiếng nền khi có thoại (sàn −60 dB). Đổi xong áp dụng ngay cho lần xuất tiếp theo —
        không cần lồng tiếng lại.
      </div>
    </div>
  );
}

export const DuckingControls = memo(DuckingControlsInner);
export default DuckingControls;
