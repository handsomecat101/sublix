import React, { useState } from "react";
import {
  DZINE_CINEMA_PRESETS,
  DZINE_RECOMMENDED_MODELS,
} from "./openMontagePresets";
import {
  compileCharacterPrompt,
  compileSettingPrompt,
  createDemoStoryboardSvgDataUrl,
} from "./promptCompiler";
import { submitDzineJob, waitForDzineJob, type DzineStatus } from "./dzineClient";
import type {
  AgentVideoProject,
  AspectRatioId,
  CharacterLock,
  SettingLock,
} from "./types";

interface StageLocksProps {
  project: AgentVideoProject;
  dzineStatus: DzineStatus;
  onUpdateProject: (updater: (prev: AgentVideoProject) => AgentVideoProject) => void;
  onAutoGenerateBible: () => void;
  onSaveCharacterToVault?: (char: CharacterLock) => void;
  onSaveSettingToVault?: (setting: SettingLock) => void;
  onOpenVault?: () => void;
  onOpenLightbox?: (img: { url: string; title: string; subtitle?: string }) => void;
  onAdvanceStage: () => void;
  onNotify: (msg: string) => void;
}

type LockTab = "characters" | "settings" | "style";

const COLOR_SWATCHES = [
  "#e8a33d",
  "#38bdf8",
  "#a78bfa",
  "#5ebd6b",
  "#f472b6",
  "#fb7185",
];

const ASPECT_RATIOS: AspectRatioId[] = ["16:9", "9:16", "21:9", "1:1"];

