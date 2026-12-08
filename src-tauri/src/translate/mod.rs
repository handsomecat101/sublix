//! Local LLM translation — llama-server + modern 2026 GGUF models (Qwen3, Gemma 3, Qwen2.5).
//!
//! Fully local, no API keys, GPU-accelerated via CUDA (`llama-server.exe -ngl 999`).

use anyhow::{Context, Result};
use serde::Serialize;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use tracing::{info, warn};

pub mod bench;
pub mod contextual;
pub mod reasoning;
pub mod contextual_chunk;
pub mod contextual_run;
pub mod contextual_types;
pub mod contextual_verify;
pub mod glossary;
pub mod glossary_check;
pub mod glossary_parse;
pub mod glossary_prompt;
pub mod glossary_store;
pub mod parallel;
pub mod pronoun_audit;
pub mod server;

pub use glossary::{Glossary, GlossarySuggestion, GlossaryTerm, PronounEntry};

use crate::stt::EnginePreference;

const BINARIES_DIR: &str = "binaries";
const MODELS_DIR: &str = "models";

/// Tiền tố nhãn lỗi dịch. Mọi provider (local llama-server, Ollama, MiniMax,
/// DeepSeek, OpenRouter) dùng CHUNG đúng tiền tố này để phía UI/TTS nhận biết
/// một câu đã dịch hỏng — tuyệt đối không được đọc nhãn này ra loa.
pub const TRANSLATE_ERROR_PREFIX: &str = "[Dịch lỗi:";

/// True nếu `text` là nhãn lỗi dịch (không phải bản dịch thật).
pub fn is_translate_error(text: &str) -> bool {
    text.trim_start().starts_with(TRANSLATE_ERROR_PREFIX)
}

/// Tạo nhãn lỗi dịch chuẩn cho một câu không dịch được.
pub fn translate_error_marker(original: &str) -> String {
    format!("{} {}]", TRANSLATE_ERROR_PREFIX, original)
}

const LLAMA_CPP_ZIP_URL: &str =
    "https://github.com/ggml-org/llama.cpp/releases/download/b10472/llama-b10472-bin-win-cpu-x64.zip";

/// Default size label for onboarding
pub const MODEL_SIZE_MB: u32 = 2500;

/// Supported local translation LLM variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TranslationModelVariant {
    Qwen3_4B,    // Qwen3-4B-Instruct-2507 Q4_K_M (~2.5GB) — ⭐ 2026 Recommended
    Gemma3_4B,   // Google Gemma-3-4B-IT Q4_K_M (~2.5GB)
    Qwen3_8B,    // Qwen3-8B Q4_K_M (~5.0GB) — Cinema Pro on RTX 3090
    Qwen25_3B,   // Qwen2.5-3B-Instruct Q4_K_M (~2.0GB)
    Qwen25_1_5B, // Qwen2.5-1.5B-Instruct Q4_K_M (~1.1GB)
}

