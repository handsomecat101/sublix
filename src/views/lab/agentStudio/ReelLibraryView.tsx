import React, { useMemo, useState } from "react";
import {
  REEL_CATEGORY_TABS,
  REEL_LIBRARY_TEMPLATES,
  filterReelLibrary,
  type ReelCategoryId,
  type ReelLibraryTemplate,
} from "./reelLibraryCatalog";
import type { AspectRatioId } from "./types";

interface ReelLibraryViewProps {
  activeProjectTitle: string;
  onCreateProjectFromTemplate: (template: ReelLibraryTemplate) => void;
  onApplyTemplateToProject: (template: ReelLibraryTemplate) => void;
  onBackToWorkspace: () => void;
}

const RATIO_FILTERS: Array<{ id: AspectRatioId | "all"; label: string }> = [
  { id: "all", label: "Mọi tỷ lệ" },
  { id: "9:16", label: "📱 9:16 Dọc (Reels)" },
  { id: "16:9", label: "🖥 16:9 Ngang" },
  { id: "21:9", label: "🎬 21:9 Cinema" },
];

const TemplateVisualMockup: React.FC<{ template: ReelLibraryTemplate }> = ({
  template,
}) => {
  const accent = template.accentHex;

  if (template.mockupKind === "artwork" && template.previewImageUrl) {
    return (
      <div className="as-tpl-visual">
        <img src={template.previewImageUrl} alt={template.title} />
        <div className="as-tpl-visual-scrim" />
      </div>
    );
  }

  return (
    <div
      className={`as-tpl-visual is-svg${
        template.aspectRatio === "9:16" ? " is-vertical" : ""
      }`}
    >
      <svg viewBox="0 0 220 140" className="as-tpl-svg" aria-hidden="true">
        <defs>
          <linearGradient id={`bg-${template.id}`} x1="0" y1="0" x2="1" y2="1">
            <stop offset="0%" stopColor="#1b1510" />
            <stop offset="100%" stopColor="#0d0a08" />
          </linearGradient>
        </defs>
        <rect width="220" height="140" fill={`url(#bg-${template.id})`} />
        <circle cx="185" cy="24" r="46" fill={accent} fillOpacity="0.12" />

        {template.mockupKind === "infographic-bars" && (
          <g>
            <text x="16" y="34" fill={accent} fontSize="22" fontWeight="900">
              +240%
            </text>
            <text x="16" y="49" fill="#cbbda7" fontSize="9">
              Tỷ lệ xem hết 3 giây đầu
            </text>
            <rect x="20" y="96" width="24" height="28" rx="4" fill="#3a3026" />
            <rect x="54" y="80" width="24" height="44" rx="4" fill="#6e573b" />
            <rect x="88" y="64" width="24" height="60" rx="4" fill={accent} fillOpacity="0.72" />
            <rect x="122" y="48" width="24" height="76" rx="4" fill={accent} />
            <polyline
              fill="none"
              stroke="#38bdf8"
              strokeWidth="2.5"
              points="32,90 66,74 100,56 134,40"
            />
            <rect x="158" y="62" width="46" height="14" rx="4" fill="#231c15" stroke={accent} />
            <rect x="158" y="82" width="46" height="14" rx="4" fill="#231c15" stroke="#38bdf8" />
          </g>
        )}

        {template.mockupKind === "kinetic-type" && (
          <g textAnchor="middle">
            <rect x="44" y="18" width="132" height="24" rx="5" fill={accent} fillOpacity="0.18" />
            <text x="110" y="35" fill={accent} fontSize="14" fontWeight="900">
              DỪNG LẠI 3S!
            </text>
            <text x="110" y="68" fill="#f6f0e4" fontSize="20" fontWeight="900">
              CHỮ NHẢY BEAT
            </text>
            <rect x="56" y="82" width="108" height="24" rx="6" fill="#e8a33d" />
            <text x="110" y="98" fill="#161009" fontSize="12" fontWeight="900">
              TỪ KHÓA LỚN
            </text>
            <text x="110" y="124" fill="#9e917d" fontSize="9">
              Kinetic Caption · Word Highlight
            </text>
          </g>
        )}

        {template.mockupKind === "split-vs" && (
          <g>
            <rect x="12" y="14" width="92" height="112" rx="8" fill="#231919" stroke="#fb7185" strokeOpacity="0.45" />
            <text x="58" y="36" textAnchor="middle" fill="#fb7185" fontSize="11" fontWeight="800">
              A · THỦ CÔNG
            </text>
            <rect x="26" y="50" width="64" height="8" rx="3" fill="#4f3b3b" />
            <rect x="26" y="66" width="50" height="8" rx="3" fill="#4f3b3b" />
            <text x="58" y="102" textAnchor="middle" fill="#fca5a5" fontSize="14" fontWeight="800">
              4 GIỜ
            </text>

            <rect x="116" y="14" width="92" height="112" rx="8" fill="#16221b" stroke="#48d597" strokeOpacity="0.55" />
            <text x="162" y="36" textAnchor="middle" fill="#48d597" fontSize="11" fontWeight="800">
              B · AI AGENT
            </text>
            <rect x="130" y="50" width="64" height="8" rx="3" fill="#264e3a" />
            <rect x="130" y="66" width="64" height="8" rx="3" fill="#48d597" />
            <text x="162" y="102" textAnchor="middle" fill="#8ee0b5" fontSize="14" fontWeight="800">
              10 PHÚT
            </text>

            <circle cx="110" cy="70" r="14" fill={accent} />
            <text x="110" y="74" textAnchor="middle" fill="#161009" fontSize="10" fontWeight="900">
              VS
            </text>
          </g>
        )}

        {template.mockupKind === "viral-hook" && (
          <g>
            <rect x="20" y="18" width="180" height="32" rx="8" fill={accent} fillOpacity="0.2" stroke={accent} />
            <text x="110" y="38" textAnchor="middle" fill="#ffd6de" fontSize="12" fontWeight="900">
              ⚡ HOOK 3 GIÂY ĐẦU
            </text>
            <rect x="34" y="60" width="152" height="22" rx="6" fill="#211b15" />
            <text x="110" y="75" textAnchor="middle" fill="#f6f0e4" fontSize="10">
              Nỗi đau → Giải pháp bất ngờ
            </text>
            <rect x="52" y="92" width="116" height="26" rx="13" fill={accent} />
            <text x="110" y="109" textAnchor="middle" fill="#161009" fontSize="10.5" fontWeight="900">
              👉 PAYOFF & CTA
            </text>
          </g>
        )}

        {template.mockupKind === "top-listicle" && (
          <g>
            <rect x="20" y="18" width="180" height="28" rx="7" fill="#1f1929" stroke={accent} strokeOpacity="0.55" />
            <circle cx="38" cy="32" r="9" fill={accent} />
            <text x="38" y="36" textAnchor="middle" fill="#161009" fontSize="10" fontWeight="900">3</text>
            <rect x="56" y="28" width="120" height="8" rx="4" fill="#463a5c" />

            <rect x="20" y="54" width="180" height="28" rx="7" fill="#1f1929" stroke={accent} strokeOpacity="0.7" />
            <circle cx="38" cy="68" r="9" fill={accent} />
            <text x="38" y="72" textAnchor="middle" fill="#161009" fontSize="10" fontWeight="900">2</text>
            <rect x="56" y="64" width="132" height="8" rx="4" fill="#635185" />

            <rect x="16" y="90" width="188" height="34" rx="8" fill="#2c203e" stroke={accent} strokeWidth="1.5" />
            <circle cx="36" cy="107" r="10" fill="#e8a33d" />
            <text x="36" y="111" textAnchor="middle" fill="#161009" fontSize="11" fontWeight="900">1</text>
            <text x="56" y="111" fill="#f6f0e4" fontSize="11" fontWeight="800">
              TOP #1 QUAN TRỌNG NHẤT
            </text>
          </g>
        )}

        {template.mockupKind === "diagram-flow" && (
          <g>
            <rect x="14" y="48" width="54" height="44" rx="8" fill="#19251f" stroke={accent} />
            <text x="41" y="74" textAnchor="middle" fill="#8ee0b5" fontSize="10" fontWeight="800">INPUT</text>
            <line x1="68" y1="70" x2="83" y2="70" stroke={accent} strokeWidth="2" />
            <rect x="83" y="42" width="56" height="56" rx="8" fill="#242015" stroke="#e8a33d" />
            <text x="111" y="74" textAnchor="middle" fill="#f3c57c" fontSize="10" fontWeight="800">EXPLAIN</text>
            <line x1="139" y1="70" x2="154" y2="70" stroke={accent} strokeWidth="2" />
            <rect x="154" y="48" width="52" height="44" rx="8" fill="#17242c" stroke="#38bdf8" />
            <text x="180" y="74" textAnchor="middle" fill="#7dd3fc" fontSize="10" fontWeight="800">RESULT</text>
          </g>
        )}

        {template.mockupKind === "docu-archive" && (
          <g>
            <rect x="26" y="16" width="168" height="82" rx="6" fill="#231c12" stroke={accent} strokeOpacity="0.6" />
            <rect x="34" y="24" width="152" height="56" rx="4" fill="#15100b" />
            <text x="110" y="50" textAnchor="middle" fill="#f3c57c" fontSize="16" fontWeight="900">
              1969 · ARCHIVE
            </text>
            <text x="110" y="66" textAnchor="middle" fill="#9e917d" fontSize="8.5">
              Ken Burns Slow Zoom · Tư liệu lịch sử
            </text>
            <rect x="26" y="106" width="168" height="20" rx="4" fill="#110d09" stroke={accent} strokeOpacity="0.4" />
            <text x="110" y="120" textAnchor="middle" fill="#f6f0e4" fontSize="9.5">
              “Tín hiệu kéo dài đúng 72 giây...”
            </text>
          </g>
        )}

        {template.mockupKind === "podcast-wave" && (
          <g>
            <circle cx="110" cy="40" r="18" fill="#18232d" stroke={accent} strokeWidth="1.5" />
            <text x="110" y="45" textAnchor="middle" fill={accent} fontSize="16">🎙</text>
            {[28, 42, 56, 70, 84, 98, 112, 126, 140, 154, 168, 182].map((x, idx) => {
              const h = [14, 24, 34, 18, 38, 28, 40, 22, 32, 18, 26, 14][idx];
              return (
                <rect
                  key={x}
                  x={x}
                  y={88 - h / 2}
                  width="6"
                  height={h}
                  rx="3"
                  fill={idx % 2 === 0 ? accent : "#e8a33d"}
                />
              );
            })}
            <text x="110" y="126" textAnchor="middle" fill="#f6f0e4" fontSize="10" fontWeight="700">
              “Bí quyết tập trung vào tinh hoa”
            </text>
          </g>
        )}

        {template.mockupKind === "ui-spotlight" && (
          <g>
            <rect x="22" y="18" width="176" height="104" rx="10" fill="#161310" stroke={accent} strokeOpacity="0.65" />
            <circle cx="36" cy="30" r="3" fill="#fb7185" />
            <circle cx="46" cy="30" r="3" fill="#fbbf24" />
            <circle cx="56" cy="30" r="3" fill="#34d399" />
            <rect x="34" y="44" width="90" height="40" rx="6" fill="#231c14" stroke={accent} strokeOpacity="0.4" />
            <rect x="132" y="44" width="54" height="40" rx="6" fill="#1f2937" />
            <rect x="34" y="92" width="152" height="18" rx="5" fill={accent} />
            <text x="110" y="104" textAnchor="middle" fill="#161009" fontSize="9.5" fontWeight="900">
              LAUNCH NOW · 8K UI ZOOM
            </text>
          </g>
        )}

        {template.mockupKind === "before-after" && (
          <g>
            <rect x="16" y="18" width="94" height="104" rx="7" fill="#262626" />
            <text x="63" y="40" textAnchor="middle" fill="#a3a3a3" fontSize="10" fontWeight="800">BEFORE</text>
            <circle cx="63" cy="76" r="20" fill="#404040" />
            <rect x="110" y="18" width="94" height="104" rx="7" fill="#13251e" stroke={accent} strokeWidth="1.5" />
            <text x="157" y="40" textAnchor="middle" fill={accent} fontSize="10" fontWeight="900">AFTER ✨</text>
            <circle cx="157" cy="76" r="20" fill={accent} fillOpacity="0.85" />
            <line x1="110" y1="14" x2="110" y2="126" stroke="#f6f0e4" strokeWidth="2" strokeDasharray="4 3" />
          </g>
        )}
      </svg>
    </div>
  );
};

