# Tiến độ Atlas Quizz

## Phase 0 — Đạt cổng nghiệm thu

- Đã đọc Master Prompt và Phụ lục A. Workspace ban đầu chỉ có file đặc tả, thuộc root và chưa có metadata Git. Đổi chủ sở hữu thư mục dự án để tài khoản làm việc có thể ghi, giữ nguyên file đặc tả.
- Khởi tạo Git nhánh main và nhập skeleton chính thức laravel/rust v0.2.0 ở commit 46f28287150d7de2e8f39238d78473f697d6ed86. Pin framework 0.2.0.
- VPS Ubuntu 24.04.4 x86_64, 4 CPU, 7.7 GiB RAM, Git 2.43.0, Docker server 29.10.0. Node/npm hệ thống là 18.19.1/9.2.0. Cài Rust 1.99.0 bằng rustup-init đã kiểm tra SHA-256, dùng Node 24.23.0/npm 11.21.3 riêng trong tài khoản làm việc.
- Đã khởi động PostgreSQL 17.12 trong container riêng, bind localhost và dùng mật khẩu ngẫu nhiên trong cấu hình local được gitignore. pg_isready xác nhận đang nhận kết nối.

- Đã kiểm tra SHA-256 của gói Laravel CLI 0.5.2 và chạy laravel new --help, laravel migrate:status.
- Cargo build --locked và test --locked chạy thành công, 2 test pass. npm ci, npm run types:check và npm run build chạy thành công. npm audit ghi nhận hai mục mức cao trong chuỗi dependency demo WebGPU sẽ rút khỏi ứng dụng ở Phase 1.
- Smoke trên VPS bằng binary, PostgreSQL atlas_quizz_spike và asset build. Cả ba migration đã chạy, /up, /api/version, HTML Inertia, JSON Inertia và JavaScript fingerprinted đều trả 200. Laravel đã ghi session vào PostgreSQL. Probe ban đầu nhận 409 khi thiếu X-Inertia-Version, lần chạy dùng version từ HTML trả 200.
- ldd xác nhận binary x86_64 dùng glibc và libgcc trên Ubuntu. Không cần tiến trình Node để phục vụ asset build. Source Laravel có Application::boot và into_router, đồng thời Request::into_http và Response::from_http cho phép chuyển qua Tower service như rmcp. Việc chạy adapter với client thật thuộc Phase 7.
- Probe tích hợp ngoài repository chạy rmcp 3.12.1 qua handler Laravel trên localhost. Request không có chứng thực fixture trả 401, initialize có chứng thực trả JSON-RPC thành công và /readyz trả 200 trên cùng listener. Điểm ghép dùng Request::into_http, Tower oneshot và chuyển body về kiểu Axum trước Response::from_http.
- File Phase 0 gồm cây skeleton chính thức, Cargo.toml, Cargo.lock, rust-toolchain.toml, .gitignore và ba tài liệu docs. Có thể chạy bằng npm ci, npm run build, cargo run --locked -- migrate và cargo run --locked sau khi cung cấp .env trỏ đến PostgreSQL riêng.

## Phase 1 — Đạt cổng nghiệm thu

### Chức năng

- Schema PostgreSQL đã có admin singleton, câu hỏi và đề theo version, import ledger, lượt làm bài và câu trả lời, trigger, FK và ba view kết quả. Laravel quản lý transaction migration và bảng session PostgreSQL.
- Lệnh atlas:teacher tạo tài khoản qua terminal. Đã có đăng nhập Argon2id, giới hạn đăng nhập, CSRF, bảo vệ trang quản trị và thu hồi phiên khi đăng xuất.
- Atlas UI có trang chủ, trang đăng nhập, tổng quan quản trị dùng số liệu PostgreSQL, giao diện lỗi, font Be Vietnam Pro cục bộ và logo compass. Có liveness, readiness, Compose local và GitHub Actions.

### File tạo hoặc sửa