impl TranslationModelVariant {
    pub const ALL: &'static [TranslationModelVariant] = &[
        TranslationModelVariant::Qwen3_4B,
        TranslationModelVariant::Gemma3_4B,
        TranslationModelVariant::Qwen3_8B,
        TranslationModelVariant::Qwen25_3B,
        TranslationModelVariant::Qwen25_1_5B,
    ];

    pub fn from_name(s: &str) -> Option<Self> {
        match s.to_lowercase().trim() {
            "qwen3-4b" | "qwen3-4b-instruct" | "qwen3" => Some(Self::Qwen3_4B),
            "gemma3-4b" | "gemma-3-4b" | "gemma3" => Some(Self::Gemma3_4B),
            "qwen3-8b" => Some(Self::Qwen3_8B),
            "qwen2.5-3b" | "qwen25-3b" => Some(Self::Qwen25_3B),
            "qwen2.5-1.5b" | "qwen25-1.5b" => Some(Self::Qwen25_1_5B),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Qwen3_4B => "qwen3-4b",
            Self::Gemma3_4B => "gemma3-4b",
            Self::Qwen3_8B => "qwen3-8b",
            Self::Qwen25_3B => "qwen2.5-3b",
            Self::Qwen25_1_5B => "qwen2.5-1.5b",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Qwen3_4B => "Qwen3-4B-Instruct-2507 (2.5GB) — ⭐ 2026 Best (Fast + Natural VI)",
            Self::Gemma3_4B => "Google Gemma-3-4B-IT (2.5GB) — Smooth movie dialogue",
            Self::Qwen3_8B => "Qwen3-8B (5.0GB) — Cinema Pro (Best nuance for 8GB+ GPU)",
            Self::Qwen25_3B => "Qwen2.5-3B-Instruct (2.0GB) — Legacy balanced",
            Self::Qwen25_1_5B => "Qwen2.5-1.5B-Instruct (1.1GB) — Ultra-light CPU fallback",
        }
    }

    pub fn filename(&self) -> &'static str {
        match self {
            Self::Qwen3_4B => "Qwen3-4B-Instruct-2507-Q4_K_M.gguf",
            Self::Gemma3_4B => "gemma-3-4b-it-Q4_K_M.gguf",
            Self::Qwen3_8B => "Qwen3-8B-Q4_K_M.gguf",
            Self::Qwen25_3B => "qwen2.5-3b-instruct-q4_k_m.gguf",
            Self::Qwen25_1_5B => "qwen2.5-1.5b-instruct-q4_k_m.gguf",
        }
    }

    pub fn download_url(&self) -> &'static str {
        match self {
            Self::Qwen3_4B => "https://huggingface.co/unsloth/Qwen3-4B-Instruct-2507-GGUF/resolve/main/Qwen3-4B-Instruct-2507-Q4_K_M.gguf",
            Self::Gemma3_4B => "https://huggingface.co/ggml-org/gemma-3-4b-it-GGUF/resolve/main/gemma-3-4b-it-Q4_K_M.gguf",
            Self::Qwen3_8B => "https://huggingface.co/Qwen/Qwen3-8B-GGUF/resolve/main/Qwen3-8B-Q4_K_M.gguf",
            Self::Qwen25_3B => "https://huggingface.co/Qwen/Qwen2.5-3B-Instruct-GGUF/resolve/main/qwen2.5-3b-instruct-q4_k_m.gguf",
            Self::Qwen25_1_5B => "https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/main/qwen2.5-1.5b-instruct-q4_k_m.gguf",
        }
    }

    pub fn approximate_size_mb(&self) -> u32 {
        match self {
            Self::Qwen3_4B => 2500,
            Self::Gemma3_4B => 2490,
            Self::Qwen3_8B => 5030,
            Self::Qwen25_3B => 2000,
            Self::Qwen25_1_5B => 1065,
        }
    }

    /// Return the best model currently installed on disk.
    pub fn best_installed() -> Option<Self> {
        let priority = [
            Self::Qwen3_4B,
            Self::Qwen3_8B,
            Self::Gemma3_4B,
            Self::Qwen25_3B,
            Self::Qwen25_1_5B,
        ];
        priority.into_iter().find(|v| has_variant_model(*v))
    }

    /// Resolve a requested model name: if requested variant is installed, use it;
    /// otherwise fall back to best installed model if available, or the requested variant.
    pub fn resolve_or_best(name: Option<&str>) -> Self {
        if let Some(n) = name.and_then(Self::from_name) {
            if has_variant_model(n) {
                return n;
            }
            if let Some(installed) = Self::best_installed() {
                warn!(
                    "Requested translation model '{}' not downloaded yet, using installed '{}' instead",
                    n.name(),
                    installed.name()
                );
                return installed;
            }
            return n;
        }
        Self::best_installed().unwrap_or(Self::Qwen3_4B)
    }
}

/// Full ISO language name for prompt.
pub fn lang_name(code: &str) -> &'static str {
    match code.to_lowercase().as_str() {
        "ja" | "japanese" => "Japanese",
        "en" | "english" => "English",
        "vi" | "vietnamese" => "Vietnamese",
        "zh" | "chinese" => "Chinese",
        "ko" | "korean" => "Korean",
        "fr" | "french" => "French",
        "de" | "german" => "German",
        "es" | "spanish" => "Spanish",
        "ru" | "russian" => "Russian",
        _ => "the source language",
    }
}

fn binaries_dir() -> PathBuf {
    crate::config::app_base_dir().join(BINARIES_DIR)
}

fn models_dir() -> PathBuf {
    crate::config::app_base_dir().join(MODELS_DIR)
}

