import React, { useMemo, useState } from "react";
import { buildDuckingSvgPath, computeProjectAudioMix } from "./audioStudioBridge";
import { computeTimelineReadiness } from "./timelineMapper";
import type { AgentVideoProject, StudioStageId } from "./types";

export interface LiveTimelineDockProps {
  project: AgentVideoProject;
  selectedSceneId?: string | null;
  onJumpStage: (stage: StudioStageId) => void;
  onSelectScene?: (sceneId: string) => void;
  onQuickAddScene: () => void;
  onExportToStudio?: () => void;
}

function formatClock(sec: number): string {
  const s = Math.max(0, Math.floor(sec));
  const m = Math.floor(s / 60);
  const r = s % 60;
  return `${String(m).padStart(2, "0")}:${String(r).padStart(2, "0")}`;
}

export const LiveTimelineDock: React.FC<LiveTimelineDockProps> = ({
  project,
  selectedSceneId,
  onJumpStage,
  onSelectScene,
  onQuickAddScene,
  onExportToStudio,
}) => {
  const [collapsed, setCollapsed] = useState(false);
  const readiness = useMemo(() => computeTimelineReadiness(project), [project]);
  const audioMix = useMemo(() => computeProjectAudioMix(project), [project]);

  const assetsOk =
    readiness.totalScenes > 0 && readiness.missingAssetCount === 0;
  const locksOk = readiness.lockedChars > 0 && readiness.lockedSettings > 0;
  const approvalsOk =
    readiness.totalScenes > 0 &&
    readiness.approvedCount === readiness.totalScenes;
  const voiceOk =
    readiness.totalScenes > 0 &&
    audioMix.plan.narrationEnabled &&
    audioMix.voiceLineCount === readiness.totalScenes;
  const bgmActive = audioMix.plan.bgmEnabled && audioMix.plan.bgmPresetId !== "none";
  const duckingPath = useMemo(
    () =>
      buildDuckingSvgPath(
        audioMix.duckingBreakpoints,
        audioMix.totalDurationSec,
        300,
        20,
      ),
    [audioMix.duckingBreakpoints, audioMix.totalDurationSec],
  );

  return (
    <section
      className={`as-live-timeline${collapsed ? " is-collapsed" : ""}`}
      aria-label="Timeline trực tiếp"
    >
      <div className="as-tl-header">
        <div className="as-tl-header-left">
          <button
            type="button"
            className="as-tl-toggle"
            onClick={() => setCollapsed((c) => !c)}
            title={collapsed ? "Mở rộng Timeline Trực Tiếp" : "Thu gọn Timeline Trực Tiếp"}
          >
            <span>🎞 Timeline Trực Tiếp</span>
            <span className="as-tl-caret">{collapsed ? "▸" : "▾"}</span>
          </button>

          <span className="as-tl-summary">
            {readiness.totalScenes} đoạn · {readiness.totalDurationSec}s
          </span>

          <div className="as-tl-pills">
            <button
              type="button"
              className={`as-tl-pill ${
                readiness.totalScenes === 0 ? "" : assetsOk ? "is-ok" : "is-warn"
              }`}
              onClick={() => onJumpStage("assets")}
              title="Bấm để mở Bước 4 (Xưởng Ảnh & Take) bổ sung ảnh còn thiếu"
            >
              🖼 Ảnh: {readiness.withAssetCount}/{readiness.totalScenes}
            </button>

            <button
              type="button"
              className={`as-tl-pill ${locksOk ? "is-ok" : "is-warn"}`}
              onClick={() => onJumpStage("locks")}
              title="Bấm để kiểm tra Khóa Nhân vật & Bối cảnh"
            >
              🔒 Lock: {readiness.lockedChars} NV · {readiness.lockedSettings} BC
            </button>

            <button
              type="button"
              className={`as-tl-pill ${
                readiness.totalScenes === 0 ? "" : approvalsOk ? "is-ok" : "is-warn"
              }`}
              onClick={() => onJumpStage("storyboard")}
              title="Bấm để duyệt các cảnh ở Storyboard Gate"
            >
              ✅ Duyệt: {readiness.approvedCount}/{readiness.totalScenes}
            </button>

            <button
              type="button"
              className={`as-tl-pill ${
                readiness.totalScenes === 0 ? "" : voiceOk ? "is-ok" : "is-warn"
              }`}
              onClick={() => onJumpStage("storyboard")}
              title="Cấu hình giọng đọc TTS & nghe thử lời bình trong Storyboard Gate"
            >
              🎙 Thoại: {audioMix.voiceLineCount}/{readiness.totalScenes}
            </button>

            <button
              type="button"
              className={`as-tl-pill ${bgmActive ? "is-ok" : ""}`}
              onClick={() => onJumpStage("storyboard")}
              title="Cấu hình Nhạc nền & Smart Ducking (Sublix Studio)"
            >
              🎵 {bgmActive ? audioMix.plan.bgmLabel.split(" / ")[0] : "Tắt nhạc nền"}
            </button>
          </div>
        </div>

        <div className="as-tl-actions">
          <button
            type="button"
            className="as-btn as-btn-xs"
            onClick={onQuickAddScene}
            title="Chèn nhanh 1 ô trường đoạn trống vào cuối Timeline"
          >
            + Thêm cảnh trống
          </button>
          {onExportToStudio && (
            <button
              type="button"
              className="as-btn as-btn-xs as-btn-primary"
              onClick={onExportToStudio}
              disabled={readiness.totalScenes === 0}
              title="Đưa toàn bộ timeline, phụ đề và nhân vật sang Sublix Studio"
            >
              🚀 Đẩy sang Studio
            </button>
          )}
        </div>
      </div>

      {!collapsed && (
        <div className="as-tl-body">
          {readiness.items.length === 0 ? (
            <div className="as-tl-empty">
              <span>
                Chưa có ô trường đoạn nào trên Timeline. Hãy chạy{" "}
                <strong>Bước 3 (Kịch bản)</strong> để chia khung cảnh trước hoặc bấm{" "}
                <strong>+ Thêm cảnh trống</strong>.
              </span>
            </div>
          ) : (
            <div className="as-tl-track">
              {readiness.items.map((item) => {
                const isSelected = selectedSceneId === item.sceneId;
                const statusBadge = !item.hasAsset
                  ? "Thiếu ảnh"
                  : !item.hasSetting
                    ? "Thiếu bối cảnh"
                    : !item.approved
                      ? "Chờ duyệt"
                      : "Sẵn sàng";

                return (
                  <button
                    key={item.sceneId}
                    type="button"
                    className={`as-tl-clip${item.hasAsset ? " is-filled" : " missing"}${
                      item.approved ? " is-approved" : ""
                    }${isSelected ? " is-selected" : ""}`}
                    style={{
                      flex: `${Math.max(1, item.durationSec)} 0 ${Math.max(
                        136,
                        Math.min(220, Math.round(item.durationSec * 20)),
                      )}px`,
                      borderTopColor: item.speakerColor,
                    }}
                    onClick={() => {
                      onSelectScene?.(item.sceneId);
                      onJumpStage(item.hasAsset ? "storyboard" : "assets");
                    }}
                    title={`${item.title} (${formatClock(item.startSec)}–${formatClock(
                      item.endSec,
                    )}) · Vai: ${item.speakerName} · ${
                      item.missingReasons.length > 0
                        ? `Còn thiếu: ${item.missingReasons.join(", ")}`
                        : "Đủ điều kiện xuất Studio"
                    }`}
                  >
                    <div className="as-tl-thumb">
                      {item.hasAsset && item.thumbnailUrl ? (
                        <>
                          <img src={item.thumbnailUrl} alt={item.title} />
                          <span className="as-tl-time-badge">
                            {formatClock(item.startSec)}–{formatClock(item.endSec)}
                          </span>
                          {item.approved && (
                            <span className="as-tl-ok-badge" title="Đã duyệt">
                              ✓
                            </span>
                          )}
                        </>
                      ) : (
                        <div className="as-tl-thumb-empty">
                          <span>⚠ Thiếu ảnh</span>
                          <small>
                            {formatClock(item.startSec)}–{formatClock(item.endSec)}
                          </small>
                        </div>
                      )}
                    </div>

                    <div className="as-tl-meta">
                      <div className="as-tl-title">
                        #{item.index} {item.title}
                      </div>
                      <div className="as-tl-sub">
                        <span className="as-tl-speaker">
                          <i style={{ background: item.speakerColor }} />
                          {item.speakerName}
                        </span>
                        <span
                          className={`as-tl-status ${
                            item.isReady ? "is-ok" : item.hasAsset ? "is-pending" : "is-missing"
                          }`}
                        >
                          {statusBadge}
                        </span>
                      </div>
                    </div>
                  </button>
                );
              })}
            </div>
          )}

          {readiness.items.length > 0 && (
            <div className="as-tl-audio-tracks">
              <button
                type="button"
                className="as-tl-audio-row"
                onClick={() => onJumpStage("storyboard")}
                title="Bấm để mở Hòa âm Lời bình & TTS (Sublix Studio)"
              >
                <span className="as-tl-audio-label">🎙 Lời bình</span>
                <span className="as-tl-audio-lane">
                  {audioMix.voiceSpans.map((vs) => (
                    <span
                      key={`aud-${vs.sceneId}`}
                      className={`as-tl-voice-chip${
                        audioMix.plan.narrationEnabled && vs.hasDialogue
                          ? " is-active"
                          : " is-muted"
                      }`}
                      style={{
                        flex: Math.max(1, vs.endSec - vs.startSec),
                        borderColor:
                          audioMix.plan.narrationEnabled && vs.hasDialogue
                            ? `${vs.speakerColor}77`
                            : undefined,
                        background:
                          audioMix.plan.narrationEnabled && vs.hasDialogue
                            ? `${vs.speakerColor}26`
                            : undefined,
                      }}
                    >
                      #{vs.sceneIndex} {vs.hasDialogue ? vs.title : "Im lặng"}
                    </span>
                  ))}
                </span>
              </button>

              <button
                type="button"
                className="as-tl-audio-row"
                onClick={() => onJumpStage("storyboard")}
                title="Bấm để chỉnh Nhạc nền & đường âm lượng Smart Ducking"
              >
                <span className="as-tl-audio-label">🎵 Nhạc nền</span>
                <span className={`as-tl-bgm-lane${bgmActive ? " is-active" : ""}`}>
                  {bgmActive && (
                    <svg
                      className="as-ducking-svg"
                      viewBox="0 0 300 20"
                      preserveAspectRatio="none"
                      aria-hidden="true"
                    >
                      <polyline
                        fill="none"
                        stroke="#e8a33d"
                        strokeWidth="1.6"
                        points={duckingPath}
                      />
                    </svg>
                  )}
                  <span className="as-tl-bgm-caption">
                    {bgmActive
                      ? `${audioMix.plan.bgmLabel} · ${
                          audioMix.plan.smartDucking
                            ? `Smart Ducking (${Math.round(audioMix.plan.duckLevel * 100)}%)`
                            : "Không ducking"
                        }`
                      : "Nhạc nền đang tắt — bấm để bật trong Bước 5"}
                  </span>
                </span>
              </button>
            </div>
          )}
        </div>
      )}
    </section>
  );
};
