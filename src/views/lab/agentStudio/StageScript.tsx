import React from "react";
import { CAMERA_MOVE_LABELS, TRANSITION_LABELS } from "./openMontagePresets";
import type {
  AgentVideoProject,
  CameraMoveId,
  SceneShot,
  TransitionId,
} from "./types";

interface StageScriptProps {
  project: AgentVideoProject;
  onUpdateProject: (updater: (prev: AgentVideoProject) => AgentVideoProject) => void;
  onAutoGenerateScript: () => void;
  onOpenLightbox?: (img: { url: string; title: string; subtitle?: string }) => void;
  onAdvanceStage: () => void;
  onNotify: (msg: string) => void;
}

const CAMERA_MOVE_KEYS = Object.keys(CAMERA_MOVE_LABELS) as CameraMoveId[];
const TRANSITION_KEYS = Object.keys(TRANSITION_LABELS) as TransitionId[];

function reindexScenes(scenes: SceneShot[]): SceneShot[] {
  return scenes.map((sc, i) => ({ ...sc, index: i + 1 }));
}

export const StageScript: React.FC<StageScriptProps> = ({
  project,
  onUpdateProject,
  onAutoGenerateScript,
  onOpenLightbox,
  onAdvanceStage,
  onNotify,
}) => {
  const totalDuration = project.scenes.reduce((acc, s) => acc + Math.max(1, s.durationSec), 0);
  const diff = totalDuration - project.targetDurationSec;

  const resolveScenePreviewImage = (scene: SceneShot): string => {
    const asset =
      project.assets.find((a) => a.id === scene.selectedAssetId) ??
      project.assets.find((a) => a.kind === "shot" && a.sceneId === scene.id && a.selected);
    if (asset?.imageUrl) return asset.imageUrl;
    const matchedSetting = project.settings.find((s) => s.id === scene.settingId);
    if (matchedSetting?.referenceImageUrl) return matchedSetting.referenceImageUrl;
    const matchedChar = project.characters.find((c) => scene.characterIds.includes(c.id));
    if (matchedChar?.referenceImageUrl) return matchedChar.referenceImageUrl;
    return "/agent-studio/scene-1-signal.jpg";
  };

  const updateScene = (sceneId: string, patch: Partial<SceneShot>) => {
    onUpdateProject((prev) => ({
      ...prev,
      scenes: prev.scenes.map((sc) => (sc.id === sceneId ? { ...sc, ...patch } : sc)),
      updatedAt: new Date().toISOString(),
    }));
  };

  const handleAddScene = () => {
    const nextNum = project.scenes.length + 1;
    const defaultChar = project.characters[0];
    const defaultSetting = project.settings[0];
    const newScene: SceneShot = {
      id: `scene-${Date.now()}`,
      index: project.scenes.length,
      actTitle: nextNum <= 2 ? "Hồi I · Mở đầu" : nextNum <= 4 ? "Hồi II · Phát triển" : "Hồi III · Kết",
      title: `Trường đoạn ${nextNum}`,
      durationSec: 10,
      speakerId: defaultChar ? defaultChar.id : "narrator",
      dialogue: "Lời thoại hoặc lời bình dẫn chuyện cho trường đoạn này...",
      visualAction: "Cảnh quay trung cảnh nhân vật trong không gian giàu chiều sâu ánh sáng",
      cameraMove: "dolly-in",
      transition: "dissolve",
      characterIds: defaultChar ? [defaultChar.id] : [],
      settingId: defaultSetting?.id,
      approved: false,
    };
    onUpdateProject((prev) => ({
      ...prev,
      scenes: reindexScenes([...prev.scenes, newScene]),
      updatedAt: new Date().toISOString(),
    }));
    onNotify(`Đã thêm ${newScene.title}`);
  };

  const handleMoveScene = (idx: number, dir: -1 | 1) => {
    const targetIdx = idx + dir;
    if (targetIdx < 0 || targetIdx >= project.scenes.length) return;
    const next = [...project.scenes];
    const [moved] = next.splice(idx, 1);
    next.splice(targetIdx, 0, moved);
    onUpdateProject((prev) => ({
      ...prev,
      scenes: reindexScenes(next),
      updatedAt: new Date().toISOString(),
    }));
  };

  const handleDeleteScene = (sceneId: string) => {
    onUpdateProject((prev) => ({
      ...prev,
      scenes: reindexScenes(prev.scenes.filter((s) => s.id !== sceneId)),
      updatedAt: new Date().toISOString(),
    }));
  };

  const toggleCharacterLockOnScene = (scene: SceneShot, charId: string) => {
    const has = scene.characterIds.includes(charId);
    const next = has
      ? scene.characterIds.filter((id) => id !== charId)
      : [...scene.characterIds, charId];
    updateScene(scene.id, { characterIds: next });
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
      {/* Top Bar */}
      <div className="as-card">
        <div className="as-card-header" style={{ flexWrap: "wrap" }}>
          <div style={{ display: "flex", alignItems: "center", gap: 10, flexWrap: "wrap" }}>
            <button
              type="button"
              className="as-btn as-btn-primary"
              onClick={onAutoGenerateScript}
            >
              ✨ Agent tự viết kịch bản & phân cảnh
            </button>
            <button
              type="button"
              className="as-btn as-btn-soft"
              onClick={handleAddScene}
            >
              + Thêm trường đoạn
            </button>
          </div>

          <div style={{ display: "flex", alignItems: "center", gap: 10, flexWrap: "wrap" }}>
            <span
              className={`as-badge ${
                Math.abs(diff) <= 10 ? "ok" : "warn"
              }`}
            >
              Tổng thời lượng: {totalDuration}s / Mục tiêu {project.targetDurationSec}s
            </span>
            <button
              type="button"
              className="as-btn as-btn-soft"
              onClick={onAdvanceStage}
            >
              Sang Prompt & Ảnh Dzine ›
            </button>
          </div>
        </div>
      </div>

      {/* Scene List */}
      {project.scenes.length === 0 ? (
        <div className="as-card" style={{ textAlign: "center", padding: 32, color: "var(--t3)" }}>
          Chưa có trường đoạn nào. Bấm <strong>"✨ Agent tự viết kịch bản & phân cảnh"</strong> để AI Director chia cảnh tự động theo Lock Bible.
        </div>
      ) : (
        project.scenes.map((scene, idx) => (
          <div key={scene.id} className="as-scene-card">
            <div className="as-scene-card-head">
              <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap", flex: 1 }}>
                <span className="as-badge accent">#{idx + 1}</span>
                <input
                  className="as-input"
                  style={{ width: 145, padding: "4px 8px", fontSize: 12 }}
                  value={scene.actTitle}
                  onChange={(e) => updateScene(scene.id, { actTitle: e.target.value })}
                  aria-label="Tên hồi kịch bản"
                />
                <input
                  className="as-input"
                  style={{ flex: 1, minWidth: 180, padding: "4px 10px", fontWeight: 700 }}
                  value={scene.title}
                  onChange={(e) => updateScene(scene.id, { title: e.target.value })}
                  aria-label="Tên trường đoạn"
                />
              </div>

              <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                <label className="as-label" style={{ marginRight: 2 }}>Giây:</label>
                <input
                  type="number"
                  min={2}
                  max={60}
                  className="as-input"
                  style={{ width: 64, padding: "4px 8px", textAlign: "center" }}
                  value={scene.durationSec}
                  onChange={(e) =>
                    updateScene(scene.id, {
                      durationSec: Math.max(2, Number(e.target.value) || 5),
                    })
                  }
                />
                <button
                  type="button"
                  className="as-btn as-btn-sm"
                  onClick={() => handleMoveScene(idx, -1)}
                  disabled={idx === 0}
                  title="Đưa lên trên"
                >
                  ↑
                </button>
                <button
                  type="button"
                  className="as-btn as-btn-sm"
                  onClick={() => handleMoveScene(idx, 1)}
                  disabled={idx === project.scenes.length - 1}
                  title="Đưa xuống dưới"
                >
                  ↓
                </button>
                <button
                  type="button"
                  className="as-btn as-btn-sm as-btn-danger"
                  onClick={() => handleDeleteScene(scene.id)}
                  title="Xóa trường đoạn"
                >
                  ✕
                </button>
              </div>
            </div>

            <div className="as-script-layout">
              <div>
                <button
                  type="button"
                  className="as-script-thumb"
                  onClick={() =>
                    onOpenLightbox?.({
                      url: resolveScenePreviewImage(scene),
                      title: `#${idx + 1} · ${scene.title}`,
                      subtitle: scene.dialogue || scene.visualAction,
                    })
                  }
                  title="Bấm để phóng to khung hình cảnh"
                >
                  <img src={resolveScenePreviewImage(scene)} alt={scene.title} />
                  <span className="as-zoom-hint">🔍 Phóng to</span>
                </button>

                <div className="as-avatar-strip">
                  {scene.characterIds.map((cid) => {
                    const ch = project.characters.find((c) => c.id === cid);
                    if (!ch) return null;
                    return (
                      <span key={cid} className="as-avatar-chip">
                        {ch.referenceImageUrl && <img src={ch.referenceImageUrl} alt={ch.name} />}
                        <span>{ch.name}</span>
                      </span>
                    );
                  })}
                  {scene.settingId && (() => {
                    const st = project.settings.find((s) => s.id === scene.settingId);
                    if (!st) return null;
                    return (
                      <span className="as-avatar-chip">
                        {st.referenceImageUrl && <img src={st.referenceImageUrl} alt={st.name} />}
                        <span>🌆 {st.name}</span>
                      </span>
                    );
                  })()}
                </div>
              </div>

              <div style={{ display: "flex", flexDirection: "column", gap: 10, minWidth: 0 }}>
                <div className="as-grid-3">
                  <div className="as-field">
                    <label className="as-label">Người nói (Voice Track)</label>
                    <select
                      className="as-select"
                      value={scene.speakerId}
                      onChange={(e) => updateScene(scene.id, { speakerId: e.target.value })}
                    >
                      <option value="narrator">🎙 Người Dẫn Chuyện (Narrator)</option>
                      {project.characters.map((ch) => (
                        <option key={ch.id} value={ch.id}>
                          {ch.name} ({ch.role})
                        </option>
                      ))}
                    </select>
                  </div>

                  <div className="as-field">
                    <label className="as-label">Chuyển động máy quay</label>
                    <select
                      className="as-select"
                      value={scene.cameraMove}
                      onChange={(e) =>
                        updateScene(scene.id, { cameraMove: e.target.value as CameraMoveId })
                      }
                    >
                      {CAMERA_MOVE_KEYS.map((key) => (
                        <option key={key} value={key}>
                          {CAMERA_MOVE_LABELS[key]}
                        </option>
                      ))}
                    </select>
                  </div>

                  <div className="as-field">
                    <label className="as-label">Chuyển cảnh (Transition)</label>
                    <select
                      className="as-select"
                      value={scene.transition}
                      onChange={(e) =>
                        updateScene(scene.id, { transition: e.target.value as TransitionId })
                      }
                    >
                      {TRANSITION_KEYS.map((key) => (
                        <option key={key} value={key}>
                          {TRANSITION_LABELS[key]}
                        </option>
                      ))}
                    </select>
                  </div>
                </div>

                <div className="as-grid-2">
                  <div className="as-field">
                    <label className="as-label">Lời thoại / Phụ đề tiếng Việt</label>
                    <textarea
                      className="as-textarea"
                      rows={2}
                      value={scene.dialogue}
                      onChange={(e) => updateScene(scene.id, { dialogue: e.target.value })}
                    />
                  </div>

                  <div className="as-field">
                    <label className="as-label">Hành động & Khung hình (Visual Action)</label>
                    <textarea
                      className="as-textarea"
                      rows={2}
                      value={scene.visualAction}
                      onChange={(e) => updateScene(scene.id, { visualAction: e.target.value })}
                    />
                  </div>
                </div>

                {/* Lock Chips per scene */}
                <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                  <div className="as-chip-row">
                    <span className="as-label" style={{ minWidth: 92 }}>Nhân vật gắn:</span>
                    {project.characters.map((ch) => {
                      const selected = scene.characterIds.includes(ch.id);
                      return (
                        <button
                          key={ch.id}
                          type="button"
                          className={`as-lock-chip clickable ${selected ? "locked" : ""}`}
                          onClick={() => toggleCharacterLockOnScene(scene, ch.id)}
                        >
                          {selected ? "🔒" : "○"} {ch.name}
                        </button>
                      );
                    })}
                  </div>

                  <div className="as-chip-row">
                    <span className="as-label" style={{ minWidth: 92 }}>Bối cảnh gắn:</span>
                    {project.settings.map((st) => {
                      const selected = scene.settingId === st.id;
                      return (
                        <button
                          key={st.id}
                          type="button"
                          className={`as-lock-chip clickable ${selected ? "setting" : ""}`}
                          onClick={() =>
                            updateScene(scene.id, {
                              settingId: selected ? undefined : st.id,
                            })
                          }
                        >
                          {selected ? "🔒" : "○"} {st.name}
                        </button>
                      );
                    })}
                  </div>
                </div>
              </div>
            </div>
          </div>
        ))
      )}
    </div>
  );
};