pub fn has_binary() -> bool {
    let dir = binaries_dir();
    dir.join("cuda").join("llama-server.exe").exists() || dir.join("llama-server.exe").exists()
}

pub fn has_variant_model(variant: TranslationModelVariant) -> bool {
    let p = models_dir().join(variant.filename());
    p.exists() && std::fs::metadata(&p).map(|m| m.len() > 100_000_000).unwrap_or(false)
}

pub fn has_model() -> bool {
    TranslationModelVariant::best_installed().is_some()
}

pub fn ensure_binary() -> Result<PathBuf> {
    let dir = binaries_dir();
    std::fs::create_dir_all(&dir).with_context(|| format!("Create {}", dir.display()))?;
    let cuda_exe = dir.join("cuda").join("llama-server.exe");
    if cuda_exe.exists() {
        return Ok(cuda_exe);
    }
    let cpu_exe = dir.join("llama-server.exe");
    if cpu_exe.exists() {
        return Ok(cpu_exe);
    }
    info!("📥 llama-server not found, downloading {} ...", LLAMA_CPP_ZIP_URL);
    download_and_extract_zip(LLAMA_CPP_ZIP_URL, &dir)?;
    if !cpu_exe.exists() {
        return Err(anyhow::anyhow!(
            "llama-server.exe not found after extracting {}",
            LLAMA_CPP_ZIP_URL
        ));
    }
    Ok(cpu_exe)
}

pub fn ensure_variant_model(variant: TranslationModelVariant) -> Result<PathBuf> {
    ensure_variant_model_with_progress(variant, |_, _, _| ())
}

pub fn ensure_variant_model_with_progress<F>(
    variant: TranslationModelVariant,
    mut on_progress: F,
) -> Result<PathBuf>
where
    F: FnMut(u64, u64, u32),
{
    let dir = models_dir();
    std::fs::create_dir_all(&dir).with_context(|| format!("Create {}", dir.display()))?;
    let path = dir.join(variant.filename());
    if has_variant_model(variant) {
        return Ok(path);
    }
    let temp_path = dir.join(format!("{}.downloading", variant.filename()));
    info!(
        "📥 Translation model {} not found, downloading {} (~{}MB)...",
        variant.name(),
        variant.download_url(),
        variant.approximate_size_mb()
    );
    download_file_with_progress(variant.download_url(), &temp_path, &mut on_progress)?;
    std::fs::rename(&temp_path, &path)
        .with_context(|| format!("Failed to rename downloaded model to {}", path.display()))?;
    info!("✅ Translation model ready: {}", path.display());
    Ok(path)
}

pub fn ensure_model() -> Result<PathBuf> {
    ensure_variant_model(TranslationModelVariant::Qwen3_4B)
}

#[allow(dead_code)]
fn download_file(url: &str, dest: &Path) -> Result<()> {
    download_file_with_progress(url, dest, |_, _, _| ())
}

fn download_file_with_progress<F>(url: &str, dest: &Path, mut on_progress: F) -> Result<()>
where
    F: FnMut(u64, u64, u32),
{
    let client = reqwest::blocking::Client::builder()
        .user_agent("sublix/0.6.0")
        .timeout(std::time::Duration::from_secs(1800))
        .build()?;
    let mut response = client.get(url).send()?.error_for_status()?;
    let total = response.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let mut dest_file = std::fs::File::create(dest)?;
    let mut buffer = [0u8; 128 * 1024];
    let mut last_pct: i32 = -1;
    loop {
        let n = response.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        dest_file.write_all(&buffer[..n])?;
        downloaded += n as u64;
        if total > 0 {
            let pct = ((downloaded * 100) / total) as u32;
            on_progress(downloaded, total, pct);
            let pct_i = pct as i32;
            if pct_i / 10 != last_pct / 10 {
                info!(
                    "    ⏳ {}% ({:.1} MB / {:.1} MB)",
                    pct,
                    downloaded as f64 / 1_048_576.0,
                    total as f64 / 1_048_576.0
                );
                last_pct = pct_i;
            }
        }
    }
    dest_file.flush()?;
    Ok(())
}

