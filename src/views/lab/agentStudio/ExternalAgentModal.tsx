import React, { useMemo, useState } from "react";
import {
  applyExternalAgentPatch,
  buildExternalAgentHandoffPrompt,
  parseExternalAgentPayload,
} from "./externalAgentBridge";
import { exportOpenMontageProjectJson } from "./timelineMapper";
import type { AgentVideoProject, VaultItem } from "./types";

interface ExternalAgentModalProps {
  project: AgentVideoProject;
  vault: VaultItem[];
  onApplyPatch: (nextProject: AgentVideoProject, nextVault: VaultItem[], summary: string) => void;
  onClose: () => void;
  onNotify: (msg: string) => void;
}

type BridgeTab = "export" | "import";

export const ExternalAgentModal: React.FC<ExternalAgentModalProps> = ({
  project,
  vault,
  onApplyPatch,
  onClose,
  onNotify,
}) => {
  const [tab, setTab] = useState<BridgeTab>("export");
  const [userGoal, setUserGoal] = useState<string>(
    "Hãy thiết kế thêm 1 nhân vật mới và 2 trường đoạn kịch tính nối tiếp câu chuyện hiện tại, giữ nguyên Style Lock.",
  );
  const [rawInput, setRawInput] = useState<string>("");

  const handoffText = useMemo(
    () => buildExternalAgentHandoffPrompt(project, vault, userGoal),
    [project, vault, userGoal],
  );

  const parsedPreview = useMemo(() => {
    if (!rawInput.trim()) return null;
    return parseExternalAgentPayload(rawInput);
  }, [rawInput]);

  const handleCopyPrompt = async () => {
    try {
      await navigator.clipboard.writeText(handoffText);
      onNotify("Đã copy toàn bộ Ngữ cảnh & Schema cho Agent ngoài (Antigravity / Claude / Cursor)!");
    } catch {
      onNotify("Không thể ghi clipboard — hãy bôi đen và copy trực tiếp trong khung bên dưới.");
    }
  };

  const handleDownloadBundle = () => {
    const json = exportOpenMontageProjectJson(project);
    const blob = new Blob([json], { type: "application/json;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `${project.id}.openmontage.json`;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
    onNotify("Đã tải xuống gói .openmontage.json để đưa cho Agent ngoài!");
  };

  const handleLoadSampleJson = () => {
    setRawInput(
      JSON.stringify(
        {
          addCharacters: [
            {
              name: "Tiến Sĩ Vy",
              role: "Chuyên gia Giải mã Thời gian",
              appearance: "Nữ khoa học gia 30 tuổi, tóc búi cao, kính dữ liệu AR ánh hổ phách",
              outfit: "Áo khoác phòng lab màu xám bạc có huy hiệu đồng",
              visualDnaPrompt:
                "Dr. Vy, 30yo Vietnamese astrophysicist, sleek tied-back dark hair, glowing amber AR glasses, silver-grey lab coat",
              voiceGender: "female",
              color: "#5ebd6b",
            },
          ],
          addScenes: [
            {
              actTitle: "Hồi Bổ Sung · Giải Mã",
              title: "Phát Hiện Dữ Liệu Ngược Chiều",
              durationSec: 6,
              dialogue: "Vy: Tần số này không đi từ vũ trụ — nó đang phát ra từ tầng hầm trạm 7!",
              visualAction:
                "Close-up on Dr. Vy adjusting glowing amber holographic waveforms beside Minh Khoi",
              cameraMove: "dolly-in",
              transition: "cut",
            },
          ],
        },
        null,
        2,
      ),
    );
  };

  const handleApply = () => {
    const res = parseExternalAgentPayload(rawInput);
    if (!res.ok) {
      onNotify(res.error);
      return;
    }
    const applied = applyExternalAgentPatch(project, vault, res.patch);
    onApplyPatch(applied.project, applied.vault, res.summary);
    onClose();
  };

  return (
    <div
      className="as-modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label="Cộng tác với AI Agent ngoài"
      onClick={onClose}
    >
      <div className="as-modal-card" onClick={(e) => e.stopPropagation()}>
        <div className="as-card-header">
          <div>
            <h3 className="as-card-title">🔌 Làm việc cùng AI Agent Ngoài</h3>
            <p style={{ margin: "3px 0 0", fontSize: 12, color: "var(--t3)" }}>
              Trao đổi 2 chiều giữa Sublix và Antigravity, Claude Code, Cursor hoặc OpenMontage CLI.
            </p>
          </div>
          <button type="button" className="as-btn as-btn-sm" onClick={onClose}>
            ✕ Đóng
          </button>
        </div>

        <div className="as-subtabs">
          <button
            type="button"
            className={`as-subtab-btn${tab === "export" ? " active" : ""}`}
            onClick={() => setTab("export")}
          >
            1. Gửi ngữ cảnh cho Agent ngoài
          </button>
          <button
            type="button"
            className={`as-subtab-btn${tab === "import" ? " active" : ""}`}
            onClick={() => setTab("import")}
          >
            2. Nhập kết quả JSON từ Agent ngoài
          </button>
        </div>

        {tab === "export" ? (
          <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
            <div className="as-field">
              <label className="as-label">Mục tiêu bạn muốn nhờ Agent ngoài hỗ trợ</label>
              <input
                className="as-input"
                value={userGoal}
                onChange={(e) => setUserGoal(e.target.value)}
              />
            </div>

            <div className="as-field">
              <label className="as-label">
                Gói ngữ cảnh (đã kèm Lock Bible, Kịch bản, Kho & JSON Schema chuẩn)
              </label>
              <textarea
                className="as-textarea as-mono"
                rows={12}
                readOnly
                value={handoffText}
              />
            </div>

            <div style={{ display: "flex", justifyContent: "space-between", gap: 10, flexWrap: "wrap" }}>
              <button
                type="button"
                className="as-btn"
                onClick={handleDownloadBundle}
              >
                💾 Tải .openmontage.json
              </button>
              <div style={{ display: "flex", gap: 8 }}>
                <button
                  type="button"
                  className="as-btn as-btn-soft"
                  onClick={() => setTab("import")}
                >
                  Sang bước Dán kết quả ›
                </button>
                <button
                  type="button"
                  className="as-btn as-btn-primary"
                  onClick={() => void handleCopyPrompt()}
                >
                  📋 Copy toàn bộ ngữ cảnh
                </button>
              </div>
            </div>
          </div>
        ) : (
          <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
              <span className="as-label">
                Dán phản hồi của Agent ngoài (hỗ trợ cả JSON thuần hoặc khối ```json ... ```)
              </span>
              <button
                type="button"
                className="as-btn as-btn-sm"
                onClick={handleLoadSampleJson}
              >
                🧪 Nạp mẫu thử nhanh
              </button>
            </div>

            <textarea
              className="as-textarea as-mono"
              rows={11}
              value={rawInput}
              onChange={(e) => setRawInput(e.target.value)}
              placeholder='Dán ```json { "addCharacters": [...], "addScenes": [...] } ``` vào đây...'
            />

            {parsedPreview && (
              <div
                className={`as-badge ${parsedPreview.ok ? "ok" : "warn"}`}
                style={{ padding: "8px 12px", fontSize: 12 }}
              >
                {parsedPreview.ok ? `✅ ${parsedPreview.summary}` : `⚠ ${parsedPreview.error}`}
              </div>
            )}

            <div style={{ display: "flex", justifyContent: "flex-end", gap: 8 }}>
              <button type="button" className="as-btn" onClick={() => setTab("export")}>
                ‹ Quay lại Copy ngữ cảnh
              </button>
              <button
                type="button"
                className="as-btn as-btn-primary"
                disabled={!parsedPreview?.ok}
                onClick={handleApply}
              >
                ✨ Áp dụng vào Dự án & Kho
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};
