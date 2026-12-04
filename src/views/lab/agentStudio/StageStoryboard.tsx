import React, { useEffect, useMemo, useRef, useState } from "react";
import {
  BgmPreviewController,
  NarrationPreviewController,
  loadStudioVoices,
} from "./audioPreviewPlayer";
import {
  BGM_PRESET_CATALOG,
  STUDIO_FALLBACK_VOICES,
  buildDuckingSvgPath,
  computeProjectAudioMix,
  getBgmPresetOption,
  type StudioVoiceOption,
} from "./audioStudioBridge";
import { CAMERA_MOVE_LABELS, TRANSITION_LABELS } from "./openMontagePresets";
import { compileScenePrompt, createDemoStoryboardSvgDataUrl } from "./promptCompiler";
import type {
  AgentVideoProject,
  AudioPlan,
  BgmPresetId,
  CameraMoveId,
  SceneShot,
} from "./types";

interface StageStoryboardProps {
  project: AgentVideoProject;
  onUpdateProject: (updater: (prev: AgentVideoProject) => AgentVideoProject) => void;
  onAdvanceStage: () => void;
  onNotify: (msg: string) => void;
}

function kenBurnsClass(move: CameraMoveId): string {
  switch (move) {
    case "dolly-in":
      return "as-kb-dolly-in";
    case "dolly-out":
      return "as-kb-dolly-out";
    case "pan-left":
      return "as-kb-pan-left";
    case "pan-right":
      return "as-kb-pan-right";
    case "aerial":
      return "as-kb-aerial";
    case "tracking":
      return "as-kb-tracking";
    case "static":
    default:
      return "as-kb-static";
  }
}

function formatClock(sec: number): string {
  const s = Math.max(0, Math.floor(sec));
  const m = Math.floor(s / 60);
  const r = s % 60;
  return `${String(m).padStart(2, "0")}:${String(r).padStart(2, "0")}`;
}