fn download_and_extract_zip(url: &str, dest_dir: &Path) -> Result<()> {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .build()?;
    let mut response = client.get(url).send()?.error_for_status()?;
    let mut buf = Vec::new();
    response.copy_to(&mut buf)?;
    let cursor = std::io::Cursor::new(buf);
    let mut archive = zip::ZipArchive::new(cursor)?;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let outpath = match file.enclosed_name() {
            Some(p) => dest_dir.join(p),
            None => continue,
        };
        if file.is_dir() {
            std::fs::create_dir_all(&outpath)?;
        } else {
            if let Some(parent) = outpath.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut outfile = std::fs::File::create(&outpath)?;
            std::io::copy(&mut file, &mut outfile)?;
        }
    }
    Ok(())
}

/// Translate text using the active provider configured in AppConfig (MiniMax Cloud, Local Ollama, or Local llama-server).
pub fn translate_text_with_config(
    text: &str,
    source: &str,
    target: &str,
    model: TranslationModelVariant,
    pref: EnginePreference,
    cfg: &crate::config::AppConfig,
) -> Result<String> {
    match cfg.translation_provider.to_lowercase().as_str() {
        "deepseek" => {
            server::translate_via_deepseek(text, source, target, &cfg.deepseek_api_key, &cfg.deepseek_model, &cfg.glossary)
        }
        "openrouter" => {
            server::translate_via_openrouter(text, source, target, &cfg.openrouter_api_key, &cfg.openrouter_model, &cfg.glossary)
        }
        "minimax" => {
            server::translate_via_minimax(text, source, target, &cfg.minimax_api_key, &cfg.minimax_model, &cfg.glossary)
        }
        "ollama" => {
            server::translate_via_ollama(text, source, target, &cfg.ollama_url, &cfg.ollama_model, &cfg.glossary)
        }
        _ => {
            server::translate_via_server(text, source, target, model, pref, &cfg.glossary)
        }
    }
}

/// R6-02: Helper chung cho mọi provider — gọi batch API, nếu lỗi/cancel → fallback
/// single-item, break loop thay vì `return sub_res` (BUG-M2: `return` trong match arm
/// return từ outer function `translate_batch_with_config` → vứt `results` chunk OK trước).
/// `break` chỉ thoát for loop → `sub_res` (partial hoặc rỗng) trả về từ arm → caller
/// `results.extend(chunk_res)` chạy đúng → giữ partial.
fn translate_chunk_with_fallback<F>(
    chunk: &[String],
    source: &str,
    target: &str,
    model: TranslationModelVariant,
    pref: EnginePreference,
    cfg: &crate::config::AppConfig,
    provider_label: &str,
    batch_call: F,
) -> Vec<String>
where
    F: FnOnce() -> anyhow::Result<Vec<String>>,
{
    match batch_call() {
        Ok(res) => res,
        Err(e) => {
            if crate::dubbing::is_dubbing_cancelled() {
                warn!("🛑 {} batch cancelled: {e:#}", provider_label);
                return Vec::new();
            }
            warn!(
                "Batch translation via {} failed: {e:#}, falling back to single items",
                provider_label
            );
            let mut sub_res: Vec<String> = Vec::with_capacity(chunk.len());
            for item in chunk {
                if crate::dubbing::is_dubbing_cancelled() {
                    warn!("🛑 Sub-item translation cancelled");
                    break;
                }
                match translate_text_with_config(item, source, target, model, pref, cfg) {
                    Ok(t) => sub_res.push(t),
                    Err(err) => {
                        if crate::dubbing::is_dubbing_cancelled() {
                            break;
                        }
                        warn!("Single translation failed for '{item}': {err:#}");
                        sub_res.push(translate_error_marker(item));
                    }
                }
            }
            sub_res
        }
    }
}

/// Số chunk dịch chạy **SONG SONG** tối đa (giới hạn cứng).
///
/// - 4 = mặc định: 323 câu / chunk 15 = 22 chunk ⇒ tuần tự = 22 lượt gọi API,
///   song song 4 ⇒ ~6 lượt ⇒ bước tạo phụ đề nhanh hơn nhiều.
/// - Hạ xuống **2** nếu MiniMax Token Plan báo lỗi 429 / hạn mức tuần.
pub const TRANSLATE_PARALLEL_CHUNKS: usize = 4;