| Phần | File |
| --- | --- |
| SQL | database/migrations/0001_01_01_000000_create_sessions_table.rs, database/migrations/2026_12_08_000000_create_atlas_schema.rs, database/migrations/atlas_schema.sql |
| Backend | src/app.rs, src/lib.rs, src/config/database.rs, src/actions/{mod,identity}.rs, src/models/{mod,teacher}.rs, src/console/{mod,teacher}.rs, src/http/handlers/{mod,home,admin,teacher_sessions}.rs, src/http/middleware/{mod,handle_inertia_requests}.rs, src/routes/{mod,web,health}.rs |
| Frontend | resources/css/app.css, resources/js/app.tsx, resources/js/components/ui/button.tsx, resources/js/layouts/atlas-layout.tsx, resources/js/pages/{Home,Error}.tsx, resources/js/pages/Admin/{Login,Overview}.tsx, resources/views/app.html, public/atlas.svg, public/fonts/OFL-Be-Vietnam-Pro.txt |
| Dependency, CI và môi trường | Cargo.toml, Cargo.lock, package.json, package-lock.json, tsconfig.json, vite.config.ts, .env.example, .github/workflows/ci.yml, infrastructure/compose.yaml |
| Test và hướng dẫn | src/testing.rs, tests/{identity,pages,schema,schema_races}.rs, README.md, docs/{IMPLEMENTATION_PLAN,ARCHITECTURE,PROGRESS}.md |

Gỡ demo WebGPU, route/API mẫu, seed user và worker mẫu từ skeleton vừa khởi tạo. Migration mẫu của Phase 0 từng chạy trên database spike riêng. Bản gốc Master Prompt giữ nguyên SHA-256 1e443536589d455e935ec5957d6068139d615d899956724536ea1b8c7d45924b.

### Kết quả kiểm thử

- Migrate và migrate:status báo ba migration đã chạy trên PostgreSQL 17.12. Probe database chưa migrate cho /readyz 503 và /healthz 200. Docker Compose đã khởi động service, healthcheck pass và truy vấn đúng database.
- Test integration chạy với PostgreSQL thật. Đã kiểm tra ràng buộc và rollback, điểm và review view, bảo vệ trang quản trị, CSRF, rate limit, thuộc tính cookie, phiên đăng xuất và race giữa seal/publish với sửa dữ liệu liên quan.
- npm ci, npm run types:check, npm run check và npm run build chạy thành công. npm audit --audit-level=high báo 0 lỗ hổng.
- Chromium qua Playwright 1.49.1 kiểm tra trang chủ ở 360, 768, 1024 và 1440 px, font tiếng Việt WOFF2 cục bộ, lỗi mật khẩu, đăng nhập bằng bàn phím, tải lại giữ phiên và hủy quyền truy cập sau đăng xuất.
- Lệnh key:generate đã được thử với bản sao .env.example. Hướng dẫn chạy và test ở README. VPS giữ PostgreSQL local trong container atlas-quizz-phase0-db, với .env được gitignore.
- cargo fmt --check và cargo clippy --locked --all-targets -- -D warnings đều pass. cargo test --locked pass 7 test với PostgreSQL 17.12. Cargo build chạy thành công ở cả dev và release. Release build nguội trên VPS giới hạn hai job mất 9 phút 23 giây.
- npm run dev phục vụ HTML Inertia và Vite client với SSR tắt. Smoke từ thư mục deploy riêng xác minh binary release Linux phục vụ /healthz, /readyz, HTML đăng nhập, cookie Secure/HttpOnly/SameSite=Lax và đúng nội dung asset fingerprinted khi Node không nằm trong PATH. Probe production cần Host khớp APP_URL, probe dùng địa chỉ loopback làm Host nhận 400 theo kiểm tra hosts của framework.
- Chromium chạy lại thành công bằng role PostgreSQL runtime có quyền tối thiểu. Truy vấn quyền báo role không thể CREATE trong public hoặc TRUNCATE admin_accounts.
- Các lệnh của CI cơ bản đã chạy local. Repo chưa có remote nên chưa có lượt chạy hosted GitHub Actions. Không còn blocker cho Phase 0 và Phase 1. Thử tải, khôi phục backup, TLS qua reverse proxy và kiểm thử MCP với client ngoài theo các phase tương ứng.