export const ReelLibraryView: React.FC<ReelLibraryViewProps> = ({
  activeProjectTitle,
  onCreateProjectFromTemplate,
  onApplyTemplateToProject,
  onBackToWorkspace,
}) => {
  const [category, setCategory] = useState<ReelCategoryId>("all");
  const [aspectRatio, setAspectRatio] = useState<AspectRatioId | "all">("all");
  const [query, setQuery] = useState<string>("");

  const filtered = useMemo(
    () =>
      filterReelLibrary(REEL_LIBRARY_TEMPLATES, {
        category,
        aspectRatio,
        query,
      }),
    [category, aspectRatio, query],
  );

  return (
    <main className="as-center-stage">
      <header className="as-stage-header">
        <div className="as-stage-header-info">
          <div className="as-stage-kicker">
            <span>📚 THƯ VIỆN MẪU OPENMONTAGE × HYPERFRAMES</span>
            <span>·</span>
            <span>Dự án đang mở: {activeProjectTitle}</span>
          </div>
          <h2 className="as-stage-heading">Thư viện Thể loại Reel, Infographic & Video Ngắn</h2>
          <p className="as-stage-desc">
            Duyệt 12 khuôn mẫu dựng phim & đồ họa chuyển động (Infographic số liệu, Kinetic Text, Split VS, Hook 3s, Explainer, Podcast, Anime). Bấm chọn để xếp sẵn trường đoạn lên Live Timeline ngay.
          </p>
        </div>

        <div className="as-stage-actions">
          <button
            type="button"
            className="as-btn as-btn-soft"
            onClick={onBackToWorkspace}
          >
            ← Quay lại Dự án
          </button>
        </div>
      </header>

      <div className="as-stage-scroll">
        <div className="as-card" style={{ gap: 10 }}>
          <div
            style={{
              display: "flex",
              alignItems: "center",
              justifyContent: "space-between",
              gap: 10,
              flexWrap: "wrap",
            }}
          >
            <div className="as-subtabs" style={{ borderBottom: "none", paddingBottom: 0 }}>
              {REEL_CATEGORY_TABS.map((tab) => (
                <button
                  key={tab.id}
                  type="button"
                  className={`as-subtab-btn${category === tab.id ? " active" : ""}`}
                  onClick={() => setCategory(tab.id)}
                >
                  {tab.label}
                </button>
              ))}
            </div>

            <div style={{ flex: "1 1 200px", maxWidth: 320 }}>
              <input
                type="search"
                className="as-input"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="🔍 Tìm mẫu Infographic, Hook, Podcast..."
                aria-label="Tìm kiếm trong thư viện mẫu Reel"
              />
            </div>
          </div>

          <div className="as-chip-row">
            <span className="as-label">Khung hình:</span>
            {RATIO_FILTERS.map((rf) => (
              <button
                key={rf.id}
                type="button"
                className={`as-lock-chip clickable${
                  aspectRatio === rf.id ? " locked" : ""
                }`}
                onClick={() => setAspectRatio(rf.id)}
              >
                {rf.label}
              </button>
            ))}
            <span style={{ marginLeft: "auto", fontSize: 11.5, color: "var(--t3)" }}>
              Hiển thị <strong>{filtered.length}</strong>/{REEL_LIBRARY_TEMPLATES.length} mẫu
            </span>
          </div>
        </div>

        {filtered.length === 0 ? (
          <div className="as-card" style={{ textAlign: "center", padding: 36, color: "var(--t3)" }}>
            Không có mẫu nào khớp bộ lọc. Hãy chọn <strong>"Tất cả mẫu"</strong> hoặc xóa từ khóa tìm kiếm.
          </div>
        ) : (
          <div className="as-tpl-grid">
            {filtered.map((tpl) => (
              <article key={tpl.id} className="as-tpl-card">
                <div className="as-tpl-visual-wrap">
                  <TemplateVisualMockup template={tpl} />
                  <span className="as-badge accent as-tpl-cat-float">
                    {tpl.categoryLabel}
                  </span>
                  <span className="as-badge as-tpl-ratio-float">
                    {tpl.aspectRatio} · {tpl.durationSec}s
                  </span>
                </div>

                <div className="as-tpl-body">
                  <div>
                    <h4 className="as-tpl-title">{tpl.title}</h4>
                    <div className="as-tpl-ref as-mono">{tpl.openMontageRef}</div>
                  </div>

                  <p className="as-tpl-summary">{tpl.summary}</p>

                  <div className="as-chip-row">
                    {tpl.highlights.map((h) => (
                      <span key={h} className="as-badge">
                        {h}
                      </span>
                    ))}
                  </div>

                  <div className="as-tpl-beats">
                    {tpl.beats.map((b, i) => (
                      <span key={`${tpl.id}-b-${i}`} className="as-tpl-beat-pill">
                        {i + 1}. {b.actTitle} ({b.durationSec}s)
                      </span>
                    ))}
                  </div>

                  <div className="as-tpl-actions">
                    <button
                      type="button"
                      className="as-btn as-btn-sm as-btn-primary"
                      onClick={() => onCreateProjectFromTemplate(tpl)}
                    >
                      🚀 Tạo dự án từ mẫu này
                    </button>
                    <button
                      type="button"
                      className="as-btn as-btn-sm as-btn-soft"
                      onClick={() => onApplyTemplateToProject(tpl)}
                      title={`Áp bố cục ${tpl.beats.length} đoạn vào "${activeProjectTitle}"`}
                    >
                      📋 Áp vào dự án mở
                    </button>
                  </div>
                </div>
              </article>
            ))}
          </div>
        )}
      </div>
    </main>
  );
};