/// Dịch MỘT chunk theo provider đang cấu hình (tách riêng để chạy song song).
///
/// Giữ NGUYÊN logic retry/fallback của `translate_chunk_with_fallback`.
fn translate_chunk_for_provider(
    chunk: &[String],
    source: &str,
    target: &str,
    model: TranslationModelVariant,
    pref: EnginePreference,
    cfg: &crate::config::AppConfig,
) -> Vec<String> {
    match cfg.translation_provider.to_lowercase().as_str() {
        "deepseek" => translate_chunk_with_fallback(
            chunk,
            source,
            target,
            model,
            pref,
            cfg,
            "DeepSeek",
            || {
                server::translate_batch_via_deepseek(
                    chunk,
                    source,
                    target,
                    &cfg.deepseek_api_key,
                    &cfg.deepseek_model,
                    &cfg.glossary,
                )
            },
        ),
        "openrouter" => translate_chunk_with_fallback(
            chunk,
            source,
            target,
            model,
            pref,
            cfg,
            "OpenRouter",
            || {
                server::translate_batch_via_openrouter(
                    chunk,
                    source,
                    target,
                    &cfg.openrouter_api_key,
                    &cfg.openrouter_model,
                    &cfg.glossary,
                )
            },
        ),
        "minimax" => translate_chunk_with_fallback(
            chunk,
            source,
            target,
            model,
            pref,
            cfg,
            "MiniMax",
            || {
                server::translate_batch_via_minimax(
                    chunk,
                    source,
                    target,
                    &cfg.minimax_api_key,
                    &cfg.minimax_model,
                    &cfg.glossary,
                )
            },
        ),
        "ollama" => translate_chunk_with_fallback(
            chunk,
            source,
            target,
            model,
            pref,
            cfg,
            "Ollama",
            || {
                server::translate_batch_via_ollama(
                    chunk,
                    source,
                    target,
                    &cfg.ollama_url,
                    &cfg.ollama_model,
                    &cfg.glossary,
                )
            },
        ),
        _ => translate_chunk_with_fallback(
            chunk,
            source,
            target,
            model,
            pref,
            cfg,
            "Local llama-server",
            || {
                server::translate_batch_via_server(
                    chunk,
                    source,
                    target,
                    model,
                    pref,
                    &cfg.glossary,
                )
            },
        ),
    }
}

/// Translate a batch of texts using active provider, chunking into sub-batches of 15 items.
///
/// **TSK-TTS-FAST (phần C):** các chunk chạy **SONG SONG** (tối đa
/// [`TRANSLATE_PARALLEL_CHUNKS`] luồng đồng thời) thay vì tuần tự — đường dịch
/// MiniMax là gọi mạng nên latency cộng dồn làm bước tạo phụ đề "ỳ ạch".
///
/// - Thứ tự kết quả: **đúng thứ tự `items` gốc** (chunk hoàn thành lộn xộn vẫn
///   ghép đúng chỗ) — xem `parallel::assemble_ordered`.
/// - Cờ huỷ: giữ nguyên semantics cũ — huỷ ⇒ dừng và **trả partial**.
/// - Logic retry/fallback: **không đổi** (vẫn qua `translate_chunk_with_fallback`).
pub fn translate_batch_with_config(
    items: &[String],
    source: &str,
    target: &str,
    model: TranslationModelVariant,
    pref: EnginePreference,
    cfg: &crate::config::AppConfig,
) -> Vec<String> {
    if items.is_empty() {
        return Vec::new();
    }

    // Muc do suy luan: gan 1 lan truoc khi di (config-driven, xem `translate::reasoning`).
    server::set_reasoning_effort(&cfg.llm_reasoning_effort);

    let chunk_size = 15;
    let bounds = parallel::chunk_bounds(items.len(), chunk_size);
    let chunk_count = bounds.len();
    if chunk_count == 0 {
        return Vec::new();
    }

    // So luong chay song song: gioi han 4, khong vuot so chunk thuc te.
    let max_parallel = TRANSLATE_PARALLEL_CHUNKS.min(chunk_count).max(1);

    // `is_dubbing_cancelled()` la ham thuan (atomic) => an toan khi goi tu nhieu thread.
    // Worker dung `should_stop` de KHONG nhan chunk moi khi da huy => dung semantics
    // "dung giua chung, tra partial" cua ban tuan tu.
    let outcomes = parallel::map_bounded(
        chunk_count,
        max_parallel,
        crate::dubbing::is_dubbing_cancelled,
        |idx| {
            let (start, end) = bounds[idx];
            let chunk = &items[start..end];
            let translated = translate_chunk_for_provider(chunk, source, target, model, pref, cfg);
            parallel::ChunkOutcome {
                translated,
                source_len: chunk.len(),
            }
        },
    );

    // Ghep theo thu tu chunk goc; stop tai chunk bi huy / chunk thieu ket qua.
    let results = parallel::assemble_ordered(&outcomes);

    if crate::dubbing::is_dubbing_cancelled() {
        // R4-06: thay vì return rỗng (gây báo oan "0/x câu"), trả về
        // partial results (các chunk ĐÃ dịch xong). Caller sẽ tự check
        // is_dubbing_cancelled() sau để báo "đã hủy ở x/y".
        warn!(
            "🛑 Translation batch cancelled by user after {} segments done",
            results.len()
        );
    }

    results
}

