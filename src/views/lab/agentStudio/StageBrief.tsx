import React, { useState } from "react";
import { generateConceptProposals } from "./agentEngine";
import { OPEN_MONTAGE_PIPELINES } from "./openMontagePresets";
import type { AgentVideoProject, PipelinePresetId } from "./types";

interface StageBriefProps {
  project: AgentVideoProject;
  onUpdateProject: (updater: (prev: AgentVideoProject) => AgentVideoProject) => void;
  onOpenGallery?: () => void;
  onAdvanceStage: () => void;
  onNotify: (msg: string) => void;
}

const PIPELINE_THUMBS: Record<PipelinePresetId, string> = {
  "cinematic-trailer": "/agent-studio/scene-1-signal.jpg",
  "animated-short": "/agent-studio/scene-2-hologram.jpg",
  "documentary-explainer": "/agent-studio/char-narrator.jpg",
  "product-showcase": "/agent-studio/scene-3-reveal.jpg",
  "vertical-reel": "/agent-studio/set-city-2099.jpg",
};

const DURATION_OPTIONS = [
  { sec: 30, label: "30 giây (Teaser / Short)" },
  { sec: 60, label: "60 giây (Chuẩn)" },
  { sec: 90, label: "90 giây (Trailer / Kể chuyện)" },
  { sec: 180, label: "180 giây (Phim ngắn 3 phút)" },
];

type ConceptIdea = ReturnType<typeof generateConceptProposals>[number];

