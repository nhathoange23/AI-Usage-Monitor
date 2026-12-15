# AI Usage Monitor (Windows Taskbar & Tray)

Công cụ desktop siêu nhẹ viết hoàn toàn bằng **Rust thuần (0 crate ngoài)** kết hợp **Win32 API + GDI/GDI+**, nhúng trực tiếp lên thanh Taskbar Windows để theo dõi hạn mức sử dụng (usage `%` còn lại) và đồng hồ đếm ngược reset cho **Gemini (Antigravity)**, **Claude** và **GPT (Codex CLI)**.

## Tính năng chính
- **Siêu nhẹ (~2.7–4.5 MB RAM, ~0% CPU)**:
  - Không dùng Electron, WebView hay framework GUI nặng; toàn bộ Taskbar overlay, System Tray và cửa sổ Dashboard đều vẽ trực tiếp bằng `user32.dll`, `gdi32.dll`, `gdiplus.dll`, `shell32.dll`, `dwmapi.dll`.
- **Hiển thị trực tiếp trên thanh Taskbar Windows**:
  - Nhúng làm cửa sổ con của `Shell_TrayWnd`, tự động ẩn/hiện theo thanh Taskbar (không đè lên video/game toàn màn hình).
  - Giao diện chữ trong suốt 2 dòng căn gọn bên cạnh khay hệ thống, tự scale theo Per-Monitor DPI V2.
- **Đồng bộ usage thời gian thực (0 tốn token)**:
  - **Gemini & Claude (Antigravity)**: Tự động lấy qua `agy usage --json` (cả phiên 5 giờ và giới hạn tuần).
  - **GPT (Codex CLI)**: Đọc phần đuôi file log cục bộ `%USERPROFILE%\.codex\sessions\**\*.jsonl` (`rate_limits.primary` & `secondary`).
- **Dashboard GDI+ (Dark / Light mode)**:
  - Nhấn vào chữ trên Taskbar hoặc icon System Tray để mở bảng điều khiển với biểu đồ vòng tròn Donut cho phiên 5h và tuần.
  - Hỗ trợ nút **Làm mới**, chuyển đổi **Nền Tối (đen tuyền) / Nền Sáng**, và tự thu gọn RAM khi đóng cửa sổ.

## Cấu trúc mã nguồn
```text
ai-usage-monitor/
├── .gitignore
├── README.md
└── rust/
    ├── Cargo.toml
    └── src/
        ├── main.rs           # Taskbar child window, tray icon, event loop & unit tests
        ├── dashboard_win.rs  # Cửa sổ Dashboard GDI+ (Donut gauges, Dark/Light mode)
        ├── gdi.rs            # Double-buffered GDI+ & ClearType renderer
        ├── local_sync.rs     # Đồng bộ Codex JSONL & `agy usage --json`
        ├── models.rs         # AccountQuota, AppSettings, JSON persistence
        ├── json_mini.rs      # Bộ parse/serialize JSON không phụ thuộc crate ngoài
        └── win32.rs          # Win32 FFI bindings, Per-Monitor DPI V2, tạo app_icon.ico
```

## Build & Chạy từ mã nguồn

Yêu cầu: **Rust** (khuyên dùng toolchain `stable-x86_64-pc-windows-gnu` hoặc MSVC trên Windows).

```powershell
cd rust
cargo test
cargo build --release
```

File thực thi sau khi build nằm tại `rust/target/release/ai-usage-monitor.exe` (có thể copy ra thư mục gốc thành `AIUsageMonitor.exe` và chạy trực tiếp).