/// Translate text using the long-running `llama-server` with the specified model and engine preference.
pub fn translate_text_with_options(
    text: &str,
    source: &str,
    target: &str,
    model: TranslationModelVariant,
    pref: EnginePreference,
) -> Result<String> {
    server::translate_via_server(text, source, target, model, pref, &[])
}

/// Translate text using the best available model and Auto/GPU preference.
pub fn translate_text(text: &str, source: &str, target: &str) -> Result<String> {
    let model = TranslationModelVariant::resolve_or_best(None);
    server::translate_via_server(text, source, target, model, EnginePreference::Auto, &[])
}

/// Pre-start or hot-swap the translation server.
pub fn preload_server_with_options(
    model: TranslationModelVariant,
    pref: EnginePreference,
) -> Result<String> {
    server::preload_server(model, pref).map_err(|e| anyhow::anyhow!("{}", e))
}

/// Legacy preload_server with default options.
pub fn preload_server() -> Result<String> {
    let model = TranslationModelVariant::resolve_or_best(None);
    preload_server_with_options(model, EnginePreference::Auto)
}

/// Get the current engine ("cuda" or "cpu") if running.
pub fn current_engine() -> Option<String> {
    server::current_engine().map(|e| e.as_str().to_string())
}

/// Get the currently loaded translation model name if running.
pub fn current_model() -> Option<String> {
    server::current_model().map(|m| m.name().to_string())
}

/// 1 model trong danh sách lựa chọn dịch.
#[derive(Debug, Clone, Serialize)]
pub struct TranslateModelOption {
    /// "minimax" | "openrouter" | "deepseek" | "ollama" | "local" (GGUF)
    pub provider: String,
    /// id model (đưa vào config theo provider tương ứng)
    pub id: String,
    /// nhãn hiển thị
    pub label: String,
    /// true = chạy local (không cần key)
    pub local: bool,
}

/// Các lựa chọn dịch hiện tại + danh sách model (cho UI).
#[derive(Debug, Clone, Serialize)]
pub struct TranslateOptions {
    pub provider: String,
    pub model: String,
    pub reasoning_effort: String,
    pub supports_reasoning: bool,
    pub models: Vec<TranslateModelOption>,
}

/// Model ghim sẵn (nút chọn nhanh) — theo hợp đồng coordinator 2026-10-24.
pub fn quick_models() -> Vec<TranslateModelOption> {
    vec![
        TranslateModelOption {
            provider: "minimax".into(),
            id: "MiniMax-M3".into(),
            label: "⭐ MiniMax-M3 (Token Plan)".into(),
            local: false,
        },
        TranslateModelOption {
            provider: "minimax".into(),
            id: "MiniMax-M3.1-Flash".into(),
            label: "⚡ MiniMax M3.1 Flash".into(),
            local: false,
        },
        TranslateModelOption {
            provider: "openrouter".into(),
            id: "deepseek/deepseek-v4.1-flash".into(),
            label: "⚡ DeepSeek V4.1 Flash (OpenRouter)".into(),
            local: false,
        },
        TranslateModelOption {
            provider: "openrouter".into(),
            id: "~deepseek/deepseek-flash-latest".into(),
            label: "⚡ DeepSeek Flash Latest (alias OpenRouter)".into(),
            local: false,
        },
        TranslateModelOption {
            provider: "deepseek".into(),
            id: "deepseek-chat".into(),
            label: "DeepSeek Chat".into(),
            local: false,
        },
    ]
}

