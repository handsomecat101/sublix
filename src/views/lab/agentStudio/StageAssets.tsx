import React, { useRef, useState } from "react";
import { CAMERA_MOVE_LABELS } from "./openMontagePresets";
import {
  compileScenePrompt,
  createDemoStoryboardSvgDataUrl,
} from "./promptCompiler";
import {
  submitDzineJob,
  waitForDzineJob,
  type DzineStatus,
} from "./dzineClient";
import type { AgentVideoProject, AssetTake, SceneShot } from "./types";

interface StageAssetsProps {
  project: AgentVideoProject;
  dzineStatus: DzineStatus;
  checkingDzine: boolean;
  onRefreshDzine: () => void;
  onUpdateProject: (updater: (prev: AgentVideoProject) => AgentVideoProject) => void;
  onAdvanceStage: () => void;
  onNotify: (msg: string) => void;
}

type AssetFilter = "all" | "character" | "setting" | "shot";

const PROVIDER_LABELS: Record<AssetTake["provider"], { text: string; cls: string }> = {
  "dzine-live": { text: "Dzine Live", cls: "ok" },
  "dzine-dryrun": { text: "Dzine Dry-Run", cls: "accent" },
  "demo-storyboard": { text: "Demo Storyboard", cls: "" },
  "local-upload": { text: "Tải lên", cls: "" },
};

