# Atlas Quizz

Nền tảng thi trắc nghiệm nội bộ. Phase 0 và Phase 1 dựng Laravel Rust, PostgreSQL, giao diện Inertia và luồng quản trị dành cho một giáo viên. Lộ trình câu hỏi, nhập TXT, xuất bản, làm bài và Atlas Connect nằm trong [Master Prompt](ATLAS_QUIZZ_MASTER_PROMPT.md).

## Yêu cầu

Rust 1.99.0 với rustfmt và Clippy, Node.js 24.23.0 với npm, PostgreSQL 17.12, Git và trình biên dịch C. Hướng dẫn dùng Bash trên Linux hoặc WSL2. Với Windows, chạy các lệnh trong WSL2 và bật tích hợp Docker Desktop nếu dùng Compose. Laravel CLI 0.5.2 là tùy chọn, các lệnh dưới đây dùng Cargo.

## Lần chạy đầu trên máy phát triển

Từ thư mục dự án, dùng một PostgreSQL local riêng. Đoạn lệnh bên dưới khởi tạo database trong Compose và tạo .env với quyền đọc riêng của chủ sở hữu. Nếu .env đã tồn tại, giữ file đó và cấu hình kết nối PostgreSQL phù hợp trước khi chạy migration.

```bash
export ATLAS_DB_PASSWORD="$(openssl rand -hex 24)"
docker compose -f infrastructure/compose.yaml up -d --wait

(
    set -o noclobber
    umask 077
    sed "s/replace-me/${ATLAS_DB_PASSWORD}/" .env.example > .env
)
cargo run --locked -- key:generate
cargo run --locked -- migrate
cargo run --locked -- atlas:teacher
npm ci
npm run build
cargo run --locked
```

Giữ mật khẩu PostgreSQL của volume đã khởi tạo cho những lần chạy sau. Khi dùng PostgreSQL có sẵn, đặt DATABASE_URL trong .env và dùng một database riêng cho Atlas Quizz. Lệnh atlas:teacher hỏi tên, mật khẩu và xác nhận qua terminal, sau đó từ chối tạo tài khoản thứ hai. Mật khẩu cần ít nhất 12 ký tự và tối đa 72 byte.

Mở http://127.0.0.1:8000/ và dùng nút **Quản trị**. GET /healthz kiểm tra tiến trình. GET /readyz cần truy cập được PostgreSQL và thấy các đối tượng schema chính. Dùng npm run dev sau khi migrate để chạy Vite và Rust với theo dõi thay đổi.

Trên VPS đã chuẩn bị sẵn trong workspace này, dùng lại .env và PostgreSQL đang chạy. Các lệnh sau mở ứng dụng lần đầu từ Bash trên VPS.

```bash
export PATH="/home/coder/.cargo/bin:/home/coder/.local/share/atlas-quizz/tooling/node_modules/.bin:$PATH"
cargo run --locked -- atlas:teacher
cargo run --locked
```

## Kiểm thử PostgreSQL

Tạo database test riêng. Tài khoản PostgreSQL dùng cho test cần quyền tạo database vì Laravel tạo thêm bản sao có hậu tố cho từng test. Các lệnh dưới đây dùng service Compose được khởi tạo ở trên.

```bash
docker compose -f infrastructure/compose.yaml exec postgres createdb -U atlas atlas_quizz_test
export ATLAS_TEST_DATABASE_URL="postgres://atlas:${ATLAS_DB_PASSWORD}@127.0.0.1:55432/atlas_quizz_test"
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
npm run types:check
npm run check
npm run build
npm audit --audit-level=high
```

## Binary Linux và asset

Build bằng cargo build --locked --release và npm ci && npm run build. Chạy target/release/atlas-quizz với thư mục làm việc chứa resources/views, public/build và cấu hình môi trường. Reverse proxy HTTPS phục vụ trang Inertia, asset và endpoint chung origin. Giữ Host khớp hostname trong APP_URL khi proxy và khi probe trực tiếp qua loopback. Dùng APP_ENV=production, APP_DEBUG=false, APP_URL=https://<hostname> và APP_KEY riêng qua secret của môi trường. Giữ binary trên loopback khi reverse proxy chạy cùng máy.

Chạy atlas-quizz migrate --force với thông tin kết nối của role migration. Dùng một role runtime tách riêng với quyền đọc bảng phục vụ trang quản trị và đọc/ghi session, cache. Xem [kiến trúc](docs/ARCHITECTURE.md) để biết ranh giới quyền. Tiến độ triển khai và các test đã chạy nằm trong [báo cáo](docs/PROGRESS.md).
