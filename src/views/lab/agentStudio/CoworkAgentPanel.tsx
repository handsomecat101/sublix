import React, { useEffect, useMemo, useRef, useState } from "react";
import type { MorpheusBrainMode, MorpheusStatus } from "./morpheusClient";
import { STAGE_DEFINITIONS } from "./openMontagePresets";
import type {
  AgentVideoProject,
  CoworkProposal,
  ExecutionMode,
  StudioStageId,
  VaultItem,
} from "./types";

interface CoworkAgentPanelProps {
  project: AgentVideoProject;
  vault: VaultItem[];
  executionMode: ExecutionMode;
  brainMode: MorpheusBrainMode;
  morpheusStatus: MorpheusStatus;
  streamingReply?: string | null;
  isStreaming?: boolean;
  autoFlowStepLabel?: string | null;
  onChangeExecutionMode: (mode: ExecutionMode) => void;
  onChangeBrainMode: (mode: MorpheusBrainMode) => void;
  onStopStreaming?: () => void;
  onOpenMorpheusSettings?: () => void;
  onHideChatTag?: (tagId: string, tagName: string) => void;
  onRestoreChatTags?: () => void;
  onOpenVault?: () => void;
  onRunCoworkStep: (stage: StudioStageId) => void;
  onApproveCheckpoint: () => void;
  onRedoCheckpoint: () => void;
  onSubmitCheckpointFeedback: (feedback: string) => void;
  onSendInstruction: (instruction: string) => void;
  onExecuteProposal: (proposal: CoworkProposal) => void;
  onRunFullAutoFlow: () => void;
  onOpenExternalBridge: () => void;
  isBusy?: boolean;
}

const QUICK_PROMPTS = [
  "Tạo lại theo phong cách Anime",
  "Thêm 1 cảnh cao trào",
  "Khóa toàn bộ nhân vật & bối cảnh",
  "Tạo storyboard demo cho mọi cảnh",
];

function formatMsgTime(iso: string): string {
  try {
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return "";
    return d.toLocaleTimeString("vi-VN", { hour: "2-digit", minute: "2-digit" });
  } catch {
    return "";
  }
}

