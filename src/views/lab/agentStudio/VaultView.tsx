import React, { useMemo, useRef, useState } from "react";
import type { TrashedVaultItem, VaultItem, VaultItemKind } from "./types";
import { filterVaultItems } from "./vaultStore";

interface VaultViewProps {
  vault: VaultItem[];
  vaultTrash: TrashedVaultItem[];
  activeProjectTitle: string;
  loadedNamesInProject?: Set<string>;
  onAddVaultItem: (item: VaultItem) => void;
  onDeleteVaultItem: (id: string) => void;
  onRestoreVaultItem: (id: string) => void;
  onRestoreAllVaultTrash: () => void;
  onPermanentDeleteVaultItem: (id: string) => void;
  onEmptyVaultTrash: () => void;
  onReplaceVault: (items: VaultItem[]) => void;
  onImportIntoProject: (item: VaultItem) => void;
  onCreateSceneWithItem: (item: VaultItem) => void;
  onOpenLightbox: (img: { url: string; title: string; subtitle?: string }) => void;
  onBackToWorkspace: () => void;
  onNotify: (msg: string) => void;
}

const KIND_TABS: Array<{ id: VaultItemKind | "all" | "trash"; label: string }> = [
  { id: "all", label: "Tất cả" },
  { id: "character", label: "👤 Nhân vật" },
  { id: "setting", label: "🌆 Bối cảnh" },
  { id: "style", label: "🎨 Phong cách" },
  { id: "trash", label: "🗑 Thùng rác" },
];

const KIND_BADGE: Record<VaultItemKind, { text: string; cls: string }> = {
  character: { text: "👤 Nhân vật", cls: "accent" },
  setting: { text: "🌆 Bối cảnh", cls: "ok" },
  style: { text: "🎨 Phong cách", cls: "" },
};

const DEFAULT_IMG_BY_KIND: Record<VaultItemKind, string> = {
  character: "/agent-studio/char-minh-khoi.jpg",
  setting: "/agent-studio/set-station.jpg",
  style: "/agent-studio/scene-3-reveal.jpg",
};

function formatDeletedTime(iso: string): string {
  try {
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return iso;
    return d.toLocaleString("vi-VN", {
      hour: "2-digit",
      minute: "2-digit",
      day: "2-digit",
      month: "2-digit",
    });
  } catch {
    return iso;
  }
}

