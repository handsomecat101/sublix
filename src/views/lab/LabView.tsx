import React, { useState } from "react";
import { TemplateLibrary } from "./TemplateLibrary";
import { LabWizard } from "./wizard/LabWizard";
import { ShortsWizard } from "./shorts/ShortsWizard";
import { AgentStudioView } from "./agentStudio/AgentStudioView";
import type { PersistedTab } from "../../lib/studio/sessionStore";
import "./lab.css";
import "./agentStudio/agentStudio.css";

interface LabViewProps {
  onNavigateToStudio?: (
    projectName?: string,
    options?: { prebuiltTab?: PersistedTab | null },
  ) => void;
  onOpenSettings?: () => void;
}

type LabMode = "agent" | "templates";

export const LabView: React.FC<LabViewProps> = ({ onNavigateToStudio, onOpenSettings }) => {
  const [mode, setMode] = useState<LabMode>("agent");
  const [activeTemplateId, setActiveTemplateId] = useState<string | null>(null);

  const handleSelectTemplate = (templateId: string) => {
    if (templateId === "ai-agent-studio") {
      setMode("agent");
      setActiveTemplateId(null);
      return;
    }
    setActiveTemplateId(templateId);
  };

  const handleOpenDraft = (_draftId: string) => {
    // Khi mở bản nháp gần đây, tự động vào mẫu recap-game
    setMode("templates");
    setActiveTemplateId("recap-game");
  };

  const handleBackToLibrary = () => {
    setActiveTemplateId(null);
  };

  return (
    <div className="lab-view">
      <div className="lab-mode-strip" role="tablist" aria-label="Chế độ Xưởng AI">
        <div className="lab-mode-tabs">
          <button
            type="button"
            role="tab"
            aria-selected={mode === "agent"}
            className={`lab-mode-btn${mode === "agent" ? " active" : ""}`}
            onClick={() => setMode("agent")}
          >
            <span>🤖 Xưởng Phim AI Agent (OpenMontage)</span>
            <span className="lab-mode-tag">AI Agent-First</span>
          </button>

          <button
            type="button"
            role="tab"
            aria-selected={mode === "templates"}
            className={`lab-mode-btn${mode === "templates" ? " active" : ""}`}
            onClick={() => setMode("templates")}
          >
            <span>🎬 Mẫu Dựng Có Sẵn (Recap / Reel)</span>
          </button>
        </div>

        <div className="lab-mode-meta">
          <span>
            {mode === "agent"
              ? "OpenMontage Lock Bible · Dzine v2.0 · Sublix Timeline"
              : "Quy trình dựng từ video nguồn có sẵn"}
          </span>
        </div>
      </div>

      {mode === "agent" ? (
        <AgentStudioView onNavigateToStudio={onNavigateToStudio} />
      ) : activeTemplateId === null ? (
        <TemplateLibrary
          onSelectTemplate={handleSelectTemplate}
          onOpenDraft={handleOpenDraft}
        />
      ) : activeTemplateId === "reel-highlight" ? (
        <ShortsWizard onBackToLibrary={handleBackToLibrary} />
      ) : (
        <LabWizard
          templateId={activeTemplateId}
          onBackToLibrary={handleBackToLibrary}
          onOpenStudioProject={onNavigateToStudio}
          onOpenSettings={onOpenSettings}
        />
      )}
    </div>
  );
};

export default LabView;
