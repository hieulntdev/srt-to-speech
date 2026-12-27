# srt-to-speech 1.1.0

Ứng dụng Tauri v2 trên Windows x64 tạo audio theo từng cue SRT, cho phép nghe
thử, retry, kiểm tra với PhoWhisper và lưu dự án ZSP. **Windows 11 x64** là
môi trường đã thử. Windows 10 x64 cần kiểm tra riêng.

## Cài đặt trên Windows x64

Dùng Windows 11 x64, PowerShell 64-bit và thư mục clone có đường dẫn ngắn.
Cần đủ dung lượng cho hai môi trường Python, Cargo, bộ cài và các model.
Máy Intel hoặc AMD có thể chạy bằng CPU.

Cài các công cụ sau rồi mở PowerShell mới.

- Visual Studio Build Tools với **Desktop development with C++**, MSVC x64,
  Windows SDK và Microsoft Visual C++ Redistributable x64.
- Rust stable qua rustup với toolchain `stable-x86_64-pc-windows-msvc`.
- Node.js x64 từ 22.12 kèm npm, WebView2 Runtime, `curl.exe` và `tar.exe`.
- FFmpeg x64 standalone có `ffmpeg.exe` trên PATH. Nếu cần, đặt
  `$env:SRT_TO_SPEECH_FFMPEG` thành đường dẫn tuyệt đối đến EXE trong phiên hiện tại.
  Khi đóng gói, dùng bản phân phối có tệp `LICENSE` ở cấp trên thư mục chứa EXE.

Từ thư mục gốc sau khi clone, chạy các lệnh sau. Cần Internet khi cài lần đầu.
Tham số execution policy chỉ áp dụng cho tiến trình đang chạy.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/setup.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/start.ps1
```

Setup tải CPython 3.12.10 x64 từ NuGet, kiểm tra SHA-256, tạo hai môi trường
trong `build/deps/`, cài các gói từ `requirements*.txt`, kiểm tra import và
chạy `npm ci` theo `package-lock.json`. Python hệ thống là tùy chọn.
Dùng `-Engine vieneu` hoặc `-Engine melotts` với setup để cài riêng.
Test Build cần VieNeu. Để dùng cả hai engine hoặc tạo bộ cài, chạy setup mặc định.

`start.ps1` tạo Test Build mới và chạy ứng dụng. Khi phát triển, có thể đặt
`SRT_TO_SPEECH_PYTHON` và `SRT_TO_SPEECH_MELOTTS_PYTHON` thành đường dẫn tuyệt đối
đến các `python.exe` tương thích. Mặc định dùng `build/deps/vieneu/Scripts/python.exe`
và `build/deps/melotts/Scripts/python.exe`.

## Runtime và dữ liệu

- VieNeu v3 Turbo hỗ trợ giọng có sẵn và clone giọng từ MP3 tham chiếu 3–8 giây. Mặc định CPU
  dùng ONNX int8. Các biến `SRT_TO_SPEECH_TTS_BACKEND`, `SRT_TO_SPEECH_TTS_DEVICE`,
  `SRT_TO_SPEECH_TTS_PRECISION` và `SRT_TO_SPEECH_TTS_THREADS` điều khiển backend.
- MeloTTS dùng speaker dựng sẵn cho EN, ES, FR, ZH, JP, KR. Thiết bị
  `SRT_TO_SPEECH_MELO_DEVICE` nhận `auto`, `cpu`, `cuda` hoặc `cuda:<index>`.
  CUDA cần phần cứng và PyTorch tương thích. Bản đã kiểm tra dùng CPU.
- Hai môi trường có NumPy, Tokenizers và Hugging Face Hub khác phiên bản.
  Không trộn dependency. Cả hai có ASR. Save và Validate Now dùng VieNeu.
- Model tải khi cần, lưu dưới `%USERPROFILE%\.cache\huggingface` theo mặc định.
  MeloTTS dùng thêm UniDic, từ điển Hàn và NLTK. Lần đầu có thể tải nhiều GB.
- Activity Log hiển thị tiến độ, kết quả và lỗi trong phiên làm việc.
  Cache retry nằm cạnh output và được dọn khi thoát. Lưu ZSP trước khi đóng.
- WebView2 lưu giao diện (Dark, Graphite hoặc Light), giọng VieNeu, số luồng,
  model và tỷ lệ chia bảng trong localStorage.
  Lần đầu mở, ứng dụng đọc bản sao của dữ liệu cũ trong `%APPDATA%\srt-to-speech`
  và ưu tiên tùy chọn đã có. Giao diện mặc định tối cho người dùng mới.
  Nếu đã có thư mục retry từ phiên trước, lần tạo mới giữ lại bản sao
  `.backup-<pid>` cạnh output.

## Usage

1. Chọn file phụ đề `.srt`.
2. Chọn **TTS Model**. Với VieNeu, chọn giọng có sẵn trong **Voice Selection**
   hoặc chọn **Custom Voice (Cloning)** và cung cấp MP3 mẫu. Với MeloTTS,
   chọn Language và Speaker.
3. Chọn thư mục output và số **Processing Threads** (mặc định 4).
4. Bấm **Create Audio** và theo dõi progress/Activity Log.
5. Dùng **Play** để nghe WAV đã tạo ngay từ retry cache.
6. Dùng **Retry** cho một cue hoặc **Retry Failed** cho các cue lỗi/thiếu.
7. Bấm **Validate Now** để so nội dung audio hiện có với SRT khi cần.
8. Bấm **Save Project** để đóng gói trạng thái hiện có thành `.zsp` cùng tên SRT.

Cancel giữ lại các cue hoàn thành. Save Project là thao tác riêng và không tự
chạy sau synthesis; archive cũ chỉ bị thay thế sau khi archive mới hợp lệ.

## Build và bộ cài Windows

```powershell
# Test Build mặc định
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build.ps1

