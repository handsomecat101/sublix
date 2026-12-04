import React from "react";
import type { PersistedTab } from "../../../lib/studio/sessionStore";
import { resolveProjectAudioPlan } from "./audioStudioBridge";
import { getPipelinePreset } from "./openMontagePresets";
import {
  exportOpenMontageProjectJson,
  makeStudioVirtualPath,
  mapAgentProjectToPersistedTab,
} from "./timelineMapper";
import type { AgentVideoProject } from "./types";

interface StageTimelineExportProps {
  project: AgentVideoProject;
  onImportToStudio?: (
    projectName?: string,
    options?: { prebuiltTab?: PersistedTab | null },
  ) => void;
  onJumpStage: (stage: AgentVideoProject["currentStage"]) => void;
  onNotify: (msg: string) => void;
}

function slugifyFilename(name: string): string {
  const clean = name
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
  return clean || "openmontage-project";
}

export const StageTimelineExport: React.FC<StageTimelineExportProps> = ({
  project,
  onImportToStudio,
  onJumpStage,
  onNotify,
}) => {
  const lockedChars = project.characters.filter((c) => c.locked).length;
  const lockedSettings = project.settings.filter((s) => s.locked).length;
  const approvedScenes = project.scenes.filter((s) => s.approved).length;
  const totalDuration = project.scenes.reduce((acc, s) => acc + Math.max(1, s.durationSec), 0);
  const scenesWithAssets = project.scenes.filter(
    (sc) =>
      Boolean(sc.selectedAssetId) ||
      project.assets.some((a) => a.kind === "shot" && a.sceneId === sc.id && a.selected),
  ).length;

  const pipeline = getPipelinePreset(project.pipelineId);
  const mappedPreviewTab = mapAgentProjectToPersistedTab(project);
  const audioPlan = resolveProjectAudioPlan(project);

  const handleImportTimeline = () => {
    if (project.scenes.length === 0) {
      onNotify("Dự án chưa có trường đoạn nào để nhập vào Timeline Studio.");
      return;
    }
    const virtualPath = makeStudioVirtualPath(project);
    const prebuiltTab = mapAgentProjectToPersistedTab(project);
    if (onImportToStudio) {
      onImportToStudio(virtualPath, { prebuiltTab });
      onNotify("Đã đẩy toàn bộ vai diễn, phụ đề & mốc cảnh sang Sublix Studio!");
    } else {
      onNotify("Không tìm thấy callback điều hướng sang Timeline Studio.");
    }
  };

  const handleDownloadOpenMontageJson = () => {
    const json = exportOpenMontageProjectJson(project);
    const blob = new Blob([json], { type: "application/json;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `${slugifyFilename(project.title)}.openmontage.json`;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
    onNotify("Đã tải xuống gói OpenMontage JSON!");
  };

  const resolveSpeaker = (speakerId: string) => {
    const char = project.characters.find((c) => c.id === speakerId);
    if (char) return { name: char.name, color: char.color };
    return { name: "Người Dẫn Chuyện", color: "#e8a33d" };
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 18 }}>
      {/* Pre-flight Check Summary */}
      <div className="as-card">
        <div className="as-card-header" style={{ flexWrap: "wrap" }}>
          <div>
            <h3 className="as-card-title">✅ Kiểm tra trước khi xuất vào Sublix Timeline Studio</h3>
            <p style={{ margin: "4px 0 0", fontSize: 12.5, color: "var(--t3)" }}>
              Pipeline: <strong>{pipeline.title}</strong> ({pipeline.openMontageSkill}) · Đường dẫn ảo:{" "}
              <span className="as-mono">{makeStudioVirtualPath(project)}</span>
            </p>
          </div>
          <span className={`as-badge ${project.scenes.length > 0 ? "ok" : "warn"}`}>
            {project.scenes.length > 0 ? "Sẵn sàng nhập Studio" : "Thiếu kịch bản"}
          </span>
        </div>

        <div className="as-grid-3">
          <div className="as-card" style={{ padding: 12 }}>
            <span className="as-label">🔒 Lock Bible</span>
            <strong style={{ fontSize: 16 }}>
              {lockedChars}/{project.characters.length} NV · {lockedSettings}/{project.settings.length} BC
            </strong>
            <span style={{ fontSize: 11.5, color: "var(--t3)" }}>
              {project.styleLock.locked ? "Phong cách đã khóa" : "Phong cách đang mở"} ({project.styleLock.aspectRatio})
            </span>
          </div>

          <div className="as-card" style={{ padding: 12 }}>
            <span className="as-label">🎞 Trường đoạn & Duyệt</span>
            <strong style={{ fontSize: 16 }}>
              {approvedScenes}/{project.scenes.length} cảnh đã duyệt
            </strong>
            <span style={{ fontSize: 11.5, color: "var(--t3)" }}>
              Ảnh đã gắn: {scenesWithAssets}/{project.scenes.length} cảnh
            </span>
          </div>

          <div className="as-card" style={{ padding: 12 }}>
            <span className="as-label">⏱ Tổng thời lượng & Âm thanh</span>
            <strong style={{ fontSize: 16 }}>
              {totalDuration}s · {mappedPreviewTab.speakers.length} vai giọng
            </strong>
            <span style={{ fontSize: 11.5, color: "var(--t3)" }}>
              🎵 {audioPlan.bgmEnabled ? audioPlan.bgmLabel : "Tắt nền"} ·{" "}
              {audioPlan.smartDucking ? "Smart Ducking" : "Nền cố định"} ·{" "}
              {mappedPreviewTab.markers.length} mốc Marker
            </span>
          </div>
        </div>

        {approvedScenes < project.scenes.length && project.scenes.length > 0 && (
          <div
            style={{
              display: "flex",
              alignItems: "center",
              justifyContent: "space-between",
              gap: 12,
              padding: "10px 12px",
              borderRadius: 8,
              background: "var(--warn-soft)",
              border: "1px solid var(--warn-br)",
              color: "var(--warn-txt)",
              fontSize: 12,
            }}
          >
            <span>
              ⚠ Còn {project.scenes.length - approvedScenes} cảnh chưa đánh dấu duyệt ở Storyboard Gate. Bạn vẫn có thể nhập sang Timeline hoặc quay lại duyệt trước.
            </span>
            <button
              type="button"
              className="as-btn as-btn-sm"
              onClick={() => onJumpStage("storyboard")}
            >
              Về Storyboard Gate
            </button>
          </div>
        )}
      </div>

      {/* Multi-Track Timeline Preview */}
      <div className="as-card">
        <div className="as-card-header">
          <h3 className="as-card-title">🎛 Xem trước Cấu trúc Multi-Track trong Sublix Studio</h3>
          <span className="as-badge accent">{mappedPreviewTab.segments.length} phân đoạn</span>
        </div>

        {project.scenes.length === 0 ? (
          <div style={{ textAlign: "center", padding: 24, color: "var(--t3)", fontSize: 12.5 }}>
            Chưa có phân đoạn nào để dựng bản xem trước timeline.
          </div>
        ) : (
          <div className="as-track-preview">
            {/* Track 1: Nhân vật / Giọng đọc */}
            <div className="as-track-row">
              <div className="as-track-label">🎙 Nhân vật / Giọng đọc</div>
              <div className="as-track-lane">
                {project.scenes.map((sc) => {
                  const sp = resolveSpeaker(sc.speakerId);
                  return (
                    <div
                      key={`t1-${sc.id}`}
                      className="as-track-clip"
                      style={{
                        flex: Math.max(1, sc.durationSec),
                        borderColor: `${sp.color}66`,
                        background: `${sp.color}1c`,
                        color: sp.color,
                      }}
                      title={`${sp.name} (${sc.durationSec}s)`}
                    >
                      {sp.name}
                    </div>
                  );
                })}
              </div>
            </div>

            {/* Track 2: Thoại & Phụ đề */}
            <div className="as-track-row">
              <div className="as-track-label">💬 Thoại & Phụ đề</div>
              <div className="as-track-lane">
                {project.scenes.map((sc, idx) => (
                  <div
                    key={`t2-${sc.id}`}
                    className="as-track-clip"
                    style={{
                      flex: Math.max(1, sc.durationSec),
                      borderColor: "var(--ac-br)",
                      background: "var(--ac-soft)",
                      color: "var(--t1)",
                    }}
                    title={sc.dialogue}
                  >
                    #{idx + 1}: {sc.dialogue || sc.title}
                  </div>
                ))}
              </div>
            </div>

            {/* Track 3: Mốc TimelineMarker */}
            <div className="as-track-row">
              <div className="as-track-label">🚩 Mốc TimelineMarker</div>
              <div className="as-track-lane">
                {mappedPreviewTab.markers.map((mk, idx) => (
                  <div
                    key={mk.id}
                    className="as-track-clip"
                    style={{
                      flex: Math.max(1, project.scenes[idx]?.durationSec ?? 5),
                      borderColor: "rgba(56, 189, 248, 0.38)",
                      background: "rgba(56, 189, 248, 0.1)",
                      color: "#7dd3fc",
                    }}
                    title={`${mk.time.toFixed(1)}s — ${mk.name || mk.id}`}
                  >
                    🚩 {mk.time.toFixed(0)}s · {mk.name || mk.id}
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}
      </div>

      {/* Primary & Secondary CTAs */}
      <div className="as-card">
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 14,
            flexWrap: "wrap",
          }}
        >
          <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
            <strong style={{ fontSize: 15 }}>Hoàn tất tiền kỳ AI & Sang phòng dựng Sublix Studio</strong>
            <span style={{ fontSize: 12.5, color: "var(--t3)" }}>
              Toàn bộ vai lồng tiếng, phân đoạn phụ đề và mốc TimelineMarker sẽ mở thành 1 tab mới trong Studio.
            </span>
          </div>

          <div style={{ display: "flex", gap: 10, flexWrap: "wrap" }}>
            <button
              type="button"
              className="as-btn"
              onClick={handleDownloadOpenMontageJson}
            >
              📦 Tải xuống OpenMontage JSON
            </button>

            <button
              type="button"
              className="as-btn as-btn-primary"
              style={{ padding: "10px 20px", fontSize: 13.5 }}
              onClick={handleImportTimeline}
              disabled={project.scenes.length === 0}
            >
              🚀 Nhập toàn bộ vào Timeline Studio
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
