import React, { useCallback, useEffect, useRef, useState } from "react";
import { labApi, type AnalyzeStageProgress } from "../labApi";
import { isLabMockMode } from "../labModel";
import {
  downloaderDownloadsDir,
  onShortsDone,
  onShortsError,
  onShortsProgress,
  shortsBuild,
  shortsCancel,
  sublix,
  type ShortsProgressEvent,
} from "../../../lib/tauri";
import {
  buildShortsRequest,
  defaultOutputDir,
  defaultSelectedKeys,
  fileBaseName,
  mockShortsWindows,
  selectShortsWindows,
  toShortsAnalysis,
  validateShortsSetup,
  type ShortsAnalysisInput,
  type ShortsSetup,
  type ShortsSuggestion,
} from "../../../lib/lab/shortsModel";
import { ShortsSourcePanel } from "./ShortsSourcePanel";
import { ShortsReviewPanel } from "./ShortsReviewPanel";
import { ShortsProgressPanel } from "./ShortsProgressPanel";
import { ShortsResultPanel, type ShortsBuildResult } from "./ShortsResultPanel";
import { ShortsStepBar } from "./ShortsStepBar";
import "./shorts.css";
import "./shorts-clips.css";
import "./shorts-result.css";

type ShortsPhase = "source" | "review" | "rendering" | "done";

interface ShortsWizardProps {
  onBackToLibrary: () => void;
}

const INITIAL_SETUP: ShortsSetup = { sourcePath: "", outputDir: "", profileSec: 60, canvasMode: "blur", captionPreset: "pop-amber", hookText: "" };