# Kiểm thử hồi quy Python, TypeScript, renderer và Rust
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/test.ps1

# Release Build và bộ cài NSIS
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build.ps1 -BuildType release
```

Mỗi lần build, script dọn thư mục của loại build được chọn, đọc version từ
`src-tauri/tauri.conf.json`, chạy Tauri với `Cargo.lock` và kiểm tra tên,
phiên bản cùng dung lượng EXE. Hai loại build dùng chung `build/deps/`.
Thư mục `.work/` bên trong từng loại chứa frontend, Cargo và tài nguyên tạm.
Script dọn `.work/` sau khi build thành công.

| Đầu ra với version 1.1.0 | Đường dẫn |
| --- | --- |
| Test Build dùng runtime của dự án | `build/test/SrtToSpeech-test-1.1.0.exe` |
| Release Build | `build/release/SrtToSpeech-release-1.1.0.exe` |
| Bộ cài NSIS x64 theo người dùng | `build/release/srt-to-speech_1.1.0_x64-setup.exe` |

Release kiểm tra import trong hai runtime độc lập và đóng gói bằng NSIS.
Khi chạy EXE trực tiếp, giữ `backend/`, `runtime/`, `tools/` và `nltk_data/`
cạnh EXE. Bộ cài bao gồm các thư mục này và tải WebView2 khi cần.
Người dùng cuối có thể chạy ứng dụng mà không cần cài các công cụ phát triển.

Đóng ứng dụng trước khi nâng cấp. Gỡ từ Settings hoặc `uninstall.exe`.
Để giữ cài đặt, bỏ chọn tùy chọn xóa dữ liệu ứng dụng.
Bản build nội bộ chưa ký. Kiểm tra chữ ký, giấy phép phân phối và bộ cài
trên máy Windows sạch trước khi phát hành.

## Cấu trúc

`frontend/` chứa HTML, CSS, renderer và bridge TypeScript. `src-tauri/` quản lý
cửa sổ, hộp thoại, kiểm tra đường dẫn, tiến trình và event. `srt_to_speech/`
chứa parser, pipeline, ASR, TTS, kiểm tra WAV và đóng gói ZSP.
`scripts/` chứa quy trình setup, build và đóng gói. `DESIGN.md` là tài liệu
tham khảo giao diện. `AGENTS.md` ghi quy tắc quản lý version và Clean Source.

## Chẩn đoán

Dùng `build\deps\vieneu\Scripts\python.exe -m srt_to_speech.tts.hardware` để xem backend.
Nếu thiếu DLL, xem log và chạy lại setup. Nếu tải model lỗi, kiểm tra kết nối
và cache Hugging Face. Với file dài, dùng thư mục gốc ngắn để tránh giới hạn
của các thư viện native. FFmpeg dùng filter `atempo` khi audio dài hơn slot.

Các contract cần giữ khi phát triển:

- Rust gọi `backend_entry.py`; backend nạp `srt_to_speech.pipeline` trong cùng process.
- CLI không truyền `--tts-model` vẫn chọn VieNeu. MeloTTS dùng
  `--tts-model melotts --melo-language EN --melo-speaker EN-US`.
- Tên field, thứ tự xử lý, JSON event, retry directory và output `.zsp` là
  contract giữa UI/backend, không đổi nếu không có migration rõ ràng.
- Duration matching dùng các biến `SRT_TO_SPEECH_DURATION_TOLERANCE_MS`,
  `SRT_TO_SPEECH_QUALITY_WARNING_SPEED`, `SRT_TO_SPEECH_SEVERE_WARNING_SPEED` và nhóm
  `SRT_TO_SPEECH_SILENCE_*` được mô tả cạnh constant trong
  `srt_to_speech/audio_validation.py`.
- Router TTS nằm trong `srt_to_speech/tts/__init__.py`; engine được import lazily để
  VieNeu không cần PyTorch/MeloTTS và MeloTTS không ảnh hưởng runtime VieNeu.

Phiên bản ứng dụng hiện tại: **1.1.0**.
