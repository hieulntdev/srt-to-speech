# Changelog

## [Unreleased]

## [1.1.0] - 2026-12-27

### Added

- Chọn giọng có sẵn của VieNeu-TTS v3 Turbo trong **Voice Selection** để tạo
  âm thanh và chạy lại từng đoạn mà không cần MP3 mẫu. Ứng dụng ghi nhớ
  lựa chọn này. Chọn **Custom Voice (Cloning)** để tiếp tục dùng MP3 mẫu.
- Thêm giao diện Graphite bên cạnh Dark và Light.
- CLI hỗ trợ `--list-presets` để xem danh sách giọng và `--preset-id` để chọn giọng VieNeu.

### Changed

- Khi chạy lại một đoạn, ứng dụng kiểm tra giọng VieNeu đã chọn để tránh
  dùng lại âm thanh từ giọng khác trong cùng bộ nhớ đệm.

## [1.0.0] - 2026-12-26

### Added

- Ứng dụng Windows x64 tạo âm thanh từ phụ đề SRT bằng VieNeu hoặc MeloTTS.
- Nghe thử, chạy lại từng đoạn, kiểm tra nội dung bằng PhoWhisper và lưu dự án ZSP.
- Bộ cài NSIS kèm hai môi trường Python, FFmpeg và dữ liệu NLTK.

### Changed

- Ứng dụng dùng Tauri v2 và đọc tùy chọn từ thư mục `srt-to-speech`.

### Removed

- Bỏ tự động nhập tùy chọn từ thư mục của ứng dụng Studio cũ.