export const StageAssets: React.FC<StageAssetsProps> = ({
  project,
  dzineStatus,
  checkingDzine,
  onRefreshDzine,
  onUpdateProject,
  onAdvanceStage,
  onNotify,
}) => {
  const [dryRun, setDryRun] = useState<boolean>(true);
  const [maxCredits, setMaxCredits] = useState<number>(25);
  const [assetFilter, setAssetFilter] = useState<AssetFilter>("all");
  const [busySceneId, setBusySceneId] = useState<string | null>(null);
  const [batchStatus, setBatchStatus] = useState<{
    current: number;
    total: number;
    label: string;
  } | null>(null);
  const batchAbortRef = useRef<AbortController | null>(null);

  const attachTakeToScene = (
    prev: AgentVideoProject,
    sceneId: string,
    take: AssetTake,
  ): AgentVideoProject => {
    const nextAssets = [
      take,
      ...prev.assets.map((a) =>
        a.kind === "shot" && a.sceneId === sceneId ? { ...a, selected: false } : a,
      ),
    ];
    const nextScenes = prev.scenes.map((sc) =>
      sc.id === sceneId ? { ...sc, selectedAssetId: take.id } : sc,
    );
    return {
      ...prev,
      assets: nextAssets,
      scenes: nextScenes,
      updatedAt: new Date().toISOString(),
    };
  };

  const makeDemoSvgForScene = (scene: SceneShot, displayNum: number): string => {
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
      sceneIndex: displayNum,
    });
  };

  const handleQuickPreview = (scene: SceneShot, displayNum: number) => {
    const compiled = compileScenePrompt(project, scene);
    const svgUrl = makeDemoSvgForScene(scene, displayNum);
    const take: AssetTake = {
      id: `asset-demo-${scene.id}-${Date.now()}`,
      sceneId: scene.id,
      kind: "shot",
      label: `Cảnh ${displayNum}: ${scene.title}`,
      prompt: compiled.finalPrompt,
      imageUrl: svgUrl,
      provider: "demo-storyboard",
      dzineModel: compiled.modelName,
      createdAt: new Date().toISOString(),
      selected: true,
    };
    onUpdateProject((prev) => attachTakeToScene(prev, scene.id, take));
    onNotify(`Đã tạo nhanh Storyboard SVG cho "${scene.title}"`);
  };

  const runDzineForScene = async (
    scene: SceneShot,
    displayNum: number,
    signal?: AbortSignal,
  ): Promise<boolean> => {
    const compiled = compileScenePrompt(project, scene);
    const submitRes = await submitDzineJob({
      prompt: compiled.finalPrompt,
      modelName: compiled.modelName,
      aspectRatio: compiled.aspectRatio,
      resolution: project.styleLock.resolution,
      preset: compiled.cinemaPreset,
      referenceImage: compiled.primaryReferencePath,
      dryRun,
      maxCredits: Math.max(1, maxCredits),
    });

    if (!submitRes.ok || !submitRes.jobId) {
      onNotify(`Lỗi gửi Dzine cho "${scene.title}": ${submitRes.error || "Không rõ nguyên nhân"}`);
      return false;
    }

    const jobResult = await waitForDzineJob(submitRes.jobId, {
      timeoutMs: 120000,
      signal,
    });

    if (jobResult.state !== "done") {
      onNotify(
        `Dzine cảnh "${scene.title}" kết thúc với trạng thái: ${jobResult.state}${
          jobResult.error ? ` (${jobResult.error})` : ""
        }`,
      );
      return false;
    }

    const fallbackSvg = makeDemoSvgForScene(scene, displayNum);
    const imageUrl = jobResult.outputUrl || jobResult.canvasUrl || fallbackSvg;
    const take: AssetTake = {
      id: `asset-dzine-${scene.id}-${Date.now()}`,
      sceneId: scene.id,
      kind: "shot",
      label: `Cảnh ${displayNum}: ${scene.title}`,
      prompt: compiled.finalPrompt,
      imageUrl,
      localPath: jobResult.outputPath,
      provider: dryRun ? "dzine-dryrun" : "dzine-live",
      dzineJobId: jobResult.id,
      dzineModel: compiled.modelName,
      creditsUsed: dryRun ? 0 : jobResult.creditsEstimated,
      createdAt: new Date().toISOString(),
      selected: true,
    };

    onUpdateProject((prev) => attachTakeToScene(prev, scene.id, take));
    return true;
  };

  const handleGenerateSceneDzine = async (scene: SceneShot, displayNum: number) => {
    if (!dzineStatus.online) {
      onNotify("Dzine 127.0.0.1:8888 đang Offline. Hãy bấm 'Tạo Preview Nhanh' hoặc bật Dzine Studio!");
      return;
    }
    setBusySceneId(scene.id);
    try {
      const ok = await runDzineForScene(scene, displayNum);
      if (ok) {
        onNotify(
          `Đã tạo xong khung hình ${dryRun ? "(Dry-Run)" : "(Dzine Live)"} cho "${scene.title}"`,
        );
      }
    } finally {
      setBusySceneId(null);
    }
  };

  const handleBatchGenerateMissing = async () => {
    const missingScenes = project.scenes.filter((sc) => {
      if (!sc.selectedAssetId) return true;
      return !project.assets.some((a) => a.id === sc.selectedAssetId);
    });
    const targets = missingScenes.length > 0 ? missingScenes : project.scenes;
    if (targets.length === 0) {
      onNotify("Chưa có trường đoạn nào trong kịch bản để tạo ảnh.");
      return;
    }

    if (!dzineStatus.online) {
      for (const sc of targets) {
        const displayNum = project.scenes.findIndex((s) => s.id === sc.id) + 1;
        handleQuickPreview(sc, displayNum);
      }
      onNotify(`Dzine Offline — đã tạo nhanh ${targets.length} khung hình Demo Storyboard!`);
      return;
    }

    const controller = new AbortController();
    batchAbortRef.current = controller;
    setBatchStatus({ current: 0, total: targets.length, label: "Đang khởi tạo..." });

    let successCount = 0;
    try {
      for (let i = 0; i < targets.length; i++) {
        if (controller.signal.aborted) break;
        const sc = targets[i];
        const displayNum = project.scenes.findIndex((s) => s.id === sc.id) + 1;
        setBatchStatus({
          current: i + 1,
          total: targets.length,
          label: sc.title,
        });
        setBusySceneId(sc.id);
        const ok = await runDzineForScene(sc, displayNum, controller.signal);
        if (ok) successCount++;
      }
      onNotify(`Hoàn tất hàng đợi Dzine: ${successCount}/${targets.length} khung hình.`);
    } finally {
      setBusySceneId(null);
      setBatchStatus(null);
      batchAbortRef.current = null;
    }
  };

  const handleCancelBatch = () => {
    batchAbortRef.current?.abort();
    onNotify("Đã yêu cầu dừng hàng đợi tạo ảnh.");
  };

  const handleSelectAssetForUse = (asset: AssetTake) => {
    if (asset.kind === "shot" && asset.sceneId) {
      onUpdateProject((prev) => ({
        ...prev,
        assets: prev.assets.map((a) =>
          a.kind === "shot" && a.sceneId === asset.sceneId
            ? { ...a, selected: a.id === asset.id }
            : a,
        ),
        scenes: prev.scenes.map((sc) =>
          sc.id === asset.sceneId ? { ...sc, selectedAssetId: asset.id } : sc,
        ),
        updatedAt: new Date().toISOString(),
      }));
      onNotify(`Đã chọn "${asset.label}" làm khung hình chính cho cảnh`);
      return;
    }

    if (asset.kind === "character" && asset.targetLockId) {
      onUpdateProject((prev) => ({
        ...prev,
        assets: prev.assets.map((a) =>
          a.kind === "character" && a.targetLockId === asset.targetLockId
            ? { ...a, selected: a.id === asset.id }
            : a,
        ),
        characters: prev.characters.map((c) =>
          c.id === asset.targetLockId
            ? { ...c, referenceImageUrl: asset.imageUrl, referenceLocalPath: asset.localPath }
            : c,
        ),
        updatedAt: new Date().toISOString(),
      }));
      onNotify(`Đã cập nhật ảnh tham chiếu cho ${asset.label}`);
      return;
    }

    if (asset.kind === "setting" && asset.targetLockId) {
      onUpdateProject((prev) => ({
        ...prev,
        assets: prev.assets.map((a) =>
          a.kind === "setting" && a.targetLockId === asset.targetLockId
            ? { ...a, selected: a.id === asset.id }
            : a,
        ),
        settings: prev.settings.map((s) =>
          s.id === asset.targetLockId
            ? { ...s, referenceImageUrl: asset.imageUrl, referenceLocalPath: asset.localPath }
            : s,
        ),
        updatedAt: new Date().toISOString(),
      }));
      onNotify(`Đã cập nhật ảnh tham chiếu cho ${asset.label}`);
    }
  };

  const filteredAssets =
    assetFilter === "all"
      ? project.assets
      : project.assets.filter((a) => a.kind === assetFilter);

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 18 }}>
      {/* Top Dzine Studio Bar */}
      <div className="as-dzine-bar">
        <div style={{ display: "flex", alignItems: "center", gap: 10, flexWrap: "wrap" }}>
          <span className={`as-dzine-pill ${dzineStatus.online ? "online" : "offline"}`}>
            <span className="as-dzine-dot" />
            {dzineStatus.online
              ? `Dzine 127.0.0.1:8888 (Credits: ${(dzineStatus.creditsText || dzineStatus.creditsBalance) ?? "Sẵn sàng"})`
              : "Dzine Offline — Chế độ Demo Storyboard"}
          </span>

          <button
            type="button"
            className="as-btn as-btn-sm"
            onClick={onRefreshDzine}
            disabled={checkingDzine}
          >
            {checkingDzine ? "⏳ Đang kiểm tra..." : "Kiểm tra kết nối"}
          </button>
        </div>

        <div style={{ display: "flex", alignItems: "center", gap: 10, flexWrap: "wrap" }}>
          <div style={{ display: "flex", gap: 4, background: "var(--bg-inset)", padding: 3, borderRadius: 7, border: "1px solid var(--line)" }}>
            <button
              type="button"
              className={`as-btn as-btn-sm ${dryRun ? "as-btn-soft" : ""}`}
              style={{ border: "none" }}
              onClick={() => setDryRun(true)}
            >
              Dry-Run (Thử nghiệm miễn phí)
            </button>
            <button
              type="button"
              className={`as-btn as-btn-sm ${!dryRun ? "as-btn-primary" : ""}`}
              style={{ border: "none" }}
              onClick={() => setDryRun(false)}
            >
              Tạo thật (Dzine Live)
            </button>
          </div>

          <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
            <label className="as-label" htmlFor="as-max-credits">
              Giới hạn credit:
            </label>
            <input
              id="as-max-credits"
              type="number"
              min={1}
              max={200}
              className="as-input"
              style={{ width: 64, padding: "4px 8px", textAlign: "center" }}
              value={maxCredits}
              onChange={(e) => setMaxCredits(Math.max(1, Number(e.target.value) || 25))}
            />
          </div>

          {batchStatus ? (
            <button
              type="button"
              className="as-btn as-btn-danger"
              onClick={handleCancelBatch}
            >
              ⏹ Dừng ({batchStatus.current}/{batchStatus.total}: {batchStatus.label})
            </button>
          ) : (
            <button
              type="button"
              className="as-btn as-btn-primary"
              onClick={() => void handleBatchGenerateMissing()}
              disabled={busySceneId !== null}
            >
              ⚡ Tạo toàn bộ ảnh chưa có
            </button>
          )}

          <button
            type="button"
            className="as-btn as-btn-soft"
            onClick={onAdvanceStage}
          >
            Sang Storyboard Gate ›
          </button>
        </div>
      </div>

      {/* Prompt Compiler từng cảnh */}
      <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
        <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
          <h3 className="as-card-title">🧠 Prompt Compiler theo từng trường đoạn</h3>
          <span style={{ fontSize: 12, color: "var(--t3)" }}>
            Model: <strong>{project.styleLock.dzineModel}</strong> · Tỷ lệ{" "}
            <strong>{project.styleLock.aspectRatio}</strong> · {project.styleLock.resolution}
          </span>
        </div>

        {project.scenes.length === 0 ? (
          <div className="as-card" style={{ textAlign: "center", padding: 28, color: "var(--t3)" }}>
            Chưa có trường đoạn nào. Hãy quay lại Bước 3 để viết hoặc tự động tạo kịch bản.
          </div>
        ) : (
          project.scenes.map((scene, idx) => {
            const displayNum = idx + 1;
            const compiled = compileScenePrompt(project, scene);
            const selectedAsset =
              project.assets.find((a) => a.id === scene.selectedAssetId) ??
              project.assets.find(
                (a) => a.kind === "shot" && a.sceneId === scene.id && a.selected,
              );
            const isBusy = busySceneId === scene.id;

            return (
              <div key={scene.id} className="as-card">
                <div style={{ display: "grid", gridTemplateColumns: "220px minmax(0, 1fr)", gap: 16, alignItems: "start" }}>
                  {/* Thumbnail hiện tại */}
                  <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
                    <div className="as-lock-preview">
                      {selectedAsset ? (
                        <img src={selectedAsset.imageUrl} alt={scene.title} />
                      ) : (
                        <span style={{ fontSize: 11.5, color: "var(--t4)", textAlign: "center", padding: 8 }}>
                          Chưa chọn khung hình
                        </span>
                      )}
                    </div>
                    <div style={{ display: "flex", justifyContent: "space-between", fontSize: 11, color: "var(--t3)" }}>
                      <span>{scene.durationSec}s · {CAMERA_MOVE_LABELS[scene.cameraMove]}</span>
                    </div>
                  </div>

                  {/* Compiler Details */}
                  <div style={{ display: "flex", flexDirection: "column", gap: 10, minWidth: 0 }}>
                    <div className="as-card-header" style={{ flexWrap: "wrap" }}>
                      <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                        <span className="as-badge accent">#{displayNum}</span>
                        <strong style={{ fontSize: 14.5 }}>{scene.title}</strong>
                        <span className="as-badge">{scene.actTitle}</span>
                      </div>

                      <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                        <button
                          type="button"
                          className="as-btn as-btn-sm as-btn-primary"
                          disabled={isBusy || batchStatus !== null}
                          onClick={() => void handleGenerateSceneDzine(scene, displayNum)}
                        >
                          {isBusy ? "⏳ Đang gửi Dzine..." : "🎨 Tạo ảnh cảnh này (Dzine)"}
                        </button>
                        <button
                          type="button"
                          className="as-btn as-btn-sm as-btn-soft"
                          disabled={isBusy}
                          onClick={() => handleQuickPreview(scene, displayNum)}
                        >
                          🖼 Tạo Preview Nhanh
                        </button>
                      </div>
                    </div>

                    {/* Applied locks */}
                    <div className="as-chip-row">
                      {compiled.appliedLocks.length === 0 ? (
                        <span className="as-badge">Chưa gắn Lock (sẽ dùng mô tả cơ bản)</span>
                      ) : (
                        compiled.appliedLocks.map((lock) => (
                          <span
                            key={`${lock.kind}-${lock.id}`}
                            className={`as-lock-chip ${
                              lock.kind === "character"
                                ? "locked"
                                : lock.kind === "setting"
                                ? "setting"
                                : "style"
                            }`}
                          >
                            {lock.kind === "character"
                              ? `🔒 NV: ${lock.label}`
                              : lock.kind === "setting"
                              ? `🔒 BC: ${lock.label}`
                              : `🎨 Style: ${lock.label}`}
                          </span>
                        ))
                      )}
                    </div>

                    {/* Compiled Prompt Preview */}
                    <div
                      className="as-mono"
                      style={{
                        padding: "8px 10px",
                        borderRadius: 6,
                        background: "var(--bg-inset)",
                        border: "1px solid var(--line-soft)",
                        color: "var(--t2)",
                        lineHeight: 1.45,
                      }}
                    >
                      {compiled.finalPrompt}
                    </div>

                    {/* Custom Override */}
                    <div className="as-field">
                      <label className="as-label">
                        Ghi đè Prompt thủ công (tùy chọn — để trống để tự biên dịch từ Lock Bible)
                      </label>
                      <textarea
                        className="as-textarea as-mono"
                        rows={2}
                        style={{ minHeight: 48 }}
                        value={scene.customPromptOverride ?? ""}
                        onChange={(e) =>
                          onUpdateProject((prev) => ({
                            ...prev,
                            scenes: prev.scenes.map((sc) =>
                              sc.id === scene.id
                                ? { ...sc, customPromptOverride: e.target.value }
                                : sc,
                            ),
                            updatedAt: new Date().toISOString(),
                          }))
                        }
                        placeholder="Nhập prompt tiếng Anh tùy chỉnh riêng cho cảnh này nếu muốn ghi đè..."
                      />
                    </div>
                  </div>
                </div>
              </div>
            );
          })
        )}
      </div>

      {/* Thư viện Asset */}
      <div className="as-card">
        <div className="as-card-header" style={{ flexWrap: "wrap" }}>
          <h3 className="as-card-title">🗂 Thư viện Asset ({project.assets.length})</h3>
          <div className="as-subtabs" style={{ borderBottom: "none", paddingBottom: 0 }}>
            {(
              [
                { id: "all", label: "Tất cả" },
                { id: "character", label: "Nhân vật" },
                { id: "setting", label: "Bối cảnh" },
                { id: "shot", label: "Trường đoạn" },
              ] as const
            ).map((tab) => (
              <button
                key={tab.id}
                type="button"
                className={`as-subtab-btn${assetFilter === tab.id ? " active" : ""}`}
                onClick={() => setAssetFilter(tab.id)}
              >
                {tab.label}
              </button>
            ))}
          </div>
        </div>

        {filteredAssets.length === 0 ? (
          <div style={{ textAlign: "center", padding: 24, color: "var(--t3)", fontSize: 12.5 }}>
            Chưa có asset nào trong nhóm này. Hãy bấm <strong>"⚡ Tạo toàn bộ ảnh chưa có"</strong> hoặc <strong>"🖼 Tạo Preview Nhanh"</strong>.
          </div>
        ) : (
          <div className="as-asset-grid">
            {filteredAssets.map((asset) => {
              const pInfo = PROVIDER_LABELS[asset.provider];
              return (
                <div
                  key={asset.id}
                  className={`as-asset-card${asset.selected ? " selected" : ""}`}
                  title={asset.prompt}
                >
                  <div className="as-asset-thumb">
                    <img src={asset.imageUrl} alt={asset.label} />
                  </div>
                  <div className="as-asset-body">
                    <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 6 }}>
                      <strong style={{ fontSize: 12, color: "var(--t1)", overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                        {asset.label}
                      </strong>
                      <span className={`as-badge ${pInfo.cls}`}>{pInfo.text}</span>
                    </div>

                    <div style={{ fontSize: 11, color: "var(--t3)", overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                      {asset.prompt}
                    </div>

                    <button
                      type="button"
                      className={`as-btn as-btn-sm ${asset.selected ? "as-btn-ok" : "as-btn-soft"}`}
                      style={{ marginTop: "auto" }}
                      onClick={() => handleSelectAssetForUse(asset)}
                    >
                      {asset.selected
                        ? "⭐ Đang dùng cho cảnh"
                        : asset.kind === "shot"
                        ? "⭐ Chọn dùng cho cảnh"
                        : "⭐ Chọn làm ảnh khóa"}
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
};