export const StageLocks: React.FC<StageLocksProps> = ({
  project,
  dzineStatus,
  onUpdateProject,
  onAutoGenerateBible,
  onSaveCharacterToVault,
  onSaveSettingToVault,
  onOpenVault,
  onOpenLightbox,
  onAdvanceStage,
  onNotify,
}) => {
  const [activeTab, setActiveTab] = useState<LockTab>("characters");
  const [busyTargetId, setBusyTargetId] = useState<string | null>(null);
  const [dryRun, setDryRun] = useState<boolean>(true);

  const lockedChars = project.characters.filter((c) => c.locked).length;
  const lockedSettings = project.settings.filter((s) => s.locked).length;

  const updateCharacter = (id: string, patch: Partial<CharacterLock>) => {
    onUpdateProject((prev) => ({
      ...prev,
      characters: prev.characters.map((c) => (c.id === id ? { ...c, ...patch } : c)),
      updatedAt: new Date().toISOString(),
    }));
  };

  const handleAddCharacter = () => {
    const idx = project.characters.length + 1;
    const newChar: CharacterLock = {
      id: `char-${Date.now()}`,
      name: `Nhân vật ${idx}`,
      role: "Nhân vật phụ",
      appearance: "Chân dung điện ảnh, ánh mắt biểu cảm, đường nét sắc sảo",
      outfit: "Trang phục phù hợp bối cảnh câu chuyện",
      visualDnaPrompt: "",
      voiceId: idx % 2 === 0 ? "kokoro:vi_female" : "kokoro:vi_male",
      voiceGender: idx % 2 === 0 ? "female" : "male",
      color: COLOR_SWATCHES[(idx - 1) % COLOR_SWATCHES.length],
      locked: false,
    };
    newChar.visualDnaPrompt = compileCharacterPrompt(project, newChar);
    onUpdateProject((prev) => ({
      ...prev,
      characters: [...prev.characters, newChar],
      updatedAt: new Date().toISOString(),
    }));
    onNotify(`Đã thêm ${newChar.name}`);
  };

  const handleRemoveCharacter = (id: string) => {
    onUpdateProject((prev) => ({
      ...prev,
      characters: prev.characters.filter((c) => c.id !== id),
      scenes: prev.scenes.map((sc) => ({
        ...sc,
        characterIds: sc.characterIds.filter((cid) => cid !== id),
        speakerId: sc.speakerId === id ? "narrator" : sc.speakerId,
      })),
      updatedAt: new Date().toISOString(),
    }));
  };

  const handleGenerateCharacterPreview = async (char: CharacterLock) => {
    const prompt = char.visualDnaPrompt.trim() || compileCharacterPrompt(project, char);
    setBusyTargetId(char.id);
    try {
      if (dzineStatus.online) {
        const sub = await submitDzineJob({
          prompt,
          modelName: project.styleLock.dzineModel,
          aspectRatio: "1:1",
          resolution: project.styleLock.resolution,
          preset: project.styleLock.cinemaPreset,
          dryRun,
          maxCredits: 25,
        });
        if (sub.ok && sub.jobId) {
          onNotify(`Đang tạo ảnh mẫu Dzine ${dryRun ? "(Dry-Run)" : "(Live)"} cho ${char.name}...`);
          const res = await waitForDzineJob(sub.jobId, { timeoutMs: 90000 });
          if (res.state === "done" && res.outputUrl) {
            const takeId = `asset-char-${Date.now()}`;
            onUpdateProject((prev) => ({
              ...prev,
              characters: prev.characters.map((c) =>
                c.id === char.id
                  ? {
                      ...c,
                      referenceImageUrl: res.outputUrl,
                      referenceLocalPath: res.outputPath,
                      locked: true,
                    }
                  : c,
              ),
              assets: [
                {
                  id: takeId,
                  targetLockId: char.id,
                  kind: "character",
                  label: `NV · ${char.name}`,
                  prompt,
                  imageUrl: res.outputUrl!,
                  localPath: res.outputPath,
                  provider: dryRun ? "dzine-dryrun" : "dzine-live",
                  dzineJobId: res.id,
                  dzineModel: project.styleLock.dzineModel,
                  creditsUsed: dryRun ? 0 : res.creditsEstimated,
                  createdAt: new Date().toISOString(),
                  selected: true,
                },
                ...prev.assets.map((a) =>
                  a.targetLockId === char.id && a.kind === "character"
                    ? { ...a, selected: false }
                    : a,
                ),
              ],
              updatedAt: new Date().toISOString(),
            }));
            onNotify(`Đã tạo xong ảnh mẫu Dzine cho ${char.name}!`);
            return;
          }
          onNotify(`Dzine trả trạng thái "${res.state}", tạo thẻ khóa SVG thay thế.`);
        }
      }

      const svgUrl = createDemoStoryboardSvgDataUrl({
        title: char.name,
        subtitle: `${char.role} · ${char.appearance}`,
        actLabel: "CHARACTER LOCK",
        accentHex: char.color || "#e8a33d",
        ratio: project.styleLock.aspectRatio,
        badges: ["🔒 Character DNA", char.voiceGender === "female" ? "Giọng Nữ" : "Giọng Nam"],
      });

      const takeId = `asset-char-${Date.now()}`;
      onUpdateProject((prev) => ({
        ...prev,
        characters: prev.characters.map((c) =>
          c.id === char.id
            ? {
                ...c,
                referenceImageUrl: svgUrl,
                visualDnaPrompt: c.visualDnaPrompt || prompt,
              }
            : c,
        ),
        assets: [
          {
            id: takeId,
            targetLockId: char.id,
            kind: "character",
            label: `NV · ${char.name}`,
            prompt,
            imageUrl: svgUrl,
            provider: "demo-storyboard",
            createdAt: new Date().toISOString(),
            selected: true,
          },
          ...prev.assets.map((a) =>
            a.targetLockId === char.id && a.kind === "character"
              ? { ...a, selected: false }
              : a,
          ),
        ],
        updatedAt: new Date().toISOString(),
      }));
      onNotify(`Đã tạo thẻ mẫu nhân vật ${char.name}`);
    } finally {
      setBusyTargetId(null);
    }
  };

  const updateSetting = (id: string, patch: Partial<SettingLock>) => {
    onUpdateProject((prev) => ({
      ...prev,
      settings: prev.settings.map((s) => (s.id === id ? { ...s, ...patch } : s)),
      updatedAt: new Date().toISOString(),
    }));
  };

  const handleAddSetting = () => {
    const idx = project.settings.length + 1;
    const newSetting: SettingLock = {
      id: `set-${Date.now()}`,
      name: `Bối cảnh ${idx}`,
      description: "Không gian kiến trúc chi tiết có chiều sâu hậu cảnh",
      lighting: "Ánh sáng điện ảnh tương phản mềm, rim light ấm",
      palette: "Vàng hổ phách & xanh đen điện ảnh",
      visualDnaPrompt: "",
      locked: false,
    };
    newSetting.visualDnaPrompt = compileSettingPrompt(project, newSetting);
    onUpdateProject((prev) => ({
      ...prev,
      settings: [...prev.settings, newSetting],
      updatedAt: new Date().toISOString(),
    }));
    onNotify(`Đã thêm ${newSetting.name}`);
  };

  const handleRemoveSetting = (id: string) => {
    onUpdateProject((prev) => ({
      ...prev,
      settings: prev.settings.filter((s) => s.id !== id),
      scenes: prev.scenes.map((sc) =>
        sc.settingId === id ? { ...sc, settingId: undefined } : sc,
      ),
      updatedAt: new Date().toISOString(),
    }));
  };

  const handleGenerateSettingPreview = async (setting: SettingLock) => {
    const prompt = setting.visualDnaPrompt.trim() || compileSettingPrompt(project, setting);
    setBusyTargetId(setting.id);
    try {
      if (dzineStatus.online) {
        const sub = await submitDzineJob({
          prompt,
          modelName: project.styleLock.dzineModel,
          aspectRatio: project.styleLock.aspectRatio,
          resolution: project.styleLock.resolution,
          preset: project.styleLock.cinemaPreset,
          dryRun,
          maxCredits: 25,
        });
        if (sub.ok && sub.jobId) {
          onNotify(`Đang tạo ảnh mẫu Dzine ${dryRun ? "(Dry-Run)" : "(Live)"} cho bối cảnh ${setting.name}...`);
          const res = await waitForDzineJob(sub.jobId, { timeoutMs: 90000 });
          if (res.state === "done" && res.outputUrl) {
            const takeId = `asset-set-${Date.now()}`;
            onUpdateProject((prev) => ({
              ...prev,
              settings: prev.settings.map((s) =>
                s.id === setting.id
                  ? {
                      ...s,
                      referenceImageUrl: res.outputUrl,
                      referenceLocalPath: res.outputPath,
                      locked: true,
                    }
                  : s,
              ),
              assets: [
                {
                  id: takeId,
                  targetLockId: setting.id,
                  kind: "setting",
                  label: `BC · ${setting.name}`,
                  prompt,
                  imageUrl: res.outputUrl!,
                  localPath: res.outputPath,
                  provider: dryRun ? "dzine-dryrun" : "dzine-live",
                  dzineJobId: res.id,
                  dzineModel: project.styleLock.dzineModel,
                  creditsUsed: dryRun ? 0 : res.creditsEstimated,
                  createdAt: new Date().toISOString(),
                  selected: true,
                },
                ...prev.assets.map((a) =>
                  a.targetLockId === setting.id && a.kind === "setting"
                    ? { ...a, selected: false }
                    : a,
                ),
              ],
              updatedAt: new Date().toISOString(),
            }));
            onNotify(`Đã tạo xong ảnh bối cảnh ${setting.name}!`);
            return;
          }
        }
      }

      const svgUrl = createDemoStoryboardSvgDataUrl({
        title: setting.name,
        subtitle: `${setting.description} · ${setting.lighting}`,
        actLabel: "SETTING LOCK",
        accentHex: "#38bdf8",
        ratio: project.styleLock.aspectRatio,
        badges: ["🔒 Setting DNA", setting.palette],
      });

      const takeId = `asset-set-${Date.now()}`;
      onUpdateProject((prev) => ({
        ...prev,
        settings: prev.settings.map((s) =>
          s.id === setting.id
            ? {
                ...s,
                referenceImageUrl: svgUrl,
                visualDnaPrompt: s.visualDnaPrompt || prompt,
              }
            : s,
        ),
        assets: [
          {
            id: takeId,
            targetLockId: setting.id,
            kind: "setting",
            label: `BC · ${setting.name}`,
            prompt,
            imageUrl: svgUrl,
            provider: "demo-storyboard",
            createdAt: new Date().toISOString(),
            selected: true,
          },
          ...prev.assets.map((a) =>
            a.targetLockId === setting.id && a.kind === "setting"
              ? { ...a, selected: false }
              : a,
          ),
        ],
        updatedAt: new Date().toISOString(),
      }));
      onNotify(`Đã tạo thẻ mẫu bối cảnh ${setting.name}`);
    } finally {
      setBusyTargetId(null);
    }
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
      {/* Thanh hành động & thống kê Lock Bible */}
      <div className="as-card">
        <div className="as-card-header" style={{ flexWrap: "wrap" }}>
          <div className="as-chip-row">
            <span className={`as-lock-chip ${lockedChars > 0 ? "locked" : ""}`}>
              🔒 Nhân vật: {lockedChars}/{project.characters.length}
            </span>
            <span className={`as-lock-chip ${lockedSettings > 0 ? "setting" : ""}`}>
              🔒 Bối cảnh: {lockedSettings}/{project.settings.length}
            </span>
            <span className={`as-lock-chip ${project.styleLock.locked ? "style" : ""}`}>
              {project.styleLock.locked ? "🔒 Đã khóa Phong cách" : "🔓 Phong cách mở"}
            </span>
          </div>

          <div style={{ display: "flex", gap: 8, flexWrap: "wrap", alignItems: "center" }}>
            <div style={{ display: "flex", gap: 3, background: "var(--bg-inset)", padding: 2, borderRadius: 6, border: "1px solid var(--line)" }}>
              <button
                type="button"
                className={`as-btn as-btn-sm ${dryRun ? "as-btn-soft" : ""}`}
                style={{ border: "none" }}
                onClick={() => setDryRun(true)}
              >
                Dry-Run
              </button>
              <button
                type="button"
                className={`as-btn as-btn-sm ${!dryRun ? "as-btn-primary" : ""}`}
                style={{ border: "none" }}
                onClick={() => setDryRun(false)}
              >
                Dzine Live
              </button>
            </div>
            {onOpenVault && (
              <button
                type="button"
                className="as-btn as-btn-sm as-btn-soft"
                onClick={onOpenVault}
              >
                🏛 Lấy từ Kho
              </button>
            )}
            <button
              type="button"
              className="as-btn as-btn-primary"
              onClick={onAutoGenerateBible}
            >
              ✨ Agent tự thiết kế Lock Bible
            </button>
            <button
              type="button"
              className="as-btn as-btn-soft"
              onClick={onAdvanceStage}
            >
              Sang Kịch bản & Trường đoạn ›
            </button>
          </div>
        </div>

        <div className="as-subtabs">
          <button
            type="button"
            className={`as-subtab-btn${activeTab === "characters" ? " active" : ""}`}
            onClick={() => setActiveTab("characters")}
          >
            👤 Nhân vật ({project.characters.length})
          </button>
          <button
            type="button"
            className={`as-subtab-btn${activeTab === "settings" ? " active" : ""}`}
            onClick={() => setActiveTab("settings")}
          >
            🌆 Bối cảnh ({project.settings.length})
          </button>
          <button
            type="button"
            className={`as-subtab-btn${activeTab === "style" ? " active" : ""}`}
            onClick={() => setActiveTab("style")}
          >
            🎨 Phong cách & Camera
          </button>
        </div>
      </div>

      {/* TAB 1: NHÂN VẬT */}
      {activeTab === "characters" && (
        <div style={{ display: "flex", flexDirection: "column", gap: 14 }}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
            <span style={{ fontSize: 12.5, color: "var(--t3)" }}>
              Các nhân vật đã 🔒 Khóa sẽ được tự động chèn DNA ngoại hình nhất quán vào mọi câu lệnh ảnh cảnh quay.
            </span>
            <button type="button" className="as-btn as-btn-soft" onClick={handleAddCharacter}>
              + Thêm nhân vật
            </button>
          </div>

          {project.characters.length === 0 ? (
            <div className="as-card" style={{ textAlign: "center", padding: 28, color: "var(--t3)" }}>
              Chưa có nhân vật nào. Bấm <strong>"✨ Agent tự thiết kế Lock Bible"</strong> hoặc <strong>"+ Thêm nhân vật"</strong>.
            </div>
          ) : (
            <div className="as-grid-2">
              {project.characters.map((char) => (
                <div key={char.id} className="as-card">
                  <div className="as-card-header">
                    <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                      <span className="as-swatch" style={{ background: char.color }} />
                      <strong style={{ fontSize: 14.5 }}>{char.name || "Chưa đặt tên"}</strong>
                    </div>
                    <div style={{ display: "flex", gap: 6 }}>
                      <button
                        type="button"
                        className={`as-btn as-btn-sm ${char.locked ? "as-btn-ok" : ""}`}
                        onClick={() => updateCharacter(char.id, { locked: !char.locked })}
                      >
                        {char.locked ? "🔒 Đã khóa" : "🔓 Mở khóa"}
                      </button>
                      <button
                        type="button"
                        className="as-btn as-btn-sm as-btn-danger"
                        onClick={() => handleRemoveCharacter(char.id)}
                        title="Xóa nhân vật"
                      >
                        ✕
                      </button>
                    </div>
                  </div>

                  <div
                    className={`as-lock-preview${char.referenceImageUrl ? " zoomable" : ""}`}
                    onClick={() => {
                      if (char.referenceImageUrl && onOpenLightbox) {
                        onOpenLightbox({
                          url: char.referenceImageUrl,
                          title: char.name,
                          subtitle: `${char.role} · ${char.visualDnaPrompt || char.appearance}`,
                        });
                      }
                    }}
                    title={char.referenceImageUrl ? "Bấm để phóng to ảnh nhân vật" : undefined}
                  >
                    {char.referenceImageUrl ? (
                      <>
                        <img src={char.referenceImageUrl} alt={char.name} />
                        <span className="as-zoom-hint">🔍 Phóng to</span>
                      </>
                    ) : (
                      <span style={{ fontSize: 12, color: "var(--t4)" }}>
                        Chưa có ảnh tham chiếu — bấm "Tạo ảnh mẫu nhân vật"
                      </span>
                    )}
                  </div>

                  <div className="as-grid-2">
                    <div className="as-field">
                      <label className="as-label">Tên nhân vật</label>
                      <input
                        className="as-input"
                        value={char.name}
                        onChange={(e) => updateCharacter(char.id, { name: e.target.value })}
                      />
                    </div>
                    <div className="as-field">
                      <label className="as-label">Vai trò</label>
                      <input
                        className="as-input"
                        value={char.role}
                        onChange={(e) => updateCharacter(char.id, { role: e.target.value })}
                      />
                    </div>
                  </div>

                  <div className="as-field">
                    <label className="as-label">Ngoại hình & Gương mặt</label>
                    <input
                      className="as-input"
                      value={char.appearance}
                      onChange={(e) => updateCharacter(char.id, { appearance: e.target.value })}
                    />
                  </div>

                  <div className="as-field">
                    <label className="as-label">Trang phục đặc trưng</label>
                    <input
                      className="as-input"
                      value={char.outfit}
                      onChange={(e) => updateCharacter(char.id, { outfit: e.target.value })}
                    />
                  </div>

                  <div className="as-grid-2">
                    <div className="as-field">
                      <label className="as-label">Giọng đọc & Voice ID</label>
                      <div style={{ display: "flex", gap: 6 }}>
                        <select
                          className="as-select"
                          style={{ width: 96 }}
                          value={char.voiceGender}
                          onChange={(e) => {
                            const g = e.target.value === "female" ? "female" : "male";
                            updateCharacter(char.id, {
                              voiceGender: g,
                              voiceId: g === "female" ? "kokoro:vi_female" : "kokoro:vi_male",
                            });
                          }}
                        >
                          <option value="male">Nam</option>
                          <option value="female">Nữ</option>
                        </select>
                        <input
                          className="as-input as-mono"
                          value={char.voiceId}
                          onChange={(e) => updateCharacter(char.id, { voiceId: e.target.value })}
                        />
                      </div>
                    </div>

                    <div className="as-field">
                      <label className="as-label">Màu đại diện Timeline</label>
                      <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                        <input
                          type="color"
                          value={char.color}
                          onChange={(e) => updateCharacter(char.id, { color: e.target.value })}
                          style={{
                            width: 34,
                            height: 32,
                            border: "1px solid var(--line)",
                            borderRadius: 6,
                            background: "transparent",
                            padding: 2,
                            cursor: "pointer",
                          }}
                        />
                        {COLOR_SWATCHES.map((sw) => (
                          <button
                            key={sw}
                            type="button"
                            className="as-swatch"
                            style={{
                              background: sw,
                              outline: char.color === sw ? "2px solid var(--t1)" : "none",
                            }}
                            onClick={() => updateCharacter(char.id, { color: sw })}
                            title={sw}
                          />
                        ))}
                      </div>
                    </div>
                  </div>

                  <div className="as-field">
                    <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                      <label className="as-label">Visual DNA Prompt (khóa tạo ảnh)</label>
                      <button
                        type="button"
                        className="as-btn as-btn-sm"
                        onClick={() =>
                          updateCharacter(char.id, {
                            visualDnaPrompt: compileCharacterPrompt(project, char),
                          })
                        }
                      >
                        ↻ Tổng hợp DNA
                      </button>
                    </div>
                    <textarea
                      className="as-textarea as-mono"
                      rows={2}
                      value={char.visualDnaPrompt}
                      onChange={(e) => updateCharacter(char.id, { visualDnaPrompt: e.target.value })}
                    />
                  </div>

                  <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                    <button
                      type="button"
                      className="as-btn as-btn-soft"
                      style={{ flex: 1 }}
                      disabled={busyTargetId === char.id}
                      onClick={() => void handleGenerateCharacterPreview(char)}
                    >
                      {busyTargetId === char.id
                        ? "⏳ Đang tạo ảnh mẫu..."
                        : dzineStatus.online
                        ? "🎨 Tạo ảnh mẫu nhân vật (Dzine)"
                        : "🎨 Tạo ảnh mẫu nhân vật"}
                    </button>
                    {onSaveCharacterToVault && (
                      <button
                        type="button"
                        className="as-btn"
                        onClick={() => onSaveCharacterToVault(char)}
                        title="Lưu nhân vật này vào Kho toàn cục để tái sử dụng"
                      >
                        💾 Lưu vào Kho
                      </button>
                    )}
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      )}

      {/* TAB 2: BỐI CẢNH */}
      {activeTab === "settings" && (
        <div style={{ display: "flex", flexDirection: "column", gap: 14 }}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
            <span style={{ fontSize: 12.5, color: "var(--t3)" }}>
              Khóa ánh sáng, bảng màu và kiến trúc bối cảnh giúp các cảnh quay liền mạch không bị trôi phong cách.
            </span>
            <button type="button" className="as-btn as-btn-soft" onClick={handleAddSetting}>
              + Thêm bối cảnh
            </button>
          </div>

          {project.settings.length === 0 ? (
            <div className="as-card" style={{ textAlign: "center", padding: 28, color: "var(--t3)" }}>
              Chưa có bối cảnh nào. Hãy bấm <strong>"+ Thêm bối cảnh"</strong> hoặc để Agent thiết kế Lock Bible.
            </div>
          ) : (
            <div className="as-grid-2">
              {project.settings.map((setting) => (
                <div key={setting.id} className="as-card">
                  <div className="as-card-header">
                    <strong style={{ fontSize: 14.5 }}>🌆 {setting.name || "Bối cảnh mới"}</strong>
                    <div style={{ display: "flex", gap: 6 }}>
                      <button
                        type="button"
                        className={`as-btn as-btn-sm ${setting.locked ? "as-btn-ok" : ""}`}
                        onClick={() => updateSetting(setting.id, { locked: !setting.locked })}
                      >
                        {setting.locked ? "🔒 Đã khóa" : "🔓 Mở khóa"}
                      </button>
                      <button
                        type="button"
                        className="as-btn as-btn-sm as-btn-danger"
                        onClick={() => handleRemoveSetting(setting.id)}
                        title="Xóa bối cảnh"
                      >
                        ✕
                      </button>
                    </div>
                  </div>

                  <div
                    className={`as-lock-preview${setting.referenceImageUrl ? " zoomable" : ""}`}
                    onClick={() => {
                      if (setting.referenceImageUrl && onOpenLightbox) {
                        onOpenLightbox({
                          url: setting.referenceImageUrl,
                          title: setting.name,
                          subtitle: `${setting.lighting} · ${setting.visualDnaPrompt}`,
                        });
                      }
                    }}
                    title={setting.referenceImageUrl ? "Bấm để phóng to ảnh bối cảnh" : undefined}
                  >
                    {setting.referenceImageUrl ? (
                      <>
                        <img src={setting.referenceImageUrl} alt={setting.name} />
                        <span className="as-zoom-hint">🔍 Phóng to</span>
                      </>
                    ) : (
                      <span style={{ fontSize: 12, color: "var(--t4)" }}>
                        Chưa có ảnh tham chiếu bối cảnh
                      </span>
                    )}
                  </div>

                  <div className="as-field">
                    <label className="as-label">Tên bối cảnh</label>
                    <input
                      className="as-input"
                      value={setting.name}
                      onChange={(e) => updateSetting(setting.id, { name: e.target.value })}
                    />
                  </div>

                  <div className="as-field">
                    <label className="as-label">Mô tả không gian & Chi tiết</label>
                    <textarea
                      className="as-textarea"
                      rows={2}
                      value={setting.description}
                      onChange={(e) => updateSetting(setting.id, { description: e.target.value })}
                    />
                  </div>

                  <div className="as-grid-2">
                    <div className="as-field">
                      <label className="as-label">Ánh sáng (Lighting)</label>
                      <input
                        className="as-input"
                        value={setting.lighting}
                        onChange={(e) => updateSetting(setting.id, { lighting: e.target.value })}
                      />
                    </div>
                    <div className="as-field">
                      <label className="as-label">Bảng màu (Color Palette)</label>
                      <input
                        className="as-input"
                        value={setting.palette}
                        onChange={(e) => updateSetting(setting.id, { palette: e.target.value })}
                      />
                    </div>
                  </div>

                  <div className="as-field">
                    <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                      <label className="as-label">Visual DNA Prompt</label>
                      <button
                        type="button"
                        className="as-btn as-btn-sm"
                        onClick={() =>
                          updateSetting(setting.id, {
                            visualDnaPrompt: compileSettingPrompt(project, setting),
                          })
                        }
                      >
                        ↻ Tổng hợp DNA
                      </button>
                    </div>
                    <textarea
                      className="as-textarea as-mono"
                      rows={2}
                      value={setting.visualDnaPrompt}
                      onChange={(e) => updateSetting(setting.id, { visualDnaPrompt: e.target.value })}
                    />
                  </div>

                  <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                    <button
                      type="button"
                      className="as-btn as-btn-soft"
                      style={{ flex: 1 }}
                      disabled={busyTargetId === setting.id}
                      onClick={() => void handleGenerateSettingPreview(setting)}
                    >
                      {busyTargetId === setting.id
                        ? "⏳ Đang tạo ảnh bối cảnh..."
                        : "🎨 Tạo ảnh mẫu bối cảnh"}
                    </button>
                    {onSaveSettingToVault && (
                      <button
                        type="button"
                        className="as-btn"
                        onClick={() => onSaveSettingToVault(setting)}
                        title="Lưu bối cảnh này vào Kho toàn cục để tái sử dụng"
                      >
                        💾 Lưu vào Kho
                      </button>
                    )}
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      )}

      {/* TAB 3: PHONG CÁCH & CAMERA */}
      {activeTab === "style" && (
        <div className="as-card">
          <div className="as-card-header">
            <h3 className="as-card-title">🎨 Phong cách Thị giác & Thông số Dzine</h3>
            <button
              type="button"
              className={`as-btn as-btn-sm ${project.styleLock.locked ? "as-btn-ok" : ""}`}
              onClick={() =>
                onUpdateProject((prev) => ({
                  ...prev,
                  styleLock: { ...prev.styleLock, locked: !prev.styleLock.locked },
                  updatedAt: new Date().toISOString(),
                }))
              }
            >
              {project.styleLock.locked ? "🔒 Đã khóa Phong Cách" : "🔓 Mở khóa Phong Cách"}
            </button>
          </div>

          <div className="as-grid-2">
            <div className="as-field">
              <label className="as-label">Tên phong cách chủ đạo</label>
              <input
                className="as-input"
                value={project.styleLock.styleName}
                onChange={(e) =>
                  onUpdateProject((prev) => ({
                    ...prev,
                    styleLock: { ...prev.styleLock, styleName: e.target.value },
                    updatedAt: new Date().toISOString(),
                  }))
                }
              />
            </div>

            <div className="as-field">
              <label className="as-label">Model Dzine mặc định</label>
              <select
                className="as-select"
                value={project.styleLock.dzineModel}
                onChange={(e) =>
                  onUpdateProject((prev) => ({
                    ...prev,
                    styleLock: { ...prev.styleLock, dzineModel: e.target.value },
                    updatedAt: new Date().toISOString(),
                  }))
                }
              >
                {DZINE_RECOMMENDED_MODELS.map((m) => (
                  <option key={m.id} value={m.id}>
                    {m.label} (~{m.approxCredits} cr · {m.bestFor})
                  </option>
                ))}
              </select>
            </div>
          </div>

          <div className="as-grid-3">
            <div className="as-field">
              <label className="as-label">Cinema Preset</label>
              <select
                className="as-select"
                value={project.styleLock.cinemaPreset}
                onChange={(e) =>
                  onUpdateProject((prev) => ({
                    ...prev,
                    styleLock: { ...prev.styleLock, cinemaPreset: e.target.value },
                    updatedAt: new Date().toISOString(),
                  }))
                }
              >
                {DZINE_CINEMA_PRESETS.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.label}
                  </option>
                ))}
              </select>
            </div>

            <div className="as-field">
              <label className="as-label">Tỷ lệ khung hình</label>
              <select
                className="as-select"
                value={project.styleLock.aspectRatio}
                onChange={(e) =>
                  onUpdateProject((prev) => ({
                    ...prev,
                    styleLock: {
                      ...prev.styleLock,
                      aspectRatio: e.target.value as AspectRatioId,
                    },
                    updatedAt: new Date().toISOString(),
                  }))
                }
              >
                {ASPECT_RATIOS.map((r) => (
                  <option key={r} value={r}>
                    {r}
                  </option>
                ))}
              </select>
            </div>

            <div className="as-field">
              <label className="as-label">Độ phân giải xuất ảnh</label>
              <select
                className="as-select"
                value={project.styleLock.resolution}
                onChange={(e) =>
                  onUpdateProject((prev) => ({
                    ...prev,
                    styleLock: {
                      ...prev.styleLock,
                      resolution: e.target.value === "2K" ? "2K" : "1K",
                    },
                    updatedAt: new Date().toISOString(),
                  }))
                }
              >
                <option value="1K">1K (Nhanh, tiết kiệm credit)</option>
                <option value="2K">2K (Chi tiết cao)</option>
              </select>
            </div>
          </div>

          <div className="as-field">
            <label className="as-label">Phong cách ống kính & Ánh sáng (Camera Style)</label>
            <input
              className="as-input"
              value={project.styleLock.cameraStyle}
              onChange={(e) =>
                onUpdateProject((prev) => ({
                  ...prev,
                  styleLock: { ...prev.styleLock, cameraStyle: e.target.value },
                  updatedAt: new Date().toISOString(),
                }))
              }
            />
          </div>

          <div className="as-field">
            <label className="as-label">Negative Prompt (Các yếu tố cần tránh)</label>
            <textarea
              className="as-textarea as-mono"
              rows={2}
              value={project.styleLock.negativePrompt}
              onChange={(e) =>
                onUpdateProject((prev) => ({
                  ...prev,
                  styleLock: { ...prev.styleLock, negativePrompt: e.target.value },
                  updatedAt: new Date().toISOString(),
                }))
              }
            />
          </div>
        </div>
      )}
    </div>
  );
};
