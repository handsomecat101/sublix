/**
 * Nấc hạ nhanh + miền giá trị của thanh "Mức hạ" (docs/DUCKING_SPEC.md §2).
 *
 * Tách khỏi component để test được bằng `node --test` (không cần JSX) và để
 * bước "Lồng tiếng" + hộp thoại "Xuất video" dùng CHUNG một nguồn giá trị.
 *
 * `value` là âm lượng nền CÒN LẠI khi có thoại (0–1, tuyến tính):
 * 0.35 ≈ −9 dB · 0.20 ≈ −14 dB · 0.08 ≈ −22 dB · 0.02 ≈ −34 dB · 0 = sàn −60 dB.
 */

export interface DuckingLevelPreset {
  id: "light" | "medium" | "strong" | "near_off";
  label: string;
  /** Âm lượng nền còn lại khi có thoại (0–1, tuyến tính). */
  value: number;
}

/** Miền giá trị của thanh "Mức hạ": 0 = tắt hẳn (sàn −60 dB trong thuật toán). */
export const DUCK_LEVEL_MIN = 0;
export const DUCK_LEVEL_MAX = 1;
export const DUCK_LEVEL_STEP = 0.01;

/** Nấc nhanh đặt cạnh thanh "Mức hạ" — chỉ đổi `ducking_level`, không đổi tham số khác. */
export const DUCKING_LEVEL_PRESETS: readonly DuckingLevelPreset[] = [
  { id: "light", label: "Nhẹ", value: 0.35 },
  { id: "medium", label: "Vừa", value: 0.2 },
  { id: "strong", label: "Mạnh", value: 0.08 },
  { id: "near_off", label: "Gần như tắt", value: 0.02 },
];

/** % hiển thị cạnh thanh trượt (0 % = tắt hẳn tiếng nền khi có thoại). */
export function duckLevelPercent(level: number): number {
  const v = Number.isFinite(level) ? Math.min(DUCK_LEVEL_MAX, Math.max(DUCK_LEVEL_MIN, level)) : DUCK_LEVEL_MIN;
  return Math.round(v * 100);
}

/** Nấc này có đang trùng giá trị hiện tại không (để tô sáng nút preset). */
export function isDuckLevelPresetActive(level: number, preset: DuckingLevelPreset): boolean {
  return Math.abs(level - preset.value) < 0.005;
}