/// Ghép danh sách model đầy đủ: ghim sẵn + model Ollama đang cài + model GGUF cục bộ.
pub fn build_model_list(ollama_models: &[String]) -> Vec<TranslateModelOption> {
    let mut list = quick_models();
    for m in ollama_models {
        list.push(TranslateModelOption {
            provider: "ollama".into(),
            id: m.clone(),
            label: format!("🦙 {m} (Ollama local)"),
            local: true,
        });
    }
    for v in TranslationModelVariant::ALL {
        list.push(TranslateModelOption {
            provider: "local".into(),
            id: v.name().to_string(),
            label: v.label().to_string(),
            local: true,
        });
    }
    list
}

/// Lấy model đang dùng theo provider hiện tại.
pub fn current_model_for(cfg: &crate::config::AppConfig) -> String {
    match cfg.translation_provider.to_lowercase().as_str() {
        "minimax" => cfg.minimax_model.clone(),
        "ollama" => cfg.ollama_model.clone(),
        "deepseek" => cfg.deepseek_model.clone(),
        "openrouter" => cfg.openrouter_model.clone(),
        _ => cfg.translation_model.clone(),
    }
}

/// Gom lựa chọn dịch hiện tại + danh sách model.
pub fn translate_options(
    cfg: &crate::config::AppConfig,
    ollama_models: &[String],
) -> TranslateOptions {
    let model = current_model_for(cfg);
    let supports = reasoning::supports_reasoning(&cfg.translation_provider, &model);
    TranslateOptions {
        provider: cfg.translation_provider.clone(),
        model,
        reasoning_effort: reasoning::normalize_effort(&cfg.llm_reasoning_effort),
        supports_reasoning: supports,
        models: build_model_list(ollama_models),
    }
}

/// Gán model đã chọn vào **đúng** field của config theo provider đang chọn.
/// (Provider "local"/gguf -> `translation_model`.)
pub fn apply_model_choice(cfg: &mut crate::config::AppConfig, model: &str) {
    match cfg.translation_provider.to_lowercase().as_str() {
        "minimax" => cfg.minimax_model = model.to_string(),
        "ollama" => cfg.ollama_model = model.to_string(),
        "deepseek" => cfg.deepseek_model = model.to_string(),
        "openrouter" => cfg.openrouter_model = model.to_string(),
        _ => cfg.translation_model = model.to_string(),
    }
}

/// Áp dụng lựa chọn dịch lên config (CHỈ sửa field được truyền).
///
/// - `provider` → `translation_provider`
/// - `model` → field model tương ứng với provider (xem `apply_model_choice`)
/// - `reasoning_effort` → `llm_reasoning_effort` (chuẩn hoá về auto|low|medium|high|max)
///
/// **Không bao giờ** đụng tới `minimax_api_key` / `deepseek_api_key` / `openrouter_api_key`.
pub fn apply_translate_options(
    cfg: &mut crate::config::AppConfig,
    provider: Option<&str>,
    model: Option<&str>,
    reasoning_effort: Option<&str>,
) {
    if let Some(p) = provider {
        let p = p.trim().to_lowercase();
        if !p.is_empty() {
            cfg.translation_provider = p;
        }
    }
    if let Some(m) = model {
        let m = m.trim();
        if !m.is_empty() {
            apply_model_choice(cfg, m);
        }
    }
    if let Some(e) = reasoning_effort {
        cfg.llm_reasoning_effort = reasoning::normalize_effort(e);
    }
}

#[cfg(test)]
#[path = "options_tests.rs"]
mod options_tests;

// TSK-TTS-FAST (phần C): test thuần cho dịch lô song song (không gọi mạng).
#[cfg(test)]
#[path = "parallel_tests.rs"]
mod parallel_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_translate_error_marker_roundtrip() {
        let marker = translate_error_marker("Heat. Heat.");
        assert_eq!(marker, "[Dịch lỗi: Heat. Heat.]");
        assert!(is_translate_error(&marker));
    }

    #[test]
    fn test_is_translate_error_only_matches_marker() {
        assert!(is_translate_error("[Dịch lỗi: abc]"));
        assert!(is_translate_error("  [Dịch lỗi: abc]"));
        assert!(!is_translate_error("Nóng. Nóng."));
        assert!(!is_translate_error(""));
        assert!(!is_translate_error("Dịch lỗi: abc"));
    }
}