export const VaultView: React.FC<VaultViewProps> = ({
  vault,
  vaultTrash,
  activeProjectTitle,
  loadedNamesInProject,
  onAddVaultItem,
  onDeleteVaultItem,
  onRestoreVaultItem,
  onRestoreAllVaultTrash,
  onPermanentDeleteVaultItem,
  onEmptyVaultTrash,
  onReplaceVault,
  onImportIntoProject,
  onCreateSceneWithItem,
  onOpenLightbox,
  onBackToWorkspace,
  onNotify,
}) => {
  const [kindFilter, setKindFilter] = useState<VaultItemKind | "all" | "trash">("all");
  const [query, setQuery] = useState<string>("");
  const [selectedTag, setSelectedTag] = useState<string>("");
  const [showCreateForm, setShowCreateForm] = useState<boolean>(false);
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);
  const [confirmPermDeleteId, setConfirmPermDeleteId] = useState<string | null>(null);
  const [confirmEmptyTrash, setConfirmEmptyTrash] = useState<boolean>(false);
  const [lastTrashed, setLastTrashed] = useState<{ id: string; name: string } | null>(null);

  const [newKind, setNewKind] = useState<VaultItemKind>("character");
  const [newName, setNewName] = useState<string>("");
  const [newSubtitle, setNewSubtitle] = useState<string>("");
  const [newTags, setNewTags] = useState<string>("");
  const [newImageUrl, setNewImageUrl] = useState<string>("");
  const [newPromptDna, setNewPromptDna] = useState<string>("");

  const fileInputRef = useRef<HTMLInputElement | null>(null);

  const allTags = useMemo(() => {
    const set = new Set<string>();
    for (const item of vault) {
      for (const t of item.tags) set.add(t);
    }
    return Array.from(set).slice(0, 14);
  }, [vault]);

  const isTrashTab = kindFilter === "trash";

  const filtered = useMemo(
    () =>
      isTrashTab
        ? []
        : filterVaultItems(vault, {
            kind: kindFilter,
            query,
            tag: selectedTag,
          }),
    [vault, kindFilter, isTrashTab, query, selectedTag],
  );

  const filteredTrash = useMemo(() => {
    if (!isTrashTab) return [];
    const q = query.trim().toLowerCase();
    if (!q) return vaultTrash;
    return vaultTrash.filter((entry) =>
      [entry.item.name, entry.item.subtitle, entry.item.promptDna, ...entry.item.tags]
        .join(" ")
        .toLowerCase()
        .includes(q),
    );
  }, [isTrashTab, vaultTrash, query]);

  const handleCopyDna = async (item: VaultItem) => {
    const text = `[${item.kind.toUpperCase()}: ${item.name}]\nDNA Prompt: ${item.promptDna}\nẢnh: ${item.imageUrl}`;
    try {
      await navigator.clipboard.writeText(text);
      onNotify(`Đã copy DNA của "${item.name}" — dán cho bất kỳ AI Agent nào!`);
    } catch {
      onNotify(`DNA: ${item.promptDna.slice(0, 80)}...`);
    }
  };

  const handleCreateNew = (e: React.FormEvent) => {
    e.preventDefault();
    const cleanName = newName.trim();
    if (!cleanName) {
      onNotify("Hãy nhập tên nhân vật, bối cảnh hoặc phong cách.");
      return;
    }
    const ts = new Date().toISOString();
    const tags = newTags
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    const img = newImageUrl.trim() || DEFAULT_IMG_BY_KIND[newKind];
    const dna =
      newPromptDna.trim() ||
      `${cleanName}, ${newSubtitle.trim() || "cinematic detailed visual consistency"}`;

    const created: VaultItem = {
      id: `vault_custom_${Date.now().toString(36)}`,
      kind: newKind,
      name: cleanName,
      subtitle: newSubtitle.trim() || "Lưu thủ công trong Kho Studio",
      tags: tags.length > 0 ? tags : [newKind],
      imageUrl: img,
      promptDna: dna,
      createdAt: ts,
      updatedAt: ts,
      ...(newKind === "character"
        ? {
            characterData: {
              name: cleanName,
              role: newSubtitle.trim() || "Nhân vật từ Kho",
              appearance: newSubtitle.trim() || cleanName,
              outfit: "Trang phục nhất quán theo DNA",
              visualDnaPrompt: dna,
              voiceId: "vi-VN-NamMinhNeural",
              voiceGender: "male",
              color: "#38bdf8",
              referenceImageUrl: img,
            },
          }
        : newKind === "setting"
        ? {
            settingData: {
              name: cleanName,
              description: newSubtitle.trim() || cleanName,
              lighting: "Ánh sáng điện ảnh tương phản",
              palette: "Hổ phách & xanh cyan",
              visualDnaPrompt: dna,
              referenceImageUrl: img,
            },
          }
        : {
            styleData: {
              styleName: cleanName,
              cinemaPreset: "cinematic-35mm",
              dzineModel: "Seedream 5.0 Pro",
              aspectRatio: "16:9",
              resolution: "1K",
              cameraStyle: dna,
              negativePrompt: "blurry, watermark, low resolution",
            },
          }),
    };

    onAddVaultItem(created);
    setNewName("");
    setNewSubtitle("");
    setNewTags("");
    setNewImageUrl("");
    setNewPromptDna("");
    setShowCreateForm(false);
    onNotify(`Đã lưu "${created.name}" vào Kho Nhân Vật & Bối Cảnh!`);
  };

  const handleExportVaultJson = () => {
    const json = JSON.stringify(vault, null, 2);
    const blob = new Blob([json], { type: "application/json;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "sublix-ai-vault.json";
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
    onNotify(`Đã xuất ${vault.length} mục Kho ra JSON!`);
  };

  const handleImportVaultFile = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    try {
      const text = await file.text();
      const parsed = JSON.parse(text) as unknown;
      if (!Array.isArray(parsed)) {
        onNotify("File JSON Kho không đúng định dạng mảng.");
        return;
      }
      const valid = parsed.filter(
        (x): x is VaultItem =>
          Boolean(x && typeof x === "object" && typeof (x as VaultItem).name === "string"),
      );
      if (valid.length === 0) {
        onNotify("Không tìm thấy mục Kho hợp lệ trong file.");
        return;
      }
      onReplaceVault(valid);
      onNotify(`Đã nhập ${valid.length} mục vào Kho!`);
    } catch (err) {
      onNotify(`Lỗi đọc JSON: ${err instanceof Error ? err.message : String(err)}`);
    } finally {
      e.target.value = "";
    }
  };

  return (
    <main className="as-center-stage">
      <header className="as-stage-header">
        <div className="as-stage-header-info">
          <div className="as-stage-kicker">
            <span>🏛 KHO LƯU TRỮ TOÀN CỤC</span>
            <span>·</span>
            <span>Dự án đang mở: {activeProjectTitle}</span>
          </div>
          <h2 className="as-stage-heading">Kho Nhân Vật, Bối Cảnh & Phong Cách</h2>
          <p className="as-stage-desc">
            Lưu trữ tạo hình sắc nét dùng chung cho mọi dự án. Bấm ảnh để phóng to, nạp vào Lock Bible hoặc tạo cảnh mới ngay với AI Agent.
          </p>
        </div>

        <div className="as-stage-actions">
          <button
            type="button"
            className="as-btn as-btn-primary"
            onClick={() => setShowCreateForm((v) => !v)}
          >
            {showCreateForm ? "✕ Đóng form" : "+ Lưu mục mới"}
          </button>
          <button
            type="button"
            className="as-btn as-btn-sm"
            onClick={handleExportVaultJson}
          >
            📦 Xuất Kho
          </button>
          <button
            type="button"
            className="as-btn as-btn-sm"
            onClick={() => fileInputRef.current?.click()}
          >
            📥 Nhập JSON
          </button>
          <input
            ref={fileInputRef}
            type="file"
            accept=".json,application/json"
            style={{ display: "none" }}
            onChange={(e) => void handleImportVaultFile(e)}
          />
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
        {showCreateForm && (
          <form className="as-card" onSubmit={handleCreateNew}>
            <div className="as-card-header">
              <h3 className="as-card-title">✨ Thêm Nhân Vật / Bối Cảnh / Phong Cách vào Kho</h3>
              <span className="as-badge accent">Lưu dài hạn</span>
            </div>

            <div className="as-grid-3">
              <div className="as-field">
                <label className="as-label">Phân loại</label>
                <select
                  className="as-select"
                  value={newKind}
                  onChange={(e) => setNewKind(e.target.value as VaultItemKind)}
                >
                  <option value="character">👤 Nhân vật</option>
                  <option value="setting">🌆 Bối cảnh</option>
                  <option value="style">🎨 Phong cách</option>
                </select>
              </div>
              <div className="as-field">
                <label className="as-label">Tên gọi *</label>
                <input
                  className="as-input"
                  value={newName}
                  onChange={(e) => setNewName(e.target.value)}
                  placeholder="VD: Thám Tử Lâm, Cảng Vũ Trụ..."
                />
              </div>
              <div className="as-field">
                <label className="as-label">Tags (phân cách dấu phẩy)</label>
                <input
                  className="as-input"
                  value={newTags}
                  onChange={(e) => setNewTags(e.target.value)}
                  placeholder="sci-fi, cyber, nhan-vat-chinh"
                />
              </div>
            </div>

            <div className="as-grid-2">
              <div className="as-field">
                <label className="as-label">Mô tả ngắn / Vai trò</label>
                <input
                  className="as-input"
                  value={newSubtitle}
                  onChange={(e) => setNewSubtitle(e.target.value)}
                  placeholder="VD: Thám tử tương lai mặc áo khoác dạ đen..."
                />
              </div>
              <div className="as-field">
                <label className="as-label">URL Ảnh minh họa (tùy chọn)</label>
                <input
                  className="as-input"
                  value={newImageUrl}
                  onChange={(e) => setNewImageUrl(e.target.value)}
                  placeholder="/agent-studio/char-minh-khoi.jpg hoặc http://127.0.0.1:8888/output/..."
                />
              </div>
            </div>

            <div className="as-field">
              <label className="as-label">Visual DNA Prompt (để khóa tạo ảnh đồng nhất)</label>
              <textarea
                className="as-textarea as-mono"
                rows={2}
                value={newPromptDna}
                onChange={(e) => setNewPromptDna(e.target.value)}
                placeholder="English consistent prompt DNA..."
              />
            </div>

            <div style={{ display: "flex", justifyContent: "flex-end", gap: 8 }}>
              <button
                type="button"
                className="as-btn"
                onClick={() => setShowCreateForm(false)}
              >
                Hủy
              </button>
              <button type="submit" className="as-btn as-btn-primary">
                💾 Lưu vào Kho
              </button>
            </div>
          </form>
        )}

        {/* Thanh tìm kiếm & bộ lọc */}
        <div className="as-card" style={{ gap: 10 }}>
          <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 12, flexWrap: "wrap" }}>
            <div className="as-subtabs" style={{ borderBottom: "none", paddingBottom: 0 }}>
              {KIND_TABS.map((t) => (
                <button
                  key={t.id}
                  type="button"
                  className={`as-subtab-btn${kindFilter === t.id ? " active" : ""}`}
                  onClick={() => {
                    setKindFilter(t.id);
                    setConfirmDeleteId(null);
                    setConfirmPermDeleteId(null);
                    setConfirmEmptyTrash(false);
                  }}
                >
                  {t.id === "trash" ? `${t.label} (${vaultTrash.length})` : t.label}
                </button>
              ))}
            </div>

            <div style={{ display: "flex", alignItems: "center", gap: 8, flex: "1 1 220px", minWidth: 200, maxWidth: 360 }}>
              <input
                className="as-input"
                type="search"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="🔍 Tìm tên, mô tả, DNA hoặc tag..."
                aria-label="Tìm kiếm trong Kho"
              />
            </div>
          </div>

          {!isTrashTab && allTags.length > 0 && (
            <div className="as-chip-row">
              <span className="as-label">Lọc Tag:</span>
              <button
                type="button"
                className={`as-lock-chip clickable${selectedTag === "" ? " locked" : ""}`}
                onClick={() => setSelectedTag("")}
              >
                Tất cả ({vault.length})
              </button>
              {allTags.map((tag) => (
                <button
                  key={tag}
                  type="button"
                  className={`as-lock-chip clickable${selectedTag === tag ? " setting" : ""}`}
                  onClick={() => setSelectedTag((prev) => (prev === tag ? "" : tag))}
                >
                  #{tag}
                </button>
              ))}
            </div>
          )}

          {lastTrashed && !isTrashTab && (
            <div className="as-vault-undo-banner" role="status">
              <span>
                🗑 Đã chuyển <strong>{lastTrashed.name}</strong> vào Thùng rác (dữ liệu vẫn an toàn để khôi phục).
              </span>
              <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                <button
                  type="button"
                  className="as-btn as-btn-xs as-btn-primary"
                  onClick={() => {
                    onRestoreVaultItem(lastTrashed.id);
                    setLastTrashed(null);
                  }}
                >
                  ↩ Hoàn tác ngay
                </button>
                <button
                  type="button"
                  className="as-btn as-btn-xs"
                  onClick={() => setKindFilter("trash")}
                >
                  Mở Thùng rác ({vaultTrash.length})
                </button>
                <button
                  type="button"
                  className="as-btn as-btn-xs"
                  onClick={() => setLastTrashed(null)}
                  title="Đóng thông báo"
                >
                  ✕
                </button>
              </div>
            </div>
          )}
        </div>

        {isTrashTab ? (
          <>
            <div className="as-vault-undo-banner" style={{ marginBottom: 4 }}>
              <span>
                🗑 <strong>Thùng rác Kho ({vaultTrash.length} mục)</strong> — Các mục xóa tạm đều giữ nguyên ảnh & DNA để bạn khôi phục bất cứ lúc nào.
              </span>
              {vaultTrash.length > 0 && (
                <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
                  <button
                    type="button"
                    className="as-btn as-btn-xs as-btn-primary"
                    onClick={() => {
                      onRestoreAllVaultTrash();
                      setLastTrashed(null);
                      setConfirmEmptyTrash(false);
                    }}
                  >
                    ↩ Khôi phục tất cả
                  </button>
                  {confirmEmptyTrash ? (
                    <>
                      <button
                        type="button"
                        className="as-btn as-btn-xs as-btn-danger"
                        onClick={() => {
                          onEmptyVaultTrash();
                          setConfirmEmptyTrash(false);
                        }}
                      >
                        ✓ Xác nhận xóa sạch
                      </button>
                      <button
                        type="button"
                        className="as-btn as-btn-xs"
                        onClick={() => setConfirmEmptyTrash(false)}
                      >
                        Hủy
                      </button>
                    </>
                  ) : (
                    <button
                      type="button"
                      className="as-btn as-btn-xs as-btn-danger"
                      onClick={() => setConfirmEmptyTrash(true)}
                    >
                      Dọn sạch thùng rác
                    </button>
                  )}
                </div>
              )}
            </div>

            {filteredTrash.length === 0 ? (
              <div className="as-card" style={{ textAlign: "center", padding: 36, color: "var(--t3)" }}>
                Thùng rác đang trống. Khi xóa một mục trong Kho, mục đó sẽ nằm an toàn ở đây trước khi bị xóa hẳn.
              </div>
            ) : (
              <div className="as-vault-grid">
                {filteredTrash.map((entry) => {
                  const item = entry.item;
                  const badge = KIND_BADGE[item.kind];
                  const isConfirmingPerm = confirmPermDeleteId === item.id;
                  return (
                    <article key={item.id} className="as-vault-card as-vault-trash-card">
                      <button
                        type="button"
                        className="as-vault-thumb"
                        onClick={() =>
                          onOpenLightbox({
                            url: item.imageUrl,
                            title: `${item.name} (Trong thùng rác)`,
                            subtitle: `${badge.text} · ${item.promptDna}`,
                          })
                        }
                      >
                        <img src={item.imageUrl} alt={item.name} />
                        <span className={`as-badge ${badge.cls} as-vault-kind-float`}>
                          {badge.text}
                        </span>
                        <span className="as-zoom-hint">
                          Đã xóa: {formatDeletedTime(entry.deletedAt)}
                        </span>
                      </button>

                      <div className="as-vault-body">
                        <div style={{ minWidth: 0 }}>
                          <h4 className="as-vault-title">{item.name}</h4>
                          <div className="as-vault-sub">{item.subtitle}</div>
                        </div>

                        <div className="as-vault-dna as-mono" title={item.promptDna}>
                          {item.promptDna}
                        </div>

                        {isConfirmingPerm ? (
                          <div className="as-vault-confirm-bar">
                            <span>Xóa vĩnh viễn khỏi trình duyệt?</span>
                            <div style={{ display: "flex", gap: 6 }}>
                              <button
                                type="button"
                                className="as-btn as-btn-xs as-btn-danger"
                                onClick={() => {
                                  onPermanentDeleteVaultItem(item.id);
                                  setConfirmPermDeleteId(null);
                                }}
                              >
                                Xóa hẳn
                              </button>
                              <button
                                type="button"
                                className="as-btn as-btn-xs"
                                onClick={() => setConfirmPermDeleteId(null)}
                              >
                                Hủy
                              </button>
                            </div>
                          </div>
                        ) : (
                          <div className="as-vault-actions">
                            <button
                              type="button"
                              className="as-btn as-btn-sm as-btn-primary"
                              onClick={() => onRestoreVaultItem(item.id)}
                            >
                              ↩ Khôi phục vào Kho
                            </button>
                            <button
                              type="button"
                              className="as-btn as-btn-sm as-btn-danger"
                              onClick={() => setConfirmPermDeleteId(item.id)}
                            >
                              🗑 Xóa vĩnh viễn
                            </button>
                          </div>
                        )}
                      </div>
                    </article>
                  );
                })}
              </div>
            )}
          </>
        ) : filtered.length === 0 ? (
          <div className="as-card" style={{ textAlign: "center", padding: 36, color: "var(--t3)" }}>
            Không tìm thấy mục nào khớp bộ lọc. Hãy thử xóa từ khóa tìm kiếm hoặc nhấn <strong>"+ Lưu mục mới"</strong>.
          </div>
        ) : (
          <div className="as-vault-grid">
            {filtered.map((item) => {
              const badge = KIND_BADGE[item.kind];
              const isConfirming = confirmDeleteId === item.id;
              const syncedLookupName = (
                item.kind === "character"
                  ? item.characterData?.name || item.name
                  : item.kind === "setting"
                    ? item.settingData?.name || item.name
                    : item.name
              )
                .trim()
                .toLowerCase();
              const isInProject =
                item.kind !== "style" &&
                Boolean(loadedNamesInProject?.has(syncedLookupName));
              return (
                <article key={item.id} className="as-vault-card">
                  <button
                    type="button"
                    className="as-vault-thumb"
                    onClick={() =>
                      onOpenLightbox({
                        url: item.imageUrl,
                        title: item.name,
                        subtitle: `${badge.text} · ${item.promptDna}`,
                      })
                    }
                    title="Bấm để phóng to xem chi tiết"
                  >
                    <img src={item.imageUrl} alt={item.name} />
                    <span className={`as-badge ${badge.cls} as-vault-kind-float`}>
                      {badge.text}
                    </span>
                    {isInProject && (
                      <span className="as-vault-synced-badge">✓ Đã nạp dự án</span>
                    )}
                    <span className="as-zoom-hint">🔍 Phóng to</span>
                  </button>

                  <div className="as-vault-body">
                    <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start", gap: 8 }}>
                      <div style={{ minWidth: 0 }}>
                        <h4 className="as-vault-title">{item.name}</h4>
                        <div className="as-vault-sub">{item.subtitle}</div>
                      </div>
                      <button
                        type="button"
                        className="as-btn as-btn-sm as-btn-danger"
                        title="Chuyển vào Thùng rác (có thể khôi phục)"
                        onClick={() =>
                          setConfirmDeleteId((prev) => (prev === item.id ? null : item.id))
                        }
                      >
                        🗑
                      </button>
                    </div>

                    {isConfirming && (
                      <div className="as-vault-confirm-bar">
                        <span>Chuyển mục này vào Thùng rác?</span>
                        <div style={{ display: "flex", gap: 6 }}>
                          <button
                            type="button"
                            className="as-btn as-btn-xs as-btn-danger"
                            onClick={() => {
                              onDeleteVaultItem(item.id);
                              setLastTrashed({ id: item.id, name: item.name });
                              setConfirmDeleteId(null);
                            }}
                          >
                            ✓ Xác nhận
                          </button>
                          <button
                            type="button"
                            className="as-btn as-btn-xs"
                            onClick={() => setConfirmDeleteId(null)}
                          >
                            Hủy
                          </button>
                        </div>
                      </div>
                    )}

                    <div className="as-chip-row">
                      {item.tags.slice(0, 4).map((t) => (
                        <span key={t} className="as-badge">
                          #{t}
                        </span>
                      ))}
                    </div>

                    <div className="as-vault-dna as-mono" title={item.promptDna}>
                      {item.promptDna}
                    </div>

                    <div className="as-vault-actions">
                      <button
                        type="button"
                        className="as-btn as-btn-sm as-btn-soft"
                        onClick={() => onImportIntoProject(item)}
                      >
                        {isInProject ? "✓ Đồng bộ vào dự án" : "+ Nạp vào dự án"}
                      </button>
                      {item.kind !== "style" && (
                        <button
                          type="button"
                          className="as-btn as-btn-sm as-btn-primary"
                          onClick={() => onCreateSceneWithItem(item)}
                        >
                          🎬 Tạo cảnh mới
                        </button>
                      )}
                      <button
                        type="button"
                        className="as-btn as-btn-sm"
                        onClick={() => void handleCopyDna(item)}
                      >
                        📋 Copy DNA
                      </button>
                    </div>
                  </div>
                </article>
              );
            })}
          </div>
        )}
      </div>
    </main>
  );
};
