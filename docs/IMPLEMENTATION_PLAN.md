# Kế hoạch triển khai Atlas Quizz

[Master Prompt](../ATLAS_QUIZZ_MASTER_PROMPT.md) là nguồn yêu cầu, gồm SQL tham chiếu ở Phụ lục A.

## Phase 0 — Kiểm chứng kỹ thuật

- [x] Kiểm kê VPS, repository và toolchain, đối chiếu tài liệu và source chính thức.
- [x] Khởi tạo Git và nhập skeleton Laravel Rust v0.2.0 tại thư mục hiện tại.
- [x] Pin toolchain và dependency, chạy build Rust và frontend từ lockfile.
- [x] Migrate trên PostgreSQL cục bộ, chạy test, kiểm tra endpoint, Inertia HTML và asset từ cùng origin.
- [x] Xác minh session PostgreSQL, custom route, phương thức mount MCP và gói triển khai Linux.

## Phase 1 — Nền tảng

- [x] Chuyển Phụ lục A thành migration có transaction và kiểm thử các ràng buộc, trigger, view trên PostgreSQL thật.
- [x] Bootstrap một Teacher dùng Argon2id. Đăng nhập có rate limit, CSRF và database session. Bảo vệ trang quản trị, thu hồi session khi đăng xuất.
- [x] Atlas UI shell tiếng Việt với React Inertia, Tailwind, Be Vietnam Pro cục bộ, responsive và bàn phím.
- [x] Liveness và readiness, hướng dẫn chạy local và GitHub Actions CI.
- [x] Kiểm tra build, test PostgreSQL và smoke test trình duyệt trên ứng dụng đang chạy.

Phase 2–7 theo thứ tự trong Master Prompt. Test tải, staging và backup/restore là các cổng trước production theo roadmap.
