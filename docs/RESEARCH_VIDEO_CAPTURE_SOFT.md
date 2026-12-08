# Nghiên cứu: Sublix học được gì từ Video Capture Soft và Video DownloadHelper

> **Task:** `TSK-RESEARCH-VIDEO-CAPTURE` · **Ngày:** 2026-10-31 · **Tác giả:** Claude Code (worker)
> **Phạm vi:** chỉ đọc mã nguồn của 2 repo và tài liệu công khai. Không sửa code, không cài gì, không chạy download thật.
> **Giới hạn:** chỉ kỹ thuật capture chung, hợp lệ. Không thiết kế cách vượt anti-bot/Cloudflare, không vượt DRM, không làm gì riêng cho trang phát video lậu.
> **Viết tắt:** `VCS/` = `H:\download sync\Antigravity Project\Video Capture Soft\`. `S` ≈ dưới nửa ngày, `M` ≈ 1–2 ngày, `L` ≈ từ 3 ngày.

> **Cập nhật 2026-10-31:** PO duyệt làm thử, đã xong các mục #1–#5, #7, #10, #11 (`TSK-DL-CAPTURE`). Event WebView2 có báo request media; `windows 0.58` và `0.62` cùng tồn tại được.

## Kết luận nhanh

1. **Video Capture Soft yếu hơn hẳn downloader của Sublix.** Nó chỉ là vỏ giao diện quanh `yt-dlp`. Phần "bắt video từ web" (extension) chưa chạy được. Sublix chỉ nên lấy vài ý nhỏ.
2. **DownloadHelper mạnh vì đứng trong trình duyệt và nghe mạng của trang đang phát**, không phải vì hiểu từng trang. Sublix làm được ý này bằng **trình duyệt nhúng + quan sát mạng WebView2** (việc `TSK-V015-BROWSER-SPIKE` đã có trong backlog). Không cần viết extension ngay.
3. **"Gần như video nào cũng bắt được" là chưa đúng.** Video có DRM thì DownloadHelper cũng chịu; họ nói rõ là không và sẽ không phá DRM. Sublix giữ nguyên lập trường đó.
4. **So sánh làm lộ 3 lỗi có sẵn trong Sublix**, cả 3 đều chặn việc tải HLS/link trực tiếp. Nên sửa các lỗi này trước khi làm tính năng bắt link. Chi tiết ở §3, mã `BUG-H31..H33` trong `ISSUE_LOG.md`.

**Mức chắc chắn:** 3 lỗi được suy ra từ đọc code Sublix và mã nguồn yt-dlp 2026.08.19 (có thử hàm định dạng của yt-dlp, không tải video). API WebView2 mới kiểm ở tài liệu, chưa chạy thử.

## 1. Video Capture Soft là gì

**Stack:** Python, CustomTkinter, thư viện `yt_dlp`, một server Flask và một extension Chrome MV3. Có kèm `ffmpeg.exe`, `ffprobe.exe`, `aria2c.exe` và 5 file exe PyInstaller. Tổng dung lượng 596 MB, không có git.

**Mã nguồn bị phân mảnh, phải xem đúng bản:**

| Vị trí | Bản | Thực trạng |
|---|---|---|
| `VCS/handover/app.py` + `downloader.py` | v2.7 (851 + 252 dòng) | **Bản đầy đủ nhất:** cookie, hàng đợi, playlist, chọn độ phân giải |
| `VCS/VideoDownloaderApp/app.py` + `downloader.py` | ghi "v3.3" (219 + 119 dòng) | Bản rút gọn, ít tính năng hơn v2.7 |
| `VCS/VideoDownloaderApp/handover/PROJECT_HANDBOOK.md` | v4.3 | Mô tả proxy, đổi giao diện, xử lý riêng vài trang; **không thấy mã `.py` tương ứng** |
| `VCS/VideoDownloaderApp/extension/` + `proxy_server.py` | 2026-05-28 | Hướng "1 click" dở dang |

**Năng lực so với danh sách khảo sát:**

| Hạng mục | Có? | Ghi chú |
|---|---|---|
| yt-dlp | ✅ | Gọi thư viện trong tiến trình, không tách subprocess |
| HLS/DASH | Chỉ qua yt-dlp | Không có code riêng |
| Bắt request mạng | ❌ | `content-script.js:424-427` là hàm rỗng; `webRequest` chỉ nằm trong tài liệu nghiên cứu |
| Quét trang | ⚠️ | `content-script.js:304-358` đọc `<video>`, `<source>`, regex trong `<script>`; bỏ qua URL `blob:` |
| Headless browser | ❌ | |
| Nhập cookie | ✅ | Trình duyệt hoặc `cookies.txt` (`handover/downloader.py:119-123`, `:199-205`) |
| Ghép ffmpeg | ✅ | Qua yt-dlp (`merge_output_format`) |
| Quay màn hình | ❌ | Tên "Capture" gây hiểu nhầm |
| Site yt-dlp không hỗ trợ | ❌ | Chỉ báo lỗi; ý tưởng extension chưa chạy được |
| Chọn chất lượng | ✅ | Lấy độ cao thật từ `formats` (`handover/app.py:375-385`) |
| Retry | ⚠️ | Chỉ `sleep_interval_requests` và mặc định của yt-dlp; handbook ghi có chỉnh retry nhưng không thấy code |
| Song song | ⚠️ | 16 phân mảnh trong 1 video; hàng đợi tải tuần tự từng video |
| Tiếp tục tải | ⚠️ | Dựa vào file tạm của yt-dlp |

**Mức hoàn thiện:**

- App desktop v2.7 dùng được, nhưng không có test tự động (các `test_*.py` là script chạy tay).
- Extension **không thể nạp được**: thư mục `extension/icons/` trống, thiếu `popup.js` và `styles.css`. `manifest.json:6-10` thiếu quyền `alarms` trong khi `background.js:165` gọi `chrome.alarms`.
- `proxy_server.py` chỉ qua được `/status`. Lần tải thật duy nhất trong `proxy.log` lỗi `[Errno 22] Invalid argument`.
- Tiến trình proxy không bao giờ cập nhật, vì `proxy_server.py:63` dò theo id video còn `jobs` lưu theo `job_id`. Nút huỷ (`:208-214`) chỉ đổi nhãn, không dừng tải.

## 2. DownloadHelper bắt video bằng cách nào

**Cơ chế (theo tài liệu của hãng):**

- Extension theo dõi request mạng và điều hướng trang để nhận ra luồng HLS, DASH và audio/video thường ([chính sách riêng tư](https://v10.downloadhelper.net/privacy)).
- Mỗi 24 giờ nó tải một file JSON hướng dẫn cách phát hiện, nên sửa được hành vi mà không cần phát hành bản mới (cùng nguồn).
- Trang chủ công bố hỗ trợ hơn 1.000 website ([downloadhelper.net](https://downloadhelper.net/)).
- Từ v10.1 không còn cần Companion App ([changelog](https://downloadhelper.net/changelog)). Companion cũ dùng native messaging, kèm ffmpeg, giấy phép GPL-2.0, và đã ngừng phát triển từ 2025-12-15 ([vdhcoapp](https://github.com/aclap-dev/vdhcoapp)).
- Với DRM: *"cannot and will never try to break DRM protections"* ([bài trợ giúp](https://help.downloadhelper.net/article/14-what-can-i-do-if-the-video-is-protected-by-drm)).

**Cập nhật 2026-11-01 (đọc gói công khai 10.6.7.2 trên AMO, chỉ đọc, không chạy):** bước tải nằm trong trình duyệt: `download_worker/main.js` gọi `fetch` từng phần, ghép bằng FFmpeg WASM (`libav`), không có companion app. `service/main.js` dùng `declarativeNetRequest` thêm header cho các request đó. Giấy phép là "All Other Rights Reserved": chỉ học ý tưởng, không chép code. Còn `yt-dlp` của Sublix chạy ngoài trình duyệt nên không dùng được kết nối của trình duyệt.

**Vì sao nó có vẻ bắt được hầu hết video (phần này là suy luận của tôi):** dù giao diện player thế nào, hay video chạy qua `blob:`, trình duyệt vẫn phải tải manifest và phân đoạn qua mạng. Vì nghe ở tầng mạng, nó không cần hiểu từng trang. Nó cũng có sẵn cookie và phiên đăng nhập của người dùng. Đây là chỗ khác căn bản với yt-dlp: yt-dlp đứng ngoài và phải có extractor cho từng trang.

**Cùng là "bắt từ trình duyệt" nhưng rất khác nhau:**

| | yt-dlp (Sublix hiện tại) | DownloadHelper | Video Capture Soft |
|---|---|---|---|
| Nhận diện video | Extractor theo trang | Nghe mạng, chung cho mọi trang | Quét DOM + vài trang cụ thể |
| Trang lạ | Thường báo `Unsupported URL` | Thường vẫn thấy nếu phát được | Chỉ thấy khi có URL trực tiếp trong HTML |
| `blob:` / phát qua MSE | Tuỳ extractor | Thấy phân đoạn qua mạng | Bỏ qua |
| Phiên đăng nhập | Cần `cookies.txt` | Có sẵn | Không gửi kèm cookie |
| DRM | Không | Không | Không |

**Giới hạn cần nói thẳng với PO:** bắt link theo cách này chỉ là thấy được URL. Link thường có token hết hạn nhanh, và phân đoạn có thể mã hoá. Video DRM vẫn không xem được dù có tải về file; người dùng DownloadHelper cũng [báo lỗi tương tự](https://github.com/aclap-dev/video-downloadhelper/discussions/2288). Nghe mạng là cơ chế chung nên về kỹ thuật chạy trên mọi trang. Sublix không thêm xử lý riêng nào cho trang lậu, và vẫn nhắc người dùng chỉ tải nội dung họ có quyền.

## 3. Kỹ thuật nên đưa vào Sublix

### 3a. Sửa lỗi có sẵn (làm trước)

| # | Việc | Tham chiếu Sublix | Tham chiếu ngoài | Công sức | Rủi ro |
|---|---|---|---|---|---|
| 1 | **Tiến trình HLS/DASH phân mảnh đứng ở 0 %** (`BUG-H31`). yt-dlp in `1048576\|NA\|73741824.5\|…`: ô tổng là `NA` nên `mod.rs:1483-1485` loại cả dòng. Ô ước tính là số thực nên `parse::<u64>` cũng hỏng. Sửa luôn chỗ `speed` về rỗng: giữ tốc độ gần nhất | `downloader/mod.rs:1483-1491`, `:1500` | yt-dlp `downloader/fragment.py:230-237, 261-266`; `VCS/handover/downloader.py:59-67` (giữ tốc độ) | S | Thấp. Nên tách parser thành hàm thuần có test |
| 2 | **Link trực tiếp bị trùng tên file** (`BUG-H32`). Hai link `.../index.m3u8` khác site đều cho id `index`, nên cùng ra `index [index].mp4`. Link sau nhận "already been downloaded" và **báo thành công với video của link trước** — đúng loại lỗi `BUG-046` | `mod.rs:1046`, `:1553` | yt-dlp `extractor/common.py:3977-3978` | S–M | Trung bình: `[id]` đang được dùng ở `extract_bracketed_video_id` và file phụ đề; với `generic_video` nên thay id bằng hash URL |
| 3 | **`cookies.txt` không được dùng khi xem thông tin và mở playlist** (`BUG-H33`). `fetch_video_info` không nhận cookie; `expand_playlist` chỉ nhận cookie trình duyệt, đường mà `start_download` đã tắt | `mod.rs:849`, `:1727-1739`, `batch.rs:158-162`, `lib.rs:1943`, `DownloaderView.tsx:860` | `VCS/handover/downloader.py:95-123` | S | Thấp. Dùng chung `resolve_cookie_args` (`mod.rs:1278`) |

### 3b. Cải tiến nhỏ

| # | Việc | Tham chiếu Sublix | Tham chiếu ngoài | Công sức | Rủi ro |
|---|---|---|---|---|---|
| 4 | **Tải phân mảnh song song `-N`**. Sublix chưa truyền, yt-dlp mặc định 1 nên HLS tải từng mảnh một. Đề xuất mặc định `-N 4`; không dùng 16 | `mod.rs:1067-1075` | `VCS/handover/downloader.py:196-197`; `HANDOVER.md:178` (từng gặp 404 do nhiều luồng) | S | Trung bình: 3 video song song × 4 = 12 kết nối; nên tắt cho Bilibili (hay bị 412) |
| 5 | **Báo sớm DRM và livestream**. Nhận lỗi `DRM protected` thành thông báo tiếng Việt "không hỗ trợ". Đọc `is_live` để cảnh báo, tránh tải vô tận | `platform_error_hint` `mod.rs:676`, `VideoInfo` `:47` | yt-dlp `YoutubeDL.py:1194` | S | Thấp |
| 6 | **Chọn chất lượng theo video thật**: đọc `formats` trong JSON đã có, chỉ hiện độ phân giải tồn tại | `VideoInfo` `mod.rs:47`, `build_format_args` `:750` | `VCS/handover/app.py:375-385` | S–M | Thấp |
| 7 | **Thử lại có giãn cách**: `--retry-sleep` và `--socket-timeout` | `mod.rs:1067-1075` | yt-dlp `options.py:615, 1036` | S | Thấp |
| 8 | **Gợi ý link từ clipboard**: khi cửa sổ được focus, hiện chip "Dán link vừa copy?". Chỉ làm khi người dùng bấm, không tự gọi mạng như repo kia | `DownloaderView.tsx` | `VCS/handover/app.py:306-321` | S | Trung bình: riêng tư, và đọc clipboard trong WebView2 có thể hiện hộp xin quyền |
| 9 | **Tách thư mục tạm `-P temp:`** để tránh lỗi khoá file WinError 32 khi Explorer đang mở thư mục. `ISSUE_LOG` chưa ghi nhận lỗi này ở Sublix, nên chỉ là phòng ngừa | `mod.rs:1046`, `:1540`, `cancel_download :2163` | `VCS/handover/downloader.py:157-166` | M | Trung bình: dòng `Destination:` sẽ trỏ vào thư mục tạm; phải đổi sang `--print after_move:filepath` và sửa logic huỷ |

### 3c. Bắt video kiểu DownloadHelper

| # | Việc | Tham chiếu Sublix | Tham chiếu ngoài | Công sức | Rủi ro |
|---|---|---|---|---|---|
| 10 | **Trình duyệt nhúng + quan sát mạng** (chi tiết bên dưới) | `TSK-V015-BROWSER-SPIKE`; `capabilities/default.json`; `webview2-com 0.39.1` trong `Cargo.lock` | [`WebResourceResponseReceived`](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2_2) | L | Cao, xem bên dưới |
| 11 | **Lấy cookie từ trình duyệt nhúng** sang file tạm cho yt-dlp, qua `CookieManager` của WebView2. Người dùng tự đăng nhập trong app; tránh được việc Chrome/Edge chặn đọc cookie (lý do Sublix tắt đường cookie trình duyệt ở `mod.rs:1721-1739`) | `mod.rs:1721-1739` | Tài liệu `ICoreWebView2_2` | M | Cao: đây là cookie phiên đăng nhập. Chỉ lấy đúng domain đang tải, xoá sau job, không ghi log, không lưu vào config |
| 12 | **Extension "Gửi sang Sublix"** cho trình duyệt thật. **Hoãn** đến khi #10 chạy ổn. Nếu làm: chỉ gửi khi người dùng bấm, dùng native messaging | Chưa có `single-instance`, deep-link | `VCS/.../extension/`, [`webRequest` MV3](https://developer.chrome.com/docs/extensions/reference/api/webRequest), `vdhcoapp` | L | Cao: thêm một sản phẩm phải phát hành và cập nhật |

**Thiết kế đề xuất cho #10:**

1. Mở cửa sổ `capture` riêng để tải trang ngoài. Không thêm cửa sổ này vào `capabilities/default.json`, nên trang ngoài không gọi được lệnh Tauri.
2. Phía Rust lấy WebView2 qua `with_webview`, đăng ký `WebResourceResponseReceived`, lọc theo `Content-Type` và đuôi (`m3u8`, `mpd`, `mp4`, `webm`). Không chèn JS vào trang.
3. Gom thành danh sách ứng viên: bỏ phân đoạn lẻ, chỉ giữ manifest và file hoàn chỉnh. Không tự tải gì; người dùng bấm chọn.
4. Khi tải: **thử URL trang bằng yt-dlp trước**. Chỉ khi không được mới dùng URL manifest, kèm cookie (#11) và `--referer` là trang gốc đang xem.
5. Manifest có dấu hiệu DRM thì ghi rõ "không tải được", không thử tiếp.

**Rủi ro phải kiểm trong spike 1 ngày:**

- Tài liệu không nói rõ event có báo request media hay không. **Đây là điều kiện sống còn:** nếu không báo, hướng #10 phải đổi.
- `webview2-com` dùng `windows 0.62`, còn `Cargo.toml` của Sublix dùng `windows 0.58`. Kiểu dữ liệu có thể không khớp, cần thêm phụ thuộc phiên bản thứ hai.
- Một số trang có thể không phát trong WebView2. Không xử lý theo hướng giả mạo trình duyệt.

## 4. Không nên chép

| Thứ | Vì sao |
|---|---|
| Giả dấu vân tay TLS (`impersonate`) ở `handover/downloader.py` | Có tồn tại, ghi rõ để vượt Cloudflare. Ngoài phạm vi; `docs/VIDEO_DISCOVERY_RESEARCH.md` §5b cũng cấm vượt chống bot |
| Proxy để né chặn IP, xử lý riêng vài trang trong handbook và `content-script.js:144-298` | Ngoài phạm vi, chỉ ghi nhận là có |
| `nocheckcertificate`, `CERT_NONE` | Tắt kiểm tra chứng chỉ, mở đường tấn công giữa đường |
| Ép `player_client=android/tv` | Sublix đã trả giá ở `BUG-V095-01` (chỉ còn 360p) |
| User-Agent ghi cứng | Lỗi thời nhanh, không giải quyết gốc vấn đề |
| 16 thanh "luồng" giả bằng `random` (`handover/app.py:665-687`) | Hiển thị số liệu không có thật |
| Tự tải mọi video phát hiện được (`content-script.js:406-411`) | Người dùng chỉ mở trang là máy đã tải, tốn ổ đĩa và gây bất ngờ |
| Flask localhost không token, mỗi URL một thread (`proxy_server.py`) | Không xác thực, không giới hạn; Sublix đã có `ACTIVE_JOBS` và hàng đợi tốt hơn |
| Parse `_percent_str`, tên file `%(title)s` không id | Sublix đã có cách tốt hơn (`--progress-template`, `[%(id)s]`) |
| Gọi yt-dlp trong tiến trình app | Không kill được; Sublix dùng subprocess + Job Object |
| File JSON hành vi tải về mỗi 24 giờ (ý của DownloadHelper) | Thêm đường cập nhật từ xa và vấn đề tin cậy; quy tắc nên nằm trong code |
| Mã của `vdhcoapp` | GPL-2.0 và đã ngừng phát triển; chỉ tham khảo ý tưởng |

Những thứ repo kia có nhưng Sublix đã làm tốt hơn: hàng đợi 3 song song, chọn mục playlist, tạm dừng/tiếp tục, đánh dấu việc bị gián đoạn, cookie `cookies.txt`, hint lỗi tiếng Việt, kiểm tra ổ đĩa.

## 5. Top 5 ưu tiên

| Hạng | Việc | Công sức | Lý do |
|---|---|---|---|
| 1 | **#1 + #2 + #3** — sửa `BUG-H31..H33` | S–M | Là nền của mọi việc HLS; hiện có thể báo thành công với sai file |
| 2 | **#4 + #5 + #7** — `-N 4`, báo DRM/live, thử lại giãn cách | S | Rẻ, tải HLS nhanh và ổn định hơn ngay |
| 3 | **Spike #10** — 1 ngày, trả lời đúng một câu: event có thấy manifest không | S–M | Quyết định có đi tiếp hướng DownloadHelper không |
| 4 | **#10 + #11** — làm thật nếu spike đạt | L | Đây là phần tạo ra khác biệt: tải được trang yt-dlp không biết |
| 5 | **#6** — chất lượng theo video thật | S–M | Hết cảnh chọn 4K nhưng video không có |

Các mục #8, #9, #12 chưa cần xếp lịch.

## 6. Nguồn

- Mã nguồn: `VCS/` và `src-tauri/src/downloader/` đọc trực tiếp ngày 2026-10-31.
- yt-dlp 2026.08.19 cài ở Python người dùng trên máy này. Sublix có thể chạy bản `yt-dlp` khác, nên cần kiểm lại khi sửa.
- [downloadhelper.net](https://downloadhelper.net/) · [Chính sách riêng tư](https://v10.downloadhelper.net/privacy) · [Changelog](https://downloadhelper.net/changelog) · [Bài trợ giúp về DRM](https://help.downloadhelper.net/article/14-what-can-i-do-if-the-video-is-protected-by-drm)
- [aclap-dev/vdhcoapp](https://github.com/aclap-dev/vdhcoapp) · [Thảo luận về DRM](https://github.com/aclap-dev/video-downloadhelper/discussions/2288)
- [WebView2 `ICoreWebView2_2`](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2_2) · [Chrome `webRequest`](https://developer.chrome.com/docs/extensions/reference/api/webRequest)