export const CoworkAgentPanel: React.FC<CoworkAgentPanelProps> = ({
  project,
  vault,
  executionMode,
  brainMode,
  morpheusStatus,
  streamingReply = null,
  isStreaming = false,
  autoFlowStepLabel = null,
  onChangeExecutionMode,
  onChangeBrainMode,
  onStopStreaming,
  onOpenMorpheusSettings,
  onHideChatTag,
  onRestoreChatTags,
  onOpenVault,
  onRunCoworkStep,
  onApproveCheckpoint,
  onRedoCheckpoint,
  onSubmitCheckpointFeedback,
  onSendInstruction,
  onExecuteProposal,
  onRunFullAutoFlow,
  onOpenExternalBridge,
  isBusy = false,
}) => {
  const [input, setInput] = useState<string>("");
  const [feedbackMode, setFeedbackMode] = useState<boolean>(false);
  const feedRef = useRef<HTMLDivElement | null>(null);
  const textareaRef = useRef<HTMLTextAreaElement | null>(null);

  const stageDef =
    STAGE_DEFINITIONS.find((s) => s.id === project.currentStage) ?? STAGE_DEFINITIONS[0];

  const checkpoint = project.checkpoint;
  const isAwaitingApproval =
    executionMode === "cowork" && checkpoint?.status === "awaiting_approval";
  const checkpointStageDef = checkpoint
    ? STAGE_DEFINITIONS.find((s) => s.id === checkpoint.stage) ?? stageDef
    : stageDef;
  const effectiveBusy = isBusy || Boolean(autoFlowStepLabel) || isStreaming;

  useEffect(() => {
    setFeedbackMode(false);
  }, [project.id, checkpoint?.stage, checkpoint?.status]);

  const projectChatTags = useMemo(() => {
    const map = new Map<
      string,
      {
        id: string;
        ids: string[];
        kind: "character" | "setting";
        name: string;
        imageUrl?: string;
      }
    >();
    for (const c of project.characters) {
      if (c.id === "narrator" || !c.name.trim()) continue;
      const key = `char:${c.name.trim().toLowerCase()}`;
      const existing = map.get(key);
      if (existing) {
        existing.ids.push(c.id);
        if (!existing.imageUrl && c.referenceImageUrl) {
          existing.imageUrl = c.referenceImageUrl;
        }
      } else {
        map.set(key, {
          id: c.id,
          ids: [c.id],
          kind: "character",
          name: c.name.trim(),
          imageUrl: c.referenceImageUrl,
        });
      }
    }
    for (const s of project.settings) {
      if (!s.name.trim()) continue;
      const key = `set:${s.name.trim().toLowerCase()}`;
      const existing = map.get(key);
      if (existing) {
        existing.ids.push(s.id);
        if (!existing.imageUrl && s.referenceImageUrl) {
          existing.imageUrl = s.referenceImageUrl;
        }
      } else {
        map.set(key, {
          id: s.id,
          ids: [s.id],
          kind: "setting",
          name: s.name.trim(),
          imageUrl: s.referenceImageUrl,
        });
      }
    }
    return Array.from(map.values());
  }, [project.characters, project.settings]);

  const hiddenTagSet = useMemo(
    () => new Set(project.hiddenChatTagIds ?? []),
    [project.hiddenChatTagIds],
  );
  const visibleMentionTags = useMemo(
    () => projectChatTags.filter((t) => !t.ids.some((id) => hiddenTagSet.has(id))),
    [projectChatTags, hiddenTagSet],
  );
  const hiddenMentionCount = projectChatTags.length - visibleMentionTags.length;

  useEffect(() => {
    const el = feedRef.current;
    if (el) {
      el.scrollTop = el.scrollHeight;
    }
  }, [project.coworkLog.length, project.id, checkpoint?.updatedAt, streamingReply]);

  const handleSubmit = (e?: React.FormEvent) => {
    if (e) e.preventDefault();
    const trimmed = input.trim();
    if (!trimmed || effectiveBusy) return;
    setInput("");
    if (feedbackMode && isAwaitingApproval) {
      setFeedbackMode(false);
      onSubmitCheckpointFeedback(trimmed);
      return;
    }
    onSendInstruction(trimmed);
  };

  return (
    <aside className="as-right-panel" aria-label="AI Co-work Director">
      <div className="as-cowork-header">
        <div className="as-card-header">
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <span style={{ fontSize: 16 }}>
              {brainMode === "morpheus" ? "🌙" : "🎬"}
            </span>
            <div>
              <div style={{ fontSize: 13.5, fontWeight: 800, color: "var(--t1)" }}>
                AI Co-work Director
              </div>
              <div style={{ fontSize: 11, color: "var(--t3)" }}>
                {brainMode === "morpheus"
                  ? morpheusStatus.online
                    ? `Morpheus Core · ${morpheusStatus.profile}`
                    : "Morpheus (Auto-Fallback Local)"
                  : "Local OpenMontage Director"}
              </div>
            </div>
          </div>
          <span className="as-badge accent">Bước {stageDef.stepNum}/6</span>
        </div>

        <div className="as-brain-row">
          <div className="as-brain-switch" role="group" aria-label="Lõi AI trò chuyện">
            <button
              type="button"
              className={`as-brain-btn${brainMode === "morpheus" ? " active" : ""}`}
              onClick={() => onChangeBrainMode("morpheus")}
              disabled={effectiveBusy}
              title={
                morpheusStatus.online
                  ? `Kết nối trực tiếp Morpheus Gateway (${morpheusStatus.baseUrl})`
                  : `Morpheus Gateway (${morpheusStatus.baseUrl}) đang Offline — tự dùng Local Director khi nhắn`
              }
            >
              <span
                className={`as-brain-dot ${morpheusStatus.online ? "online" : "offline"}`}
              />
              <span>🌙 Morpheus</span>
            </button>
            <button
              type="button"
              className={`as-brain-btn${brainMode === "local" ? " active" : ""}`}
              onClick={() => onChangeBrainMode("local")}
              disabled={effectiveBusy}
              title="Chỉ dùng bộ điều phối Local offline sẵn trong Sublix"
            >
              <span>🤖 Local</span>
            </button>
          </div>
          {onOpenMorpheusSettings && (
            <button
              type="button"
              className="as-icon-btn"
              onClick={onOpenMorpheusSettings}
              title="Cấu hình kết nối Morpheus Core"
              aria-label="Cấu hình Morpheus"
            >
              ⚙
            </button>
          )}
        </div>

        <div className="as-mode-switch" role="group" aria-label="Chế độ vận hành AI">
          <button
            type="button"
            className={`as-mode-btn${executionMode === "cowork" ? " active" : ""}`}
            onClick={() => onChangeExecutionMode("cowork")}
            disabled={Boolean(autoFlowStepLabel)}
            title="AI làm từng bước, cập nhật Live Timeline và dừng lại hỏi ý kiến bạn trước khi qua bước tiếp"
          >
            <span className="as-mode-title">🤝 Co-work</span>
            <span className="as-mode-sub">Từng bước</span>
          </button>
          <button
            type="button"
            className={`as-mode-btn${executionMode === "full-auto" ? " active" : ""}`}
            onClick={() => onChangeExecutionMode("full-auto")}
            disabled={Boolean(autoFlowStepLabel)}
            title="AI tự chạy tuần tự từ Lock Bible → Kịch bản → Ảnh → Storyboard lên Live Timeline"
          >
            <span className="as-mode-title">⚡ Full Auto</span>
            <span className="as-mode-sub">Từ A → Z</span>
          </button>
        </div>

        <div className="as-persona-box">
          <div style={{ fontSize: 11.5, fontWeight: 800, color: "var(--ac-txt)" }}>
            🤖 {stageDef.agentPersona}
          </div>
          <div style={{ fontSize: 11.5, color: "var(--t2)", lineHeight: 1.4 }}>
            {stageDef.agentSummary}
          </div>
        </div>

        <div className="as-cowork-primary-actions">
          {executionMode === "cowork" ? (
            <button
              type="button"
              className="as-btn as-btn-primary"
              onClick={() => onRunCoworkStep(project.currentStage)}
              disabled={effectiveBusy}
              title="Chạy đúng 1 bước hiện tại, cập nhật Live Timeline và mở thẻ Checkpoint hỏi ý kiến bạn"
            >
              ▶ Chạy Bước {stageDef.stepNum} & Hỏi Duyệt
            </button>
          ) : (
            <button
              type="button"
              className="as-btn as-btn-primary"
              onClick={onRunFullAutoFlow}
              disabled={effectiveBusy}
              title="Tự động chạy tuần tự Lock Bible → Kịch bản → Ảnh → Storyboard lên Live Timeline"
            >
              {autoFlowStepLabel ? "⏳ Đang chạy Full Auto..." : "⚡ Chạy Full Auto (A → Z)"}
            </button>
          )}
          <button
            type="button"
            className="as-btn as-btn-sm"
            onClick={onOpenExternalBridge}
            disabled={effectiveBusy}
            title="Trao đổi ngữ cảnh & JSON với Agent ngoài (Antigravity / Claude / Cursor)"
          >
            🔌 Agent Ngoài
          </button>
        </div>

        {autoFlowStepLabel && (
          <div className="as-autoflow-progress" role="status">
            <span className="as-autoflow-dot" />
            <span>{autoFlowStepLabel}</span>
          </div>
        )}

        {isAwaitingApproval && checkpoint && (
          <div className="as-checkpoint-card" role="region" aria-label="Điểm dừng duyệt bước">
            <div className="as-checkpoint-top">
              <span className="as-checkpoint-badge">
                ⏸ Chờ duyệt · Bước {checkpointStageDef.stepNum}/6
              </span>
              <span className="as-checkpoint-stage">{checkpointStageDef.shortTitle}</span>
            </div>
            <div className="as-checkpoint-summary">{checkpoint.summary}</div>
            <div className="as-checkpoint-question">❓ {checkpoint.question}</div>
            <div className="as-checkpoint-actions">
              <button
                type="button"
                className="as-btn as-btn-xs as-btn-primary"
                onClick={onApproveCheckpoint}
                disabled={effectiveBusy}
              >
                ✅ Duyệt & sang bước tiếp
              </button>
              <button
                type="button"
                className="as-btn as-btn-xs"
                onClick={onRedoCheckpoint}
                disabled={effectiveBusy}
              >
                🔄 Làm lại bước này
              </button>
              <button
                type="button"
                className="as-btn as-btn-xs"
                onClick={() => {
                  setFeedbackMode(true);
                  window.setTimeout(() => textareaRef.current?.focus(), 0);
                }}
                disabled={effectiveBusy}
              >
                ✏️ Góp ý sửa
              </button>
            </div>
          </div>
        )}

        {executionMode === "cowork" &&
          checkpoint?.status === "approved" &&
          checkpoint.stage !== project.currentStage && (
            <div className="as-checkpoint-next-hint">
              ✓ {checkpoint.question}
            </div>
          )}
      </div>

      <div className="as-cowork-feed" ref={feedRef}>
        {project.coworkLog.length === 0 ? (
          <div
            style={{
              textAlign: "center",
              padding: "24px 12px",
              color: "var(--t3)",
              fontSize: 12,
              lineHeight: 1.5,
            }}
          >
            Chưa có trao đổi nào. Hãy nhấn nút <strong>Auto-Flow</strong> hoặc gửi yêu cầu bên dưới để cộng tác cùng AI Director.
          </div>
        ) : (
          project.coworkLog.map((msg) => (
            <div key={msg.id} className={`as-msg ${msg.role}`}>
              <div className="as-msg-meta">
                <span>
                  {msg.role === "agent"
                    ? `🤖 ${msg.agentPersona || "OpenMontage Director"}`
                    : "👤 Đạo diễn (Bạn)"}
                </span>
                <span style={{ color: "var(--t4)", fontWeight: 500 }}>
                  {formatMsgTime(msg.timestamp)}
                </span>
              </div>

              <div style={{ whiteSpace: "pre-wrap" }}>{msg.text}</div>

              {msg.proposals && msg.proposals.length > 0 && (
                <div className="as-proposal-list">
                  {msg.proposals.map((prop) => (
                    <button
                      key={prop.id}
                      type="button"
                      className="as-proposal-btn"
                      onClick={() => onExecuteProposal(prop)}
                      disabled={effectiveBusy}
                    >
                      <span className="as-proposal-title">✦ {prop.title}</span>
                      <span className="as-proposal-sub">{prop.subtitle}</span>
                    </button>
                  ))}
                </div>
              )}
            </div>
          ))
        )}

        {isStreaming && (
          <div className="as-msg agent as-streaming-msg">
            <div className="as-msg-meta">
              <span>🌙 Morpheus Core · Đang phản hồi...</span>
              <span className="as-autoflow-dot" />
            </div>
            <div style={{ whiteSpace: "pre-wrap" }}>
              {streamingReply
                ? streamingReply
                : "Đang kết nối phiên Morpheus Gateway..."}
            </div>
          </div>
        )}
      </div>

      <div className="as-cowork-composer">
        {(visibleMentionTags.length > 0 || hiddenMentionCount > 0 || onOpenVault) && (
          <div className="as-mention-bar" aria-label="Thẻ nhân vật và bối cảnh đang nạp trong dự án">
            {visibleMentionTags.map((m) => (
              <span key={m.id} className="as-mention-chip-wrap">
                <button
                  type="button"
                  className="as-mention-chip-main"
                  title={`Chèn @${m.name} (${m.kind === "character" ? "Nhân vật dự án" : "Bối cảnh dự án"})`}
                  onClick={() =>
                    setInput((prev) =>
                      prev.trim() ? `${prev.trim()} @${m.name}` : `Tạo thêm 1 cảnh có @${m.name} `,
                    )
                  }
                >
                  {m.imageUrl && <img src={m.imageUrl} alt={m.name} />}
                  <span>@{m.name}</span>
                </button>
                {onHideChatTag && (
                  <button
                    type="button"
                    className="as-mention-remove"
                    title={`Bỏ thẻ @${m.name} khỏi khung chat (không xóa khỏi Dự án hay Kho)`}
                    aria-label={`Bỏ thẻ ${m.name} khỏi chat`}
                    onClick={() => onHideChatTag(m.id, m.name)}
                  >
                    ×
                  </button>
                )}
              </span>
            ))}

            {visibleMentionTags.length === 0 && hiddenMentionCount === 0 && (
              <span style={{ fontSize: 11, color: "var(--t4)", padding: "2px 4px" }}>
                Chưa nạp nhân vật/bối cảnh vào dự án
              </span>
            )}

            {hiddenMentionCount > 0 && onRestoreChatTags && (
              <button
                type="button"
                className="as-mention-action"
                onClick={onRestoreChatTags}
                title="Hiện lại các thẻ nhân vật & bối cảnh của dự án đã bỏ khỏi chat"
              >
                ↺ Hiện lại ({hiddenMentionCount})
              </button>
            )}

            {onOpenVault && (
              <button
                type="button"
                className="as-mention-action"
                onClick={onOpenVault}
                title="Mở Kho dữ liệu để nạp thêm Nhân vật / Bối cảnh vào dự án này"
              >
                + Kho ({vault.length})
              </button>
            )}
          </div>
        )}

        <div className="as-quick-chips">
          {QUICK_PROMPTS.map((chip) => (
            <button
              key={chip}
              type="button"
              className="as-quick-chip"
              onClick={() => onSendInstruction(chip)}
              disabled={effectiveBusy}
            >
              {chip}
            </button>
          ))}
        </div>

        {feedbackMode && isAwaitingApproval && (
          <div className="as-feedback-banner">
            <span>
              ✏️ Đang góp ý sửa <strong>Bước {checkpointStageDef.stepNum}</strong> — gửi để AI làm lại
            </span>
            <button
              type="button"
              className="as-btn as-btn-xs"
              onClick={() => setFeedbackMode(false)}
            >
              Hủy
            </button>
          </div>
        )}

        <form className="as-composer-row" onSubmit={handleSubmit}>
          <textarea
            ref={textareaRef}
            className="as-textarea"
            rows={2}
            style={{ minHeight: 46, padding: "7px 10px", fontSize: 12.5 }}
            placeholder={
              feedbackMode && isAwaitingApproval
                ? `Nhập góp ý để Agent làm lại Bước ${checkpointStageDef.stepNum} (${checkpointStageDef.shortTitle})...`
                : brainMode === "morpheus"
                  ? "Nhắn trực tiếp cho Morpheus Core (vd: viết 2 cảnh cao trào mới)..."
                  : "Nhắn chỉ đạo cho AI Director (vd: đổi sang 9:16, thêm 1 cảnh đối đầu)..."
            }
            value={input}
            onChange={(e) => setInput(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && !e.shiftKey) {
                e.preventDefault();
                handleSubmit();
              }
            }}
            disabled={effectiveBusy}
          />
          {isStreaming && onStopStreaming ? (
            <button
              type="button"
              className="as-btn"
              style={{ height: 46, padding: "0 12px" }}
              onClick={onStopStreaming}
              title="Dừng phản hồi Morpheus đang stream"
            >
              ⏹ Dừng
            </button>
          ) : (
            <button
              type="submit"
              className="as-btn as-btn-primary"
              style={{ height: 46, padding: "0 14px" }}
              disabled={effectiveBusy || !input.trim()}
            >
              {feedbackMode && isAwaitingApproval ? "Làm lại" : "Gửi"}
            </button>
          )}
        </form>
      </div>
    </aside>
  );
};