export const StageStoryboard: React.FC<StageStoryboardProps> = ({
  project,
  onUpdateProject,
  onAdvanceStage,
  onNotify,
}) => {
  const [activeIndex, setActiveIndex] = useState<number>(0);
  const [isPlaying, setIsPlaying] = useState<boolean>(false);
  const [shotElapsed, setShotElapsed] = useState<number>(0);
  const [studioVoices, setStudioVoices] = useState<StudioVoiceOption[]>(
    STUDIO_FALLBACK_VOICES,
  );
  const [isTestingBgm, setIsTestingBgm] = useState<boolean>(false);
  const narrationCtrlRef = useRef<NarrationPreviewController | null>(null);
  const bgmCtrlRef = useRef<BgmPreviewController | null>(null);
  const bgmFileInputRef = useRef<HTMLInputElement | null>(null);

  if (!narrationCtrlRef.current) {
    narrationCtrlRef.current = new NarrationPreviewController();
  }
  if (!bgmCtrlRef.current) {
    bgmCtrlRef.current = new BgmPreviewController();
  }

  useEffect(() => {
    let cancelled = false;
    void loadStudioVoices().then((voices) => {
      if (!cancelled && voices.length > 0) {
        setStudioVoices(voices);
      }
    });
    return () => {
      cancelled = true;
      narrationCtrlRef.current?.stop();
      bgmCtrlRef.current?.stop();
    };
  }, []);

  const audioMix = useMemo(() => computeProjectAudioMix(project), [project]);
  const audioPlan = audioMix.plan;

  const updateAudioPlan = (patch: Partial<AudioPlan>) => {
    onUpdateProject((prev) => ({
      ...prev,
      audioPlan: {
        ...computeProjectAudioMix(prev).plan,
        ...patch,
      },
      updatedAt: new Date().toISOString(),
    }));
  };

  const scenes = project.scenes;
  const safeIdx = scenes.length === 0 ? 0 : Math.min(activeIndex, scenes.length - 1);
  const activeScene: SceneShot | undefined = scenes[safeIdx];

  const totalDuration = useMemo(
    () => scenes.reduce((acc, s) => acc + Math.max(1, s.durationSec), 0),
    [scenes],
  );

  const elapsedTotal = useMemo(() => {
    let t = 0;
    for (let i = 0; i < safeIdx; i++) {
      t += Math.max(1, scenes[i].durationSec);
    }
    return t + shotElapsed;
  }, [scenes, safeIdx, shotElapsed]);

  useEffect(() => {
    if (!isPlaying || scenes.length === 0) return;
    const currentDur = Math.max(1, scenes[safeIdx]?.durationSec ?? 5);
    const timer = window.setInterval(() => {
      setShotElapsed((prev) => {
        const next = prev + 0.25;
        if (next >= currentDur) {
          if (safeIdx + 1 < scenes.length) {
            setActiveIndex(safeIdx + 1);
            return 0;
          }
          setIsPlaying(false);
          return 0;
        }
        return next;
      });
    }, 250);
    return () => window.clearInterval(timer);
  }, [isPlaying, safeIdx, scenes]);

  // Sync live Narration TTS + BGM Smart Ducking during draft playback
  useEffect(() => {
    const narration = narrationCtrlRef.current;
    const bgm = bgmCtrlRef.current;
    if (!narration || !bgm) return;

    if (!isPlaying || scenes.length === 0) {
      narration.stop();
      if (isTestingBgm) {
        if (audioPlan.bgmEnabled && audioPlan.bgmPresetId !== "none") {
          bgm.start({
            presetId: audioPlan.bgmPresetId,
            customUrl: audioPlan.bgmCustomUrl,
            initialGain: audioPlan.bgmVolume,
          });
        } else {
          bgm.stop();
          setIsTestingBgm(false);
        }
      } else {
        bgm.stop();
      }
      return;
    }

    if (audioPlan.bgmEnabled && audioPlan.bgmPresetId !== "none") {
      bgm.start({
        presetId: audioPlan.bgmPresetId,
        customUrl: audioPlan.bgmCustomUrl,
        initialGain: audioMix.bgmGainAt(elapsedTotal),
      });
    } else {
      bgm.stop();
    }
  }, [
    isPlaying,
    isTestingBgm,
    audioPlan.bgmEnabled,
    audioPlan.bgmPresetId,
    audioPlan.bgmCustomUrl,
    scenes.length,
    audioMix,
    elapsedTotal,
  ]);

  useEffect(() => {
    const narration = narrationCtrlRef.current;
    if (!narration) return;
    if (!isPlaying || !audioPlan.narrationEnabled) {
      return;
    }
    const sc = scenes[safeIdx];
    if (!sc?.dialogue?.trim()) return;
    const spk = project.characters.find((c) => c.id === sc.speakerId);
    void narration.speakLine({
      text: sc.dialogue,
      voiceId: spk?.voiceId || audioPlan.narratorVoiceId,
      rate: audioPlan.speechRate,
      volume: audioPlan.narrationVolume,
    });
  }, [
    isPlaying,
    safeIdx,
    scenes,
    audioPlan.narrationEnabled,
    audioPlan.narratorVoiceId,
    audioPlan.speechRate,
    audioPlan.narrationVolume,
    project.characters,
  ]);

  const handleTestActiveNarration = async () => {
    if (!activeScene?.dialogue?.trim()) {
      onNotify("Cảnh hiện tại chưa có lời thoại / lời bình để nghe thử.");
      return;
    }
    const spk = project.characters.find((c) => c.id === activeScene.speakerId);
    const mode = await narrationCtrlRef.current?.speakLine({
      text: activeScene.dialogue,
      voiceId: spk?.voiceId || audioPlan.narratorVoiceId,
      rate: audioPlan.speechRate,
      volume: audioPlan.narrationVolume,
    });
    if (mode === "studio-tts") {
      onNotify(`🎙 Đang phát thử lời bình qua Sublix Studio TTS (${audioPlan.narratorVoiceId})`);
    } else if (mode === "web-speech") {
      onNotify("🎙 Đang phát thử lời bình qua giọng đọc trình duyệt (Web Speech)");
    } else {
      onNotify("Trình duyệt hiện tại không hỗ trợ phát giọng nói thử.");
    }
  };

  const handleToggleTestBgm = () => {
    const bgm = bgmCtrlRef.current;
    if (!bgm) return;
    if (isTestingBgm) {
      bgm.stop();
      setIsTestingBgm(false);
      return;
    }
    if (!audioPlan.bgmEnabled || audioPlan.bgmPresetId === "none") {
      onNotify("Hãy bật Nhạc nền và chọn 1 bản phối trước khi nghe thử.");
      return;
    }
    setIsTestingBgm(true);
    bgm.start({
      presetId: audioPlan.bgmPresetId,
      customUrl: audioPlan.bgmCustomUrl,
      initialGain: audioPlan.bgmVolume,
    });
    onNotify(`🎵 Đang nghe thử nhạc nền: ${audioPlan.bgmLabel}`);
  };

  const handlePickCustomBgm = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const url = URL.createObjectURL(file);
    updateAudioPlan({
      bgmEnabled: true,
      bgmPresetId: "custom-file",
      bgmLabel: file.name,
      bgmCustomUrl: url,
    });
    onNotify(`🎵 Đã nạp file nhạc nền "${file.name}" vào dự án!`);
    e.target.value = "";
  };

  const resolveSceneImage = (scene: SceneShot, idx: number): string => {
    const asset =
      project.assets.find((a) => a.id === scene.selectedAssetId) ??
      project.assets.find((a) => a.kind === "shot" && a.sceneId === scene.id && a.selected);
    if (asset) return asset.imageUrl;

    const speaker = project.characters.find((c) => c.id === scene.speakerId);
    const compiled = compileScenePrompt(project, scene);
    return createDemoStoryboardSvgDataUrl({
      title: scene.title,
      subtitle: scene.dialogue || scene.visualAction,
      actLabel: scene.actTitle,
      accentHex: speaker?.color || "#e8a33d",
      ratio: project.styleLock.aspectRatio,
      badges: compiled.appliedLocks.map((l) => `🔒 ${l.label}`),
      cameraMove: CAMERA_MOVE_LABELS[scene.cameraMove],
      sceneIndex: idx + 1,
    });
  };

  const resolveSpeaker = (speakerId: string) => {
    const char = project.characters.find((c) => c.id === speakerId);
    if (char) return { name: char.name, color: char.color };
    return { name: "Người Dẫn Chuyện", color: "#e8a33d" };
  };

  const toggleSceneApproval = (sceneId: string) => {
    onUpdateProject((prev) => ({
      ...prev,
      scenes: prev.scenes.map((sc) =>
        sc.id === sceneId ? { ...sc, approved: !sc.approved } : sc,
      ),
      updatedAt: new Date().toISOString(),
    }));
  };

  const approveAllScenes = () => {
    onUpdateProject((prev) => ({
      ...prev,
      scenes: prev.scenes.map((sc) => ({ ...sc, approved: true })),
      updatedAt: new Date().toISOString(),
    }));
    onNotify("Đã duyệt toàn bộ các trường đoạn Storyboard!");
  };

  const approvedCount = scenes.filter((s) => s.approved).length;

  if (scenes.length === 0) {
    return (
      <div className="as-card" style={{ textAlign: "center", padding: 36, color: "var(--t3)" }}>
        Chưa có trường đoạn nào để trình chiếu Storyboard. Hãy quay lại Bước 3 (Kịch bản) hoặc dùng <strong>Auto-Flow</strong> ở bảng bên phải.
      </div>
    );
  }

  const activeSpeaker = activeScene ? resolveSpeaker(activeScene.speakerId) : null;

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 18 }}>
      {/* Video 30s Da Dung That (Dzine Character-Lock + FFmpeg) */}
      {project.demoVideoUrl && (
        <div className="as-card" style={{ borderColor: "var(--ac-br)" }}>
          <div className="as-card-header" style={{ flexWrap: "wrap" }}>
            <div>
              <h3 className="as-card-title">
                🎬 Video Mẫu 30s Đã Dựng Thật (Nhân vật & Bối cảnh Đồng nhất)
              </h3>
              <p style={{ margin: "4px 0 0", fontSize: 12, color: "var(--t3)" }}>
                {project.demoVideoLabel ||
                  "Dựng bằng Dzine Nano Banana 2.1 khóa tạo hình nhân vật + Ken Burns + chuyển cảnh mờ + phụ đề Việt + nhạc nền FFmpeg."}
              </p>
            </div>
            <div className="as-chip-row">
              <span className="as-badge ok">30.0s · 1280×720 MP4</span>
              <span className="as-badge accent">100% Dzine Character Lock</span>
            </div>
          </div>

          <div className="as-player-stage" style={{ maxHeight: 420 }}>
            <video
              key={project.demoVideoUrl}
              src={project.demoVideoUrl}
              controls
              playsInline
              preload="metadata"
              style={{ width: "100%", height: "100%", objectFit: "contain", background: "#050505", display: "block" }}
            />
          </div>
        </div>
      )}

      {/* Mini Storyboard Video Player */}
      <div className="as-card">
        <div className="as-card-header">
          <h3 className="as-card-title">📽 Trình Chiếu Nháp (Ken Burns Motion + Phụ Đề)</h3>
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <span className={`as-badge ${approvedCount === scenes.length ? "ok" : "accent"}`}>
              Đã duyệt: {approvedCount}/{scenes.length} cảnh
            </span>
            <button type="button" className="as-btn as-btn-sm as-btn-ok" onClick={approveAllScenes}>
              ✅ Duyệt tất cả cảnh
            </button>
          </div>
        </div>

        {activeScene && (
          <>
            <div className="as-player-stage">
              <img
                key={activeScene.id}
                src={resolveSceneImage(activeScene, safeIdx)}
                alt={activeScene.title}
                className={`as-player-media ${kenBurnsClass(activeScene.cameraMove)}${
                  isPlaying ? "" : " as-kb-paused"
                }`}
              />

              <div className="as-player-hud-top">
                <span className="as-badge accent">
                  Cảnh {safeIdx + 1}/{scenes.length} · {activeScene.actTitle}
                </span>
                <span className="as-badge">
                  🎥 {CAMERA_MOVE_LABELS[activeScene.cameraMove]} ·{" "}
                  {TRANSITION_LABELS[activeScene.transition]}
                </span>
              </div>

              {activeScene.dialogue && (
                <div className="as-player-subtitle">
                  {activeSpeaker && (
                    <span style={{ color: activeSpeaker.color, fontWeight: 800, marginRight: 8 }}>
                      [{activeSpeaker.name}]:
                    </span>
                  )}
                  <span>{activeScene.dialogue}</span>
                </div>
              )}
            </div>

            <div className="as-player-controls">
              <div className="as-scrubber-bar" role="group" aria-label="Thanh tua storyboard">
                {scenes.map((sc, idx) => (
                  <button
                    key={sc.id}
                    type="button"
                    style={{ flex: Math.max(1, sc.durationSec) }}
                    className={`as-scrubber-seg${idx === safeIdx ? " active" : ""}${
                      sc.approved ? " approved" : ""
                    }`}
                    title={`#${idx + 1} ${sc.title} (${sc.durationSec}s)`}
                    onClick={() => {
                      setActiveIndex(idx);
                      setShotElapsed(0);
                    }}
                  />
                ))}
              </div>

              <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 12, flexWrap: "wrap" }}>
                <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                  <button
                    type="button"
                    className="as-btn as-btn-sm"
                    onClick={() => {
                      setActiveIndex((p) => Math.max(0, p - 1));
                      setShotElapsed(0);
                    }}
                    disabled={safeIdx === 0}
                  >
                    ⏮ Cảnh trước
                  </button>
                  <button
                    type="button"
                    className="as-btn as-btn-primary"
                    onClick={() => setIsPlaying((p) => !p)}
                  >
                    {isPlaying ? "⏸ Tạm dừng" : "▶ Phát nháp"}
                  </button>
                  <button
                    type="button"
                    className="as-btn as-btn-sm"
                    onClick={() => {
                      setActiveIndex((p) => Math.min(scenes.length - 1, p + 1));
                      setShotElapsed(0);
                    }}
                    disabled={safeIdx >= scenes.length - 1}
                  >
                    Cảnh sau ⏭
                  </button>
                </div>

                <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                  <span className="as-mono" style={{ color: "var(--t2)" }}>
                    {formatClock(elapsedTotal)} / {formatClock(totalDuration)}
                  </span>
                  <button
                    type="button"
                    className="as-btn as-btn-soft"
                    onClick={onAdvanceStage}
                  >
                    Sang Nhập Timeline Studio ›
                  </button>
                </div>
              </div>
            </div>
          </>
        )}
      </div>

      {/* Sublix Studio Audio Mixer: Narration TTS + BGM + Smart Ducking */}
      <div className="as-card as-audio-mixer-card">
        <div className="as-card-header" style={{ flexWrap: "wrap" }}>
          <div>
            <h3 className="as-card-title">🎛 Hòa Âm Lời Bình & Nhạc Nền (Sublix Studio Audio)</h3>
            <p className="as-card-sub">
              Tái sử dụng giọng đọc TTS & bộ Smart Ducking của Sublix Studio (tự hạ nhạc nền khi có lời bình).
            </p>
          </div>
          <span className={`as-badge ${audioPlan.smartDucking ? "ok" : "accent"}`}>
            {audioPlan.smartDucking ? "Smart Ducking BẬT" : "Ducking TẮT"}
          </span>
        </div>

        <div className="as-grid-2">
          {/* Cột Lời bình */}
          <div className="as-audio-subcard">
            <div className="as-card-header">
              <label className="as-audio-check">
                <input
                  type="checkbox"
                  checked={audioPlan.narrationEnabled}
                  onChange={(e) => updateAudioPlan({ narrationEnabled: e.target.checked })}
                />
                <strong>🎙 Lời bình & Giọng đọc Studio</strong>
              </label>
              <button
                type="button"
                className="as-btn as-btn-xs as-btn-soft"
                onClick={() => void handleTestActiveNarration()}
                disabled={!audioPlan.narrationEnabled || !activeScene?.dialogue}
              >
                🔊 Nghe thử câu #{safeIdx + 1}
              </button>
            </div>

            <div className="as-field">
              <label className="as-label" htmlFor="as-narrator-voice">
                Giọng Người Dẫn Chuyện mặc định (đồng bộ sang Studio)
              </label>
              <select
                id="as-narrator-voice"
                className="as-select"
                value={audioPlan.narratorVoiceId}
                onChange={(e) => updateAudioPlan({ narratorVoiceId: e.target.value })}
              >
                {studioVoices.map((v) => (
                  <option key={v.id} value={v.id}>
                    {v.name}
                  </option>
                ))}
              </select>
            </div>

            <div className="as-grid-2">
              <div className="as-field">
                <label className="as-label">
                  Tốc độ đọc: {audioPlan.speechRate.toFixed(2)}x
                </label>
                <input
                  type="range"
                  min={0.75}
                  max={1.35}
                  step={0.05}
                  value={audioPlan.speechRate}
                  onChange={(e) =>
                    updateAudioPlan({ speechRate: Number.parseFloat(e.target.value) })
                  }
                />
              </div>

              <div className="as-field">
                <label className="as-label">
                  Âm lượng lời bình: {Math.round(audioPlan.narrationVolume * 100)}%
                </label>
                <input
                  type="range"
                  min={0.2}
                  max={1.0}
                  step={0.05}
                  value={audioPlan.narrationVolume}
                  onChange={(e) =>
                    updateAudioPlan({ narrationVolume: Number.parseFloat(e.target.value) })
                  }
                />
              </div>
            </div>
          </div>

          {/* Cột Nhạc nền & Smart Ducking */}
          <div className="as-audio-subcard">
            <div className="as-card-header" style={{ flexWrap: "wrap" }}>
              <label className="as-audio-check">
                <input
                  type="checkbox"
                  checked={audioPlan.bgmEnabled}
                  onChange={(e) => updateAudioPlan({ bgmEnabled: e.target.checked })}
                />
                <strong>🎵 Nhạc nền (BGM)</strong>
              </label>
              <div style={{ display: "flex", gap: 6 }}>
                <button
                  type="button"
                  className={`as-btn as-btn-xs${isTestingBgm ? " as-btn-primary" : ""}`}
                  onClick={handleToggleTestBgm}
                >
                  {isTestingBgm ? "⏹ Dừng nhạc" : "🔊 Nghe thử nền"}
                </button>
                <button
                  type="button"
                  className="as-btn as-btn-xs"
                  onClick={() => bgmFileInputRef.current?.click()}
                >
                  📁 Chọn file MP3/WAV
                </button>
                <input
                  ref={bgmFileInputRef}
                  type="file"
                  accept="audio/*"
                  style={{ display: "none" }}
                  onChange={handlePickCustomBgm}
                />
              </div>
            </div>

            <div className="as-field">
              <label className="as-label" htmlFor="as-bgm-preset">
                Nhạc nền theo không khí phim
              </label>
              <select
                id="as-bgm-preset"
                className="as-select"
                value={audioPlan.bgmPresetId}
                onChange={(e) => {
                  const id = e.target.value as BgmPresetId;
                  const opt = getBgmPresetOption(id);
                  updateAudioPlan({
                    bgmEnabled: id !== "none",
                    bgmPresetId: id,
                    bgmLabel:
                      id === "custom-file" && audioPlan.bgmCustomUrl
                        ? audioPlan.bgmLabel
                        : opt.label,
                  });
                }}
              >
                {BGM_PRESET_CATALOG.map((opt) => (
                  <option key={opt.id} value={opt.id}>
                    {opt.label}
                  </option>
                ))}
              </select>
            </div>

            <div className="as-grid-2">
              <div className="as-field">
                <label className="as-label">
                  Âm lượng nền gốc: {Math.round(audioPlan.bgmVolume * 100)}%
                </label>
                <input
                  type="range"
                  min={0.05}
                  max={1.0}
                  step={0.05}
                  value={audioPlan.bgmVolume}
                  onChange={(e) =>
                    updateAudioPlan({ bgmVolume: Number.parseFloat(e.target.value) })
                  }
                />
              </div>

              <div className="as-field">
                <label className="as-audio-check" style={{ marginBottom: 4 }}>
                  <input
                    type="checkbox"
                    checked={audioPlan.smartDucking}
                    onChange={(e) => updateAudioPlan({ smartDucking: e.target.checked })}
                  />
                  <span className="as-label">
                    Smart Ducking còn {Math.round(audioPlan.duckLevel * 100)}%
                  </span>
                </label>
                <input
                  type="range"
                  min={0.05}
                  max={0.6}
                  step={0.05}
                  disabled={!audioPlan.smartDucking}
                  value={audioPlan.duckLevel}
                  onChange={(e) =>
                    updateAudioPlan({ duckLevel: Number.parseFloat(e.target.value) })
                  }
                />
              </div>
            </div>

            <div className="as-ducking-preview">
              <div style={{ fontSize: 10.5, color: "var(--t3)", marginBottom: 4 }}>
                Đường cong Smart Ducking thực tế ({audioMix.duckingBreakpoints.length} điểm gãy):
              </div>
              <svg
                className="as-ducking-svg-card"
                viewBox="0 0 300 28"
                preserveAspectRatio="none"
              >
                <polyline
                  fill="none"
                  stroke="#e8a33d"
                  strokeWidth="2"
                  points={buildDuckingSvgPath(
                    audioMix.duckingBreakpoints,
                    audioMix.totalDurationSec,
                    300,
                    28,
                  )}
                />
              </svg>
            </div>
          </div>
        </div>
      </div>

      {/* Storyboard Gate Grid */}
      <div className="as-card">
        <div className="as-card-header">
          <h3 className="as-card-title">🎞 Storyboard Gate — Duyệt từng trường đoạn</h3>
          <span style={{ fontSize: 12, color: "var(--t3)" }}>
            Bấm vào thẻ để xem trước trong Player, bấm "✅ Duyệt cảnh" để chốt dựng
          </span>
        </div>

        <div className="as-filmstrip-grid">
          {scenes.map((sc, idx) => {
            const thumb = resolveSceneImage(sc, idx);
            const speaker = resolveSpeaker(sc.speakerId);
            return (
              <div
                key={sc.id}
                className={`as-filmstrip-card${idx === safeIdx ? " active" : ""}${
                  sc.approved ? " approved" : ""
                }`}
                onClick={() => {
                  setActiveIndex(idx);
                  setShotElapsed(0);
                }}
              >
                <div className="as-asset-thumb">
                  <img src={thumb} alt={sc.title} />
                </div>

                <div className="as-asset-body">
                  <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 6 }}>
                    <strong style={{ fontSize: 12.5 }}>
                      #{idx + 1} · {sc.title}
                    </strong>
                    <span className="as-badge">{sc.durationSec}s</span>
                  </div>

                  <div className="as-chip-row">
                    <span className="as-badge">{CAMERA_MOVE_LABELS[sc.cameraMove]}</span>
                    <span
                      className="as-badge"
                      style={{ color: speaker.color, borderColor: `${speaker.color}55` }}
                    >
                      {speaker.name}
                    </span>
                  </div>

                  <p
                    style={{
                      margin: 0,
                      fontSize: 11.5,
                      color: "var(--t2)",
                      lineHeight: 1.4,
                      display: "-webkit-box",
                      WebkitLineClamp: 2,
                      WebkitBoxOrient: "vertical",
                      overflow: "hidden",
                    }}
                  >
                    {sc.dialogue || sc.visualAction}
                  </p>

                  <button
                    type="button"
                    className={`as-btn as-btn-sm ${sc.approved ? "as-btn-ok" : "as-btn-soft"}`}
                    style={{ marginTop: "auto" }}
                    onClick={(e) => {
                      e.stopPropagation();
                      toggleSceneApproval(sc.id);
                    }}
                  >
                    {sc.approved ? "✅ Đã duyệt cảnh" : "✅ Duyệt cảnh"}
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
};