export const ShortsWizard: React.FC<ShortsWizardProps> = ({ onBackToLibrary }) => {
  const [setup, setSetup] = useState<ShortsSetup>(INITIAL_SETUP);
  const [phase, setPhase] = useState<ShortsPhase>("source");
  const [analysis, setAnalysis] = useState<ShortsAnalysisInput | null>(null);
  const [suggestions, setSuggestions] = useState<ShortsSuggestion[]>([]);
  const [selectedKeys, setSelectedKeys] = useState<Set<string>>(new Set());
  const [selectionNotes, setSelectionNotes] = useState<string[]>([]);
  const [isAnalyzing, setIsAnalyzing] = useState(false);
  const [analyzeProgress, setAnalyzeProgress] = useState<AnalyzeStageProgress>();
  const [error, setError] = useState<string | null>(null);
  const [buildError, setBuildError] = useState<string | null>(null);
  const [buildProgress, setBuildProgress] = useState<ShortsProgressEvent | null>(null);
  const [result, setResult] = useState<ShortsBuildResult | null>(null);
  const [cancelling, setCancelling] = useState(false);

  const abortRef = useRef<AbortController | null>(null);
  const runRef = useRef<string | null>(null);
  const unlistenersRef = useRef<Array<() => void>>([]);
  const mountedRef = useRef(true);

  const clearListeners = useCallback(() => {
    for (const unlisten of unlistenersRef.current) unlisten();
    unlistenersRef.current = [];
  }, []);

  useEffect(() => {
    mountedRef.current = true;
    let cancelled = false;
    downloaderDownloadsDir()
      .then((dir) => {
        if (cancelled) return;
        setSetup((prev) => (prev.outputDir ? prev : { ...prev, outputDir: defaultOutputDir(dir) }));
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
      mountedRef.current = false;
      abortRef.current?.abort();
      clearListeners();
      if (runRef.current) void shortsCancel(runRef.current);
    };
  }, [clearListeners]);

  const sourceName = setup.sourcePath.split(/[\\/]/).filter(Boolean).pop() ?? "";

  const handleChange = (patch: Partial<ShortsSetup>) => {
    setSetup((prev) => ({ ...prev, ...patch }));
    if (patch.profileSec && patch.profileSec !== setup.profileSec && analysis) {
      const next = selectShortsWindows(analysis, patch.profileSec);
      setSuggestions(next.windows);
      setSelectedKeys(new Set(defaultSelectedKeys(next.windows)));
      setSelectionNotes(next.notes);
    }
  };

  const handlePickSource = async () => {
    try {
      const path = await sublix.selectMediaFile();
      if (!path) return;
      setSetup((prev) => ({ ...prev, sourcePath: path }));
      setAnalysis(null);
      setSuggestions([]);
      setSelectedKeys(new Set());
      setResult(null);
      setError(null);
      setPhase("source");
    } catch (err) {
      setError(`Không mở được hộp chọn file: ${err instanceof Error ? err.message : String(err)}`);
    }
  };

  const handleAnalyze = async () => {
    if (!setup.sourcePath.trim()) {
      setError("Chọn một video dài trước khi phân tích.");
      return;
    }
    setError(null);
    setIsAnalyzing(true);
    setAnalyzeProgress(undefined);
    setBuildError(null);
    const controller = new AbortController();
    abortRef.current = controller;
    try {
      const result = await labApi.analyze(
        {
          sourceInputs: [{ path: setup.sourcePath, name: sourceName, studioProject: null }],
          gameName: fileBaseName(setup.sourcePath),
          webSearch: false,
        },
        (progress) => setAnalyzeProgress(progress),
        controller.signal,
      );
      if (controller.signal.aborted) return;
      const input = toShortsAnalysis(result);
      const selection = input.sources.length > 0
        ? selectShortsWindows(input, setup.profileSec)
        : isLabMockMode()
          ? { windows: mockShortsWindows(600, setup.profileSec), considered: 3, notes: ["Chế độ demo: cửa sổ mẫu để kiểm giao diện."] }
          : selectShortsWindows(input, setup.profileSec);
      if (selection.windows.length === 0) {
        setError(selection.notes[0] ?? "Không tìm thấy cửa sổ clip phù hợp.");
        return;
      }
      setAnalysis(input);
      setSuggestions(selection.windows);
      setSelectedKeys(new Set(defaultSelectedKeys(selection.windows)));
      setSelectionNotes(selection.notes);
      setPhase("review");
    } catch (err) {
      if (!controller.signal.aborted) {
        setError(`Phân tích thất bại: ${err instanceof Error ? err.message : String(err)}`);
      }
    } finally {
      if (mountedRef.current) setIsAnalyzing(false);
      abortRef.current = null;
    }
  };

  const handleCancelAnalyze = () => {
    abortRef.current?.abort();
    setIsAnalyzing(false);
  };

  const selectedWindows = suggestions.filter((window) => selectedKeys.has(window.key));

  const handleBuild = async () => {
    const selected = suggestions.filter((window) => selectedKeys.has(window.key));
    const validation = validateShortsSetup(setup, selected.length);
    if (validation) {
      setBuildError(validation);
      return;
    }
    clearListeners();
    setBuildError(null);
    setBuildProgress(null);
    setCancelling(false);
    setResult(null);
    runRef.current = null;
    setPhase("rendering");
    try {
      unlistenersRef.current.push(
        await onShortsProgress((event) => {
          if (!mountedRef.current) return;
          if (!runRef.current || event.runId === runRef.current) setBuildProgress(event);
        }),
        await onShortsDone((event) => {
          if (!mountedRef.current) return;
          if (runRef.current && event.runId !== runRef.current) return;
          clearListeners();
          runRef.current = null;
          setResult({ manifestPath: event.manifestPath, clips: event.clips });
          setPhase("done");
        }),
        await onShortsError((event) => {
          if (!mountedRef.current) return;
          if (runRef.current && event.runId !== runRef.current) return;
          clearListeners();
          runRef.current = null;
          setBuildError(event.message || "Render clip thất bại.");
          setPhase("review");
          setCancelling(false);
        }),
      );
      const id = await shortsBuild(buildShortsRequest(setup, analysis, selected));
      runRef.current = id;
    } catch (err) {
      clearListeners();
      runRef.current = null;
      setBuildError(`Không bắt đầu render được: ${err instanceof Error ? err.message : String(err)}`);
      setPhase("review");
    }
  };

  const handleCancelBuild = async () => {
    if (!runRef.current) return;
    setCancelling(true);
    try {
      await shortsCancel(runRef.current);
    } catch (err) {
      setBuildError(`Không huỷ được: ${err instanceof Error ? err.message : String(err)}`);
      setCancelling(false);
    }
  };

  const handleOpenFolder = async () => {
    if (!result) return;
    try {
      await sublix.revealInExplorer(result.manifestPath);
    } catch (err) {
      setBuildError(`Không mở được thư mục: ${err instanceof Error ? err.message : String(err)}`);
    }
  };

  const handleBackToLibrary = () => {
    if (runRef.current) void shortsCancel(runRef.current);
    abortRef.current?.abort();
    clearListeners();
    onBackToLibrary();
  };

  const resetToSource = (clearSource: boolean) => {
    setAnalysis(null);
    setSuggestions([]);
    setSelectedKeys(new Set());
    setSelectionNotes([]);
    setResult(null);
    setError(null);
    setBuildError(null);
    setPhase("source");
    if (clearSource) setSetup((prev) => ({ ...prev, sourcePath: "", hookText: "" }));
  };

  const stepIndex = phase === "source" ? 0 : phase === "done" ? 2 : 1;

  return (
    <div className="lab-wizard shorts-wizard">
      <ShortsStepBar stepIndex={stepIndex} sourceName={sourceName} profileSec={setup.profileSec} onBack={handleBackToLibrary} />
      <div className="lab-wizard-body shorts-body">
        {phase === "source" && (
          <ShortsSourcePanel setup={setup} onChange={handleChange} onPickSource={handlePickSource}
            onAnalyze={handleAnalyze} isAnalyzing={isAnalyzing} progress={analyzeProgress}
            onCancelAnalyze={handleCancelAnalyze} error={error} />
        )}
        {phase === "review" && (
          <ShortsReviewPanel setup={setup} suggestions={suggestions} selectedKeys={selectedKeys}
            notes={selectionNotes} error={buildError} onChange={handleChange}
            onToggle={(key) => setSelectedKeys((prev) => {
              const next = new Set(prev);
              if (next.has(key)) next.delete(key); else next.add(key);
              return next;
            })}
            onSelectAll={() => setSelectedKeys(new Set(suggestions.map((window) => window.key)))}
            onClear={() => setSelectedKeys(new Set())} onBack={() => resetToSource(false)} onBuild={handleBuild} />
        )}
        {phase === "rendering" && (
          <ShortsProgressPanel progress={buildProgress} clips={selectedWindows.length}
            cancelling={cancelling} onCancel={handleCancelBuild} />
        )}
        {phase === "done" && result && (
          <ShortsResultPanel result={result} setup={setup} suggestions={suggestions} selectedKeys={selectedKeys} error={buildError}
            onOpenFolder={handleOpenFolder} onNew={() => resetToSource(true)}
            onRebuild={() => { setResult(null); setBuildError(null); setPhase("review"); }} />
        )}
      </div>
    </div>
  );
};