export const StageBrief: React.FC<StageBriefProps> = ({
  project,
  onUpdateProject,
  onOpenGallery,
  onAdvanceStage,
  onNotify,
}) => {
  const [topicDraft, setTopicDraft] = useState<string>(project.title);
  const [concepts, setConcepts] = useState<ConceptIdea[]>([]);

  const handleSelectPipeline = (pipelineId: PipelinePresetId) => {
    const preset = OPEN_MONTAGE_PIPELINES.find((p) => p.id === pipelineId);
    if (!preset) return;
    onUpdateProject((prev) => ({
      ...prev,
      pipelineId,
      styleLock: {
        ...prev.styleLock,
        styleName: preset.defaultStyleName,
        cinemaPreset: preset.defaultCinemaPreset,
        dzineModel: preset.defaultDzineModel,
        aspectRatio: preset.defaultAspectRatio,
        cameraStyle: preset.defaultCameraStyle,
      },
      updatedAt: new Date().toISOString(),
    }));
    onNotify(`Đã chọn quy trình OpenMontage: ${preset.title}`);
  };

  const handleGenerateConcepts = () => {
    const query = topicDraft.trim() || project.title.trim() || "Câu chuyện điện ảnh tương lai";
    const ideas = generateConceptProposals(query, project.pipelineId);
    setConcepts(ideas);
    onNotify("AI Director đã đề xuất 3 hướng kịch bản mới!");
  };

  const handleApplyConcept = (concept: ConceptIdea) => {
    onUpdateProject((prev) => ({
      ...prev,
      title: topicDraft.trim() ? topicDraft.trim() : concept.title,
      logline: `${concept.logline} (${concept.visualHook})`,
      currentStage: "locks",
      coworkLog: [
        ...prev.coworkLog,
        {
          id: `msg-${Date.now()}`,
          role: "agent",
          agentPersona: "Biên kịch & Đạo diễn Ý tưởng",
          text: `Đã áp dụng hướng kịch bản "${concept.title}" (Tông: ${concept.tone}). Chuyển sang Bước 2 để khóa Nhân vật, Bối cảnh & Phong cách.`,
          stage: "locks",
          timestamp: new Date().toISOString(),
        },
      ],
      updatedAt: new Date().toISOString(),
    }));
    onNotify(`Đã chọn hướng kịch bản "${concept.title}" và chuyển sang Project Lock Bible`);
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 18 }}>
      {/* Thông tin dự án & Thời lượng mục tiêu */}
      <div className="as-card">
        <div className="as-card-header">
          <h3 className="as-card-title">🎬 Đề bài & Thời lượng mục tiêu</h3>
          <span className="as-badge accent">Bước 1 · Ý tưởng gốc</span>
        </div>

        <div className="as-grid-2">
          <div className="as-field">
            <label className="as-label" htmlFor="as-project-title">
              Tên dự án / Chủ đề cốt lõi
            </label>
            <input
              id="as-project-title"
              className="as-input"
              value={project.title}
              onChange={(e) => {
                const val = e.target.value;
                setTopicDraft(val);
                onUpdateProject((prev) => ({
                  ...prev,
                  title: val,
                  updatedAt: new Date().toISOString(),
                }));
              }}
              placeholder="Ví dụ: Tín Hiệu Từ Ngày Mai, Giải Mã Chiến Binh Rồng..."
            />
          </div>

          <div className="as-field">
            <span className="as-label">Thời lượng mục tiêu</span>
            <div className="as-duration-pills">
              {DURATION_OPTIONS.map((opt) => (
                <button
                  key={opt.sec}
                  type="button"
                  className={`as-pill-choice${project.targetDurationSec === opt.sec ? " active" : ""}`}
                  onClick={() =>
                    onUpdateProject((prev) => ({
                      ...prev,
                      targetDurationSec: opt.sec,
                      updatedAt: new Date().toISOString(),
                    }))
                  }
                >
                  {opt.sec}s
                </button>
              ))}
            </div>
          </div>
        </div>

        <div className="as-field">
          <label className="as-label" htmlFor="as-project-logline">
            Tóm tắt cốt truyện (Logline)
          </label>
          <textarea
            id="as-project-logline"
            className="as-textarea"
            rows={3}
            value={project.logline}
            onChange={(e) => {
              const val = e.target.value;
              onUpdateProject((prev) => ({
                ...prev,
                logline: val,
                updatedAt: new Date().toISOString(),
              }));
            }}
            placeholder="Mô tả ngắn 1-3 câu về nhân vật chính, xung đột và cao trào của video..."
          />
        </div>

        <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 12, flexWrap: "wrap" }}>
          <button
            type="button"
            className="as-btn as-btn-primary"
            onClick={handleGenerateConcepts}
          >
            ✨ Agent đề xuất 3 hướng kịch bản
          </button>

          <button
            type="button"
            className="as-btn as-btn-soft"
            onClick={onAdvanceStage}
          >
            Tiếp tục đến Lock Bible ›
          </button>
        </div>
      </div>

      {/* 3 Concept Cards từ Agent */}
      {concepts.length > 0 && (
        <div className="as-card">
          <div className="as-card-header">
            <h3 className="as-card-title">💡 3 Hướng Kịch Bản Đề Xuất (Bấm để áp dụng & sang bước tiếp)</h3>
            <span className="as-badge ok">Sẵn sàng chọn</span>
          </div>
          <div className="as-concept-grid">
            {concepts.map((c) => (
              <button
                key={c.id}
                type="button"
                className="as-concept-card"
                onClick={() => handleApplyConcept(c)}
              >
                <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 6 }}>
                  <strong style={{ fontSize: 13.5, color: "var(--ac-txt)" }}>{c.title}</strong>
                  <span className="as-badge">{c.tone}</span>
                </div>
                <p style={{ margin: 0, fontSize: 12.5, color: "var(--t2)", lineHeight: 1.45 }}>
                  {c.logline}
                </p>
                <div style={{ marginTop: "auto", fontSize: 11.5, color: "var(--t3)" }}>
                  🎥 Hook thị giác: {c.visualHook}
                </div>
              </button>
            ))}
          </div>
        </div>
      )}

      {/* 5 Pipeline OpenMontage */}
      <div className="as-card">
        <div className="as-card-header" style={{ flexWrap: "wrap", gap: 8 }}>
          <div>
            <h3 className="as-card-title">🧩 Quy trình sản xuất OpenMontage (5 Pipelines)</h3>
          </div>
          <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
            <span className="as-badge">Tự đồng bộ Style & Dzine Model</span>
            {onOpenGallery && (
              <button
                type="button"
                className="as-btn as-btn-sm as-btn-primary"
                onClick={onOpenGallery}
              >
                📚 Duyệt 12 Mẫu Reel & Infographic →
              </button>
            )}
          </div>
        </div>

        <div className="as-pipeline-grid">
          {OPEN_MONTAGE_PIPELINES.map((pipe) => {
            const active = project.pipelineId === pipe.id;
            return (
              <button
                key={pipe.id}
                type="button"
                className={`as-pipeline-card${active ? " active" : ""}`}
                onClick={() => handleSelectPipeline(pipe.id)}
              >
                <div className="as-pipeline-thumb">
                  <img src={PIPELINE_THUMBS[pipe.id]} alt={pipe.title} />
                </div>

                <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
                  <span style={{ fontSize: 14, fontWeight: 800, color: active ? "var(--ac-txt)" : "var(--t1)" }}>
                    {pipe.icon} {pipe.title}
                  </span>
                  <span className="as-badge accent">{pipe.defaultAspectRatio}</span>
                </div>

                <p style={{ margin: 0, fontSize: 12, color: "var(--t3)", lineHeight: 1.45 }}>
                  {pipe.subtitle}
                </p>

                <div className="as-chip-row" style={{ marginTop: "auto" }}>
                  <span className="as-badge">{pipe.openMontageSkill}</span>
                  <span className="as-badge">{pipe.defaultDzineModel}</span>
                </div>

                <div style={{ fontSize: 11, color: "var(--t4)" }}>{pipe.stepsLabel}</div>
              </button>
            );
          })}
        </div>
      </div>
    </div>
  );
};
