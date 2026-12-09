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
- Baseline `bb00192` đã qua [GitHub Actions](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48087778356). Thử tải, khôi phục backup, TLS qua reverse proxy và kiểm thử MCP với client ngoài theo các phase tương ứng.

## Phase 2 — Đạt cổng nghiệm thu

- Ngân hàng câu hỏi có tìm kiếm cursor, tạo/bổ sung phiên bản đã seal, xem trước, lưu trữ và tái sử dụng câu trong đề. Parser TXT báo dòng, trường và lý do, giữ dấu dòng gốc với BOM/CRLF, Markdown, code fence và công thức. Nhập theo lô có receipt idempotent, giới hạn cấu hình và hàng chờ duyệt PostgreSQL.
- Thêm src/imports/, src/actions/{questions,drafts}.rs, src/config/imports.rs, handler quản trị, các trang Admin/{Questions,Import,Review}.tsx, Editor CodeMirror tải theo nhu cầu, Markdown và test trong tests/{import_txt,question_import}.rs. Giữ CRLF/BOM cho fixture bằng .gitattributes.
- cargo fmt, cargo clippy --locked --all-targets -- -D warnings và cargo test --locked đã chạy. Test PostgreSQL nhập 101 câu qua ba lô, kiểm tra replay, khóa trùng sai payload, rollback khi ghi lỗi, bảo toàn version và quyền Teacher. npm typecheck, lint, build đều chạy thành công, audit 0 lỗ hổng sau khi hợp nhất dependency KaTeX. Chromium đã chạy luồng nhập, gửi duyệt và sửa câu trên 360 px, kiểm tra bố cục editor và preview trên 1440 px.
- Khởi động theo README, đăng nhập Teacher, dùng các mục Ngân hàng câu hỏi, Nhập TXT và Chờ duyệt. Chỉnh giới hạn trong biến ATLAS_IMPORT_* nếu cần. Phase 3 phụ trách biên tập bản chờ duyệt và xuất bản.

## Phase 3 — Đạt cổng nghiệm thu

- Trang quản trị đề và phiên bản có cấu hình thời gian, phản hồi, mật khẩu, quản lý câu hỏi trong phiên bản và duyệt hoặc từ chối. Publish cập nhật trạng thái, short code và con trỏ trong cùng giao dịch. Trang chủ chỉ liệt kê đề mở; trang chi tiết vẫn truy cập khi đã đóng.
- Join nhận nonce 32 byte ở Idempotency-Key. Chữ ký HMAC phân miền theo mục đích, SHA-256 của credential lưu trong lượt thi, cookie HttpOnly theo ID. Receipt giữ hash nonce và payload, cho phép replay cùng request. APP_KEY cần giữ ổn định với các lượt đang hoạt động.
- File chính gồm src/actions/{exams,attempts,identity}.rs, src/http/handlers/{exams,attempts,home}.rs, src/routes/{web,health}.rs, migration create_join_receipts, pages/Admin/{Exams,ExamVersion,Review}.tsx, pages/Exam/{Details,Attempt}.tsx, Home.tsx và tests/publish_and_join.rs.
- PostgreSQL test qua chặn xuất bản thiếu giải thích, mật khẩu sai, giới hạn thời gian, cookie khác, đóng đề, replay và giữ short link qua phiên bản mới. Chromium xác nhận hộp thoại QR, danh sách công khai, join, refresh giữ phiên và quyền truy cập sau khi đóng. cargo clippy, typecheck, lint và build pass. Kiểm tra này chạy trên database smoke riêng.

## Phase 4 — Đạt cổng nghiệm thu

- Luồng làm bài có tải câu theo trang, đáp án radio, đồng hồ dựa trên deadline máy chủ, đánh dấu xem lại, autosave coalesce theo revision và IndexedDB dành cho dữ liệu chưa đồng bộ. Server khóa hàng attempt trước ghi, xác nhận hoặc nộp. Tick Laravel mỗi 5 giây chốt lô timeout với SKIP LOCKED. Các endpoint kiểm tra hạn ngay khi đọc hoặc ghi.
- Quản lý đáp án trong src/actions/{answers,attempts,results}.rs, handler attempts, app ticks, trang Exam/{Attempt,Result}.tsx và resources/js/features/exams/. Test trong tests/{exam_engine,schema_races}.rs.
- PostgreSQL xác nhận replay, revision cũ, hai chế độ phản hồi, điểm, tranh chấp ghi/nộp, deadline và cookie. Chromium xác nhận lưu ngoại tuyến, kết nối lại, refresh, phản hồi tức thì, khóa lựa chọn và nộp ra kết quả. Typecheck, Vite build, Clippy và cargo test pass.

## Phase 5 — Đạt cổng nghiệm thu

- Kết quả riêng tư có bộ lọc Tất cả, Đúng, Sai và Chưa trả lời. Teacher theo dõi theo phiên bản đề, xem số câu đã lưu, trạng thái, bảng xếp hạng và bài đã chốt. Polling giám sát 7 giây khi trang hiện, dừng gửi request khi ẩn tab. Sau 75 giây không cập nhật, UI hiển thị có thể mất kết nối.
- Thêm trang Admin/Results.tsx, mở rộng Exam/Result.tsx, src/actions/results.rs, handler results và test tests/results.rs. PostgreSQL test đã kiểm tra đồng hạng, phiên bản độc lập, trạng thái mất kết nối và truy cập kết quả của người khác. Chromium xác nhận bảng giám sát, xếp hạng, bộ lọc và không cuộn ngang trang ở 360 px.

## Phase 6 — Kiểm chứng vận hành cục bộ

- Thêm `infrastructure/nginx/atlas-quizz.conf`, cấu hình `ATLAS_TRUST_LOCAL_PROXY` và `ATLAS_LOCAL_METRICS`, middleware thống kê trong `src/telemetry.rs` và kịch bản `load-tests/exam.js`. Kịch bản kiểm tra join replay, save, confirm, submit hoặc hết giờ, điểm và số lượt chốt. `k6 inspect` nạp được cấu hình 100 người. Smoke k6 một người qua HTTPS cục bộ bằng binary release đạt 14/14 assertion, chốt một lượt, 0/9 lỗi HTTP, p50 14,58 ms, p95 40,30 ms và p99 47,55 ms.
- `pg_dump -Fc` trên database fixture tạo bản sao 71.305 byte với quyền `0600`. `pg_restore` vào database mới thành công. Đối chiếu số hàng giữa nguồn và bản phục hồi cho questions, exam_versions, question_options, exam_attempts, attempt_answers, join_receipts và view kết quả đều khớp với lần chạy.
- Smoke cục bộ dùng binary Linux từ thư mục deploy riêng, Nginx HTTPS với chứng chỉ thử được curl xác thực và PostgreSQL đã phục hồi. Kiểm tra readiness, session có Secure/HttpOnly/SameSite=Lax và metrics lượt thi. Role runtime thiếu quyền CREATE trong schema và TRUNCATE bảng lượt thi. Binary phục vụ ứng dụng với Node ngoài PATH.
- Smoke k6 hết giờ một người dùng đề một phút đã trả kết quả `expired` và giữ điểm khi thử lại nộp. Đạt 15/15 assertion, 0/10 lỗi HTTP và chốt một lượt sau 66 giây.
- Đã dựng staging HTTPS trên VPS Ubuntu 24.04 x86_64 với 4 vCPU và 7,7 GiB RAM. Nginx dùng chứng chỉ IP Let's Encrypt. Timer gia hạn hai lần mỗi ngày và `certbot renew --dry-run` đã qua. Binary chạy qua systemd, dùng một database PostgreSQL 17.12 fixture riêng và chặn admin, MCP, metrics ở proxy công khai.
- Đã thử deploy bản `f464031`, quay về binary `9da9967`, rồi triển khai lại `f464031`. Cả ba lần chuyển đều xác nhận `/readyz` qua HTTPS. Mỗi release có thư mục riêng và systemd chạy từ symlink `current`.
- GitHub-hosted runner chạy 100 VU đồng thời. Mỗi lượt mở đề, thử lại join, tải câu, lưu và xác nhận sáu trong mười câu, nộp và thử lại nộp. Mỗi lần chạy gửi 2.400 request và kiểm tra tính toàn vẹn độc lập trong PostgreSQL theo ID workflow.

| Bản triển khai | Vùng máy tải | Pool tối đa | p50 | p95 | p99 | Lỗi HTTP | Lượt chốt |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bản đầu | westcentralus | 8 | 215 ms | 752 ms | 3.930 ms | 0/2.400 | 100 |
| Bản đầu, chạy lại | us-east-1 | 8 | 287 ms | 1.300 ms | 4.550 ms | 0/2.400 | 100 |
| Tối ưu vào đề và nộp | us-west-2 | 8 | 232 ms | 647 ms | 1.700 ms | 0/2.400 | 100 |
| Tối ưu vào đề và nộp | eastus2 | 16 | 259 ms | 513 ms | 669 ms | 0/2.400 | 100 |
| Quota vào đề trong bộ nhớ | eastus2 | 16 | 260 ms | 852 ms | 1.350 ms | 0/2.400 | 100 |
| Quota vào đề trong bộ nhớ, chạy lại khi app đã phục vụ tải | westus2 | 16 | 195 ms | 1.220 ms | 2.010 ms | 0/2.400 | 100 |
| Gộp truy vấn ghi đáp án và cập nhật hoạt động | centralus | 16 | 225 ms | 520 ms | 613 ms | 0/2.400 | 100 |
| Rút gọn tải câu và bật quota cục bộ | us-west-2 | 16 | 231 ms | 1.030 ms | 1.620 ms | 0/2.400 | 100 |
| Rút gọn tải câu và giữ quota PostgreSQL | us-east-1 | 16 | 283 ms | 527 ms | 647 ms | 0/2.400 | 100 |
| API HTTPS cùng nguồn không ghi phiên web, quota PostgreSQL | us-east-1 | 16 | 275 ms | 562 ms | 4.510 ms | 0/2.400 | 100 |
| API HTTPS cùng nguồn không ghi phiên web, quota cục bộ | centralus | 16 | 214 ms | 323 ms | 345 ms | 0/2.400 | 100 |
| Gộp tạo lượt và receipt, quota cục bộ | us-west-2 | 16 | 224,14 ms | 293,65 ms | 327,44 ms | 0/2.400 | 100 |

- PostgreSQL xác nhận mỗi lần chạy được đối chiếu có 100 lượt duy nhất, 100 receipt, 600 đáp án xác nhận và 100 kết quả đúng. Nginx ghi riêng thời gian upstream theo đường dẫn. P95 vào đề giảm từ 4.961 ms xuống khoảng 430 ms sau khi bỏ vòng đọc và thử lại của bộ giới hạn. P95 lưu đáp án giảm từ 932 ms xuống 21 ms khi thử pool 16. Các vùng runner khác nhau nên dùng thời gian upstream để so sánh thay đổi trên VPS. [Lần chạy bản đầu](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48101974453) · [Lần chạy tối ưu](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48103240048)
- Thử nghiệm cache bộ nhớ của Laravel giảm p95 upstream của join xuống khoảng 120 ms. Độ trễ tổng thể của hai lần thử cao hơn cấu hình PostgreSQL 16 kết nối đo được trước đó. Giữ binary `9da9967` và pool 16 trên staging theo kết quả end-to-end tốt nhất. PostgreSQL có phiên chờ `WalSync` trong lúc lấy mẫu, cần đo riêng thời gian ghi để xác định nguyên nhân các đỉnh trễ ở save/confirm. [Lần chạy dùng quota trong bộ nhớ](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48104141253)
- Thêm histogram theo thao tác và thống kê k6 cho lượt đầu và retry. Với bản gộp ghi đáp án, p95 phía máy chủ là 21 ms cho save, 23 ms cho confirm và 17 ms cho submit. P95 từ máy tải tương ứng 233 ms, 235 ms và 230 ms. Tải câu và join vẫn là hai thao tác cao nhất với p95 từ máy tải 498 ms và 625 ms. Cửa sổ đo PostgreSQL ghi nhận 3.343 lần đồng bộ WAL và 10.099,55 ms cộng dồn. Số liệu WAL là tổng cấp cluster và không được xem như độ trễ của một request. [Lần chạy có phân tích theo thao tác](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48111786344)
- Bản tải câu mới kiểm tra lượt thi và đếm câu trong một truy vấn, rồi tải trang câu hỏi từ đúng phiên bản đã xác thực. Trong lần bật quota cục bộ, p95 phía máy chủ của join giảm đến 159 ms và tải câu còn 24 ms. Sau đợt vào đề, p95 save và confirm phía máy chủ lên 1.024 ms và 934 ms. Giai đoạn này có 2.767 lần sync WAL với 12.142,96 ms cộng dồn. Đối chiếu giữa các vùng máy tải cần dùng số đo phía máy chủ và ghi rõ cấu hình. [Lần thử quota cục bộ](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48112515904/attempts/1)
- Release `c94720b` dùng 16 kết nối tối đa và quota PostgreSQL. Với cấu hình này, p95 upstream là 258 ms tổng, 25 ms cho lưu, 24 ms cho xác nhận và 17 ms cho nộp. P95 end-to-end từ GitHub runner là 527 ms. Vào đề và tải câu chi phối phần đuôi độ trễ. Kết quả đối chiếu là 100 lượt duy nhất, 100 receipt, 600 câu đã lưu và xác nhận, cùng 100 kết quả đúng. [Bài tải release c94720b](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48112515904/attempts/2)
- Bản `b45526b` kiểm tra request trình duyệt HTTPS cùng nguồn trước khi bỏ ghi phiên web trên API thí sinh. Kiểm thử HTTP bao gồm sai nguồn, thiếu cookie lượt thi và client dùng CSRF dự phòng. Chromium qua HTTPS staging xác nhận page vẫn cấp phiên web, join vẫn cấp cookie lượt thi, và join, save, confirm, submit không gửi lại phiên web. Trong bài tải với quota PostgreSQL, bảng sessions ghi nhận 100 insert và một update. Cluster PostgreSQL ghi nhận 2.033 lần đồng bộ WAL so với 3.330 ở cấu hình trước cùng vùng runner. P95 upstream còn 12 ms cho lưu, 14 ms cho xác nhận và 9 ms cho nộp. Đợt join có p95 upstream 4.255 ms. [Lần chạy với quota PostgreSQL](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48144087501/attempts/1)
- Cùng binary, bật quota cục bộ trên VPS một tiến trình đưa p95 upstream của join xuống 136 ms, tải câu xuống 34 ms và toàn bộ request xuống 112 ms. P95 đầu cuối 323 ms, trong đó join lần đầu 346 ms. PostgreSQL ghi nhận 100 phiên web mới từ lần mở trang, 0 cập nhật phiên web và 1.823 lần đồng bộ WAL. Đã xác nhận 100 lượt, 100 receipt, 600 đáp án và 100 kết quả đúng. [Lần chạy với quota cục bộ](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48144087501/attempts/2)
- Staging chạy release `48d586c` với pool 16 và quota trong bộ nhớ của một tiến trình. Workload chuẩn 100 VU đạt p95 đầu cuối 293,65 ms so với ngưỡng 300 ms, 3.400/3.400 kiểm tra và 0 lỗi trong 2.400 request. PostgreSQL đối chiếu 100 lượt duy nhất, 100 receipt, 600 đáp án đã xác nhận và 100 kết quả đúng. P95 upstream tổng là 71 ms, join 101 ms và tải trang câu 5 ms. P95 riêng join lần đầu từ runner là 327,15 ms. Cửa sổ đo ghi nhận 100 phiên web mới, 0 cập nhật phiên web và 1.795 lần đồng bộ WAL. [Lần chạy đạt ngưỡng chuẩn](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48144876327)

### Tình huống riêng trên HTTPS staging

Workflow dùng cùng release `48d586c`, PostgreSQL pool 16 và quota của một tiến trình. Mỗi người thi xác nhận sáu trong mười câu. Máy phát tải GitHub-hosted chạy lần lượt từng tình huống. Ngưỡng p95 đầu cuối là 300 ms và tỷ lệ lỗi HTTP ngoài lỗi nghiệp vụ dự kiến dưới 1%. [Lần chạy trên GitHub Actions](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48188197624)

| Tình huống | Khu vực runner | Người thi | p50 | p95 | p99 | Lỗi HTTP | Lượt chốt |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Xác minh mật khẩu | westus2 | 2 | 182,31 ms | 190,28 ms | 264,06 ms | 0/48 | 2 |
| Nộp dồn | us-east-1 | 100 | 278,07 ms | **354,30 ms** | 366,86 ms | 0/2.400 | 100 |
| Hết giờ | us-west-2 | 10 | 227,96 ms | 242,54 ms | 290,64 ms | 0/260 | 10 |
| Kết nối lại và thử lưu | us-west-2 | 100 | 226,68 ms | **468,52 ms** | 639,67 ms | 0/2.600 | 100 |

- Đề có mật khẩu dùng hai lượt đồng thời theo giới hạn hai tác vụ Argon2id. P95 vào đề lần đầu là 267,77 ms, thử lại là 181,73 ms. PostgreSQL xác nhận hai lượt, hai receipt, 12 đáp án đã xác nhận và hai điểm 6/10.
- Trong đợt nộp dồn, cả 100 lượt bắt đầu gửi trong cửa sổ hai giây. PostgreSQL xác nhận 100 lượt duy nhất, 100 receipt, 600 đáp án và 100 điểm 6/10. Thời điểm chốt trong PostgreSQL nằm trong khoảng 58 ms. P95 nộp lần đầu từ runner là 366,86 ms. Nginx đo p95 upstream 82 ms cho toàn đợt và 92 ms cho đường dẫn nộp, gộp cả lần đầu và retry. Đợt này còn vượt ngưỡng đầu cuối.
- Đề một phút trả kết quả `expired` cho cả 10 lượt, từ chối ghi đáp án mới bằng HTTP 409 và giữ điểm khi thử nộp lại. Tất cả 360 assertion đạt. HTTP 409 được mong đợi riêng ở lần thử lưu sau hạn.
- Bài tải kết nối lại mô phỏng tạm ngưng sau lần lưu đầu rồi tải lại câu hỏi. Cả 100 lượt khôi phục đúng lựa chọn và revision, nhận 409 khi gửi lựa chọn xung đột và tiếp tục làm bài. Tất cả 3.700 assertion đạt. P95 upstream của lần chạy là 300 ms tại đường dẫn lưu và 341 ms khi xác nhận. P95 đầu cuối nộp lần đầu là 234,77 ms. Chromium qua `tests/browser_smoke.py` trên database fixture cục bộ cũng kiểm tra thao tác chọn đáp án khi thực sự chuyển trình duyệt sang ngoại tuyến, đồng bộ lúc có mạng và giữ lựa chọn khi tải lại.
- Đối chiếu độc lập theo ID workflow xác nhận 212 lượt duy nhất, 212 receipt và 1.272 đáp án lưu và xác nhận đúng revision. Cả 212 kết quả đều có điểm 6/10 và bốn câu bỏ trống.
- Chạy lại bài tải chuẩn với workflow mới từ `eastus` cho p50 238,60 ms, p95 310,03 ms và p99 661,99 ms, cùng 3.400/3.400 assertion đạt và 0 lỗi trong 2.400 request. PostgreSQL xác nhận đủ 100 lượt, 100 receipt và 600 đáp án đã xác nhận. So với p95 293,65 ms ở lần chạy trước, lần chạy lại vượt ngưỡng 300 ms trên cùng release với vùng máy tải khác. [Lần chạy lại bài tải chuẩn](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48188829567/attempts/1)

### Chi phí gửi lại đáp án và thời gian khởi động

- Đo lại trước khi sửa từ `us-west-2` trên release `48d586c`. Kịch bản kết nối lại 100 người đạt p95 đầu cuối 297,80 ms và p95 gửi lại đáp án 235,38 ms. Mẫu `pg_stat_activity` cách 100 ms ghi nhận phiên chờ `WalSync` và `WALWrite`, chủ yếu khi commit. Bộ đếm toàn cluster ghi tăng 1.219 lần đồng bộ WAL trong cửa sổ đo. PostgreSQL xác nhận đủ 100 lượt và 600 đáp án. [Mốc trước khi sửa](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48188197624/job/147949248092)
- Release `889e890` dùng truy vấn chỉ đọc để xác nhận yêu cầu PUT gửi lại cùng lựa chọn và revision của đúng lượt thi. Khi đến hạn mà lượt vẫn đang làm, đường ghi hiện có chốt lượt và trả 409. Yêu cầu ghi mới vẫn dùng transaction và kiểm tra revision. `cargo test --locked` đạt 19 kiểm thử sau khi dùng fixture giáo viên độc lập với giới hạn hai tác vụ Argon2id. `cargo clippy --locked --all-targets`, `cargo fmt --check`, build release và `npm run check` đều qua.
- Khi đổi release, thăm dò HTTPS từ VPS sau khi khởi động lại tiến trình ứng dụng. `/readyz` báo sẵn sàng sau 755,67 ms, thời gian đến byte đầu của trang đề đầu tiên là 67,06 ms và trung vị của 12 lần mở tiếp theo là 47,66 ms. PostgreSQL vẫn chạy trong phép đo khởi động tiến trình này.
- Lần đầu trên release mới từ `us-west-2`, p95 gửi lại đáp án giảm còn 227,73 ms và tổng p95 tăng lên 610,74 ms. P95 vào đề lần đầu là 718,41 ms. Nginx ghi p95 upstream tổng 398 ms và PostgreSQL có các mẫu chờ `WALWrite` khi vào tải. Đợt này có 1.205 lần đồng bộ WAL trong cửa sổ đo, đủ 100 lượt và 600 đáp án, 0 lỗi ngoài dự kiến trên 2.600 request. Hai cửa sổ đo riêng ghi nhận mức chờ lưu trữ khác nhau. [Lần chạy đầu trên release mới](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48188197624/job/147951113559)
- Một lượt đo kết nối lại khác trên cùng release và vùng `us-west-2` đạt p95 227,07 ms và p95 gửi lại 216,51 ms. Năm lô nhập thử trùng với lúc có 100 lượt thi. PostgreSQL xác nhận đủ 100 lượt, 100 receipt và 600 đáp án. [Lần chạy kết nối lại có nhập thử](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48188197624/job/147951595581)
- Bài kết nối lại cô lập khi tiến trình đã chạy ổn định từ `southcentralus` đạt p50 211,45 ms, p95 230,83 ms, p99 254,32 ms và p95 gửi lại 211,75 ms. Nginx đo p95 upstream 23 ms tổng, 12 ms ở đường dẫn lưu và 14 ms ở xác nhận. Đủ 100 lượt, 600 đáp án và 0 lỗi ngoài dự kiến trên 2.600 request. Cluster ghi nhận 1.328 lần đồng bộ WAL. Số lần đồng bộ trên toàn cluster thay đổi giữa các lần chạy, nên mức giảm WAL tổng vẫn chưa được xác nhận. [Bài kết nối lại cô lập khi đã khởi động](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48188197624/job/147952371235)

### Nhập lô đồng thời với bài thi

- Giáo viên nhập tám lô, mỗi lô 25 câu, qua API quản trị của staging trên VPS. Khi chạy riêng, trung vị mỗi lô là 93,9 ms và p95/p99 theo hạng là 124,43 ms. Khi nhập đồng thời, trung vị là 84,4 ms và p95/p99 là 126,70 ms. PostgreSQL xác nhận mỗi bản nháp có 200 câu, tám receipt và 200 câu được chấp nhận. Cả tám lô đồng thời được xử lý khi có 100 lượt thi hoạt động.
- Máy phát tải thí sinh chạy trên GitHub-hosted runner `us-east-1` qua HTTPS. Bài thi đồng thời với nhập đạt p50 271,87 ms, p95 285,95 ms, p99 305,61 ms và 0 lỗi trong 2.400 request. PostgreSQL đối chiếu đủ 100 lượt duy nhất, 600 đáp án và 100 kết quả đúng. [Bài thi đồng thời với nhập lô](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48188829567/job/147952016798)
- Bài nộp dồn trên release mới từ `centralus` đạt p50 218,83 ms, p95 248,98 ms và p99 435,19 ms khi gộp các request. Riêng lần nộp đầu có p95 đầu cuối 443,35 ms. Nginx đo p95 upstream 233 ms ở lần nộp đầu và 21 ms khi thử lại. Cả 100 lượt bắt đầu nộp trong cửa sổ hai giây. PostgreSQL xác nhận 100 lượt, 600 đáp án và thời điểm chốt nằm trong khoảng 203 ms. Có 0 lỗi trong 2.400 request. [Bài nộp dồn trên release mới](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48188197624/job/147952747559)
- Phase 6 còn xác nhận độ ổn định qua nhiều lần chạy, giảm độ trễ riêng của lần nộp đầu khi nộp dồn và kiểm chứng khôi phục từ bản sao ngoài VPS. Cấu hình staging vẫn giữ đồng bộ ghi của PostgreSQL và ngưỡng p95 300 ms.

### Thử gom đồng bộ WAL khi nộp dồn

Giữ release `889e890`, pool 16 và kịch bản 100 lượt. Một truy vấn đọc điểm của đề 10 câu thực thi trong 0,725 ms với các trang dữ liệu đã có trong bộ nhớ. Khi nộp dồn, các phiên PostgreSQL chờ `WALWrite` và `WalSync` trong lệnh cập nhật trạng thái. `pg_test_fsync` đo `fdatasync` khoảng 3,0 ms mỗi lần ghi 8 KiB trên cùng ổ lưu trữ. Thử `commit_delay=1500` µs cho riêng tài khoản ứng dụng trong database staging theo điểm khởi đầu của PostgreSQL. Cả ba lần chạy giữ `fsync=on`, `synchronous_commit=on` và `commit_siblings=5`. [Tài liệu WAL PostgreSQL 17](https://www.postgresql.org/docs/17/wal-configuration.html)

| Cấu hình | Vùng runner | P50/P95/P99 nộp lần đầu từ runner | P95 nộp lần đầu tại máy chủ | P95 toàn đợt | Số lần sync WAL |
| --- | --- | ---: | ---: | ---: | ---: |
| Mặc định | eastus | 306,19 / 314,11 / 319,54 ms | 82 ms | 271,97 ms | 705 |
| Chờ 1.500 µs | us-west-2 | 305,20 / 322,41 / 322,98 ms | 100 ms | 295,03 ms | 581 |
| Trở về mặc định | eastus | 325,06 / 342,64 / 344,30 ms | 108 ms | 318,67 ms | 909 |

Mỗi lần chạy đạt 3.500 kiểm tra và có 0 lỗi trên 2.400 request. PostgreSQL đối chiếu đủ 100 lượt, 100 receipt, 600 đáp án đã xác nhận và 100 điểm 6/10 mỗi lần. Bộ đếm WAL thuộc toàn cluster, còn P95 từ runner chịu ảnh hưởng của vùng máy tải. Kết quả thử nằm trong khoảng dao động của hai mốc mặc định. Đã trả staging về `commit_delay=0` và xác nhận `/readyz` qua HTTPS. [Mặc định](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48188197624/job/147955255900) · [Thử cấu hình](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48188197624/job/147955704048) · [Sau khi khôi phục](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48188197624/job/147956199299)

### Tên miền staging

- Chuyển địa chỉ chính của Atlas Quizz sang `https://quizz.atlasplatform12.tech`. DNS Name.com trỏ tên miền về VPS. Nginx dùng chứng chỉ Let's Encrypt riêng cho tên miền và chuyển hướng HTTP cùng liên kết qua IP cũ sang HTTPS, giữ nguyên đường dẫn. GitHub Actions dùng địa chỉ staging mới.
- Timer `atlas-quizz-certbot.timer` gia hạn cả chứng chỉ tên miền và chứng chỉ IP. Kiểm tra mô phỏng gia hạn chứng chỉ tên miền bằng `certbot renew --dry-run` đã qua.
- Nginx phục vụ các asset Vite có tên chứa mã băm trong `/build/assets/` với cache trình duyệt dài hạn. Kiểm tra qua HTTPS xác nhận trang chủ, asset và `/readyz` trả 200. Smoke k6 một người trên đề mẫu đạt 34/34 kiểm tra và 0 lỗi trên 24 request. PostgreSQL ghi nhận một lượt chốt, một receipt, sáu đáp án xác nhận và điểm 6/10.

### Quản trị giáo viên qua HTTPS

- Release `b61602f` mở trang đăng nhập quản trị trên tên miền staging. Nginx tiếp tục chặn `/mcp` và `/metrics`. Kiểm tra ngay trên HTTPS xác nhận khách được chuyển đến trang đăng nhập (`302`), API quản trị từ chối khách (`401`) và POST đăng nhập từ website khác bị từ chối (`419`). `/readyz` trả `200`.
- Lệnh `atlas:teacher-password` dùng role PostgreSQL vận hành để cập nhật mật khẩu Argon2id của tài khoản hiện có và thu hồi phiên cũ. Test xác nhận mật khẩu cũ bị từ chối, phiên cũ mất quyền truy cập cả web lẫn API và mật khẩu mới đăng nhập được. Mật khẩu staging được giữ nguyên khi triển khai. Người vận hành đặt lại qua terminal theo [README](../README.md#tài-khoản-giáo-viên-trên-staging).
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (20 test), `cargo build --locked --release`, `npm run types:check`, `npm run check` và `npm run build` đều qua. Chromium trên PostgreSQL fixture chạy từ nhập TXT đến công bố, đồng bộ ngoại tuyến và chấm điểm. Chromium trên tên miền staging kiểm tra nút **Quản trị**, đăng nhập, cookie an toàn, nhập đề, hàng chờ duyệt, kết quả, API và đăng xuất. MCP Python SDK chạy lại thành công trên loopback.

### Kiểm tra tải sau khi mở quản trị

- Bài tải chuẩn 100 người từ `eastus2` trên release `b61602f` đạt 3.400/3.400 kiểm tra và 0 lỗi trên 2.400 request. PostgreSQL đối chiếu 100 lượt duy nhất, 100 receipt, 600 đáp án đã xác nhận và 100 kết quả đúng. P50, p95, p99 đầu cuối lần lượt là 241,44 ms, 342,77 ms và 375,95 ms. P95 Nginx upstream là 104 ms tổng, 220 ms ở trang đề, 114 ms với join và replay, 20 ms với nộp bài. Kết quả vượt ngưỡng p95 300 ms. [Lần chạy chuẩn](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48188829567/attempts/3)
- Release `6148e12` bỏ qua ghi phiên PostgreSQL khi mở trang đề qua HTTPS với Fetch Metadata. HTTP và client thiếu header tiếp tục nhận phiên và token CSRF Laravel. Kiểm tra trên staging xác nhận cả hai nhánh, trang đề vẫn trả `private, no-store`. `cargo fmt --check`, `cargo clippy`, 20 test Rust, release build, Chromium trên database fixture và `k6 inspect` đều qua.
- Bài tải chuẩn sau tối ưu chạy từ `westus` với p50 184,51 ms, p95 244,75 ms, p99 332 ms và 0 lỗi trên 2.400 request. P95 upstream trang đề là 67 ms, p95 upstream tổng là 66 ms. Đạt 3.400/3.400 kiểm tra, đủ 100 lượt, 100 receipt, 600 đáp án đã xác nhận và 100 kết quả đúng. Hai lần chạy dùng vùng máy tải khác nhau. [Kết quả sau tối ưu](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48277190221)

Các tình huống riêng trên cùng release `6148e12` đều đạt ngưỡng p95 300 ms. GitHub-hosted runner phát tải qua HTTPS. [Kết quả các tình huống tải](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48277399758)

| Tình huống | Vùng máy tải | Người thi | P50 | P95 | P99 | Lỗi HTTP |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Đề có mật khẩu | us-west-2 | 2 | 225,99 ms | 239,25 ms | 320,31 ms | 0/48 |
| Nộp dồn | westus2 | 100 | 178,02 ms | 211,14 ms | 254,50 ms | 0/2.400 |
| Hết giờ | westcentralus | 10 | 201 ms | 210,99 ms | 220 ms | 0/260 |
| Kết nối lại | us-west-2 | 100 | 224,94 ms | 238,96 ms | 251,74 ms | 0/2.600 |

- PostgreSQL xác nhận đủ 212 lượt duy nhất, 212 receipt, 1.272 đáp án xác nhận và 212 kết quả đúng. Kịch bản nộp dồn có p95 lần nộp đầu 257,85 ms. Kịch bản kết nối lại khôi phục đủ 100 lựa chọn đã lưu, có p95 gửi lại đáp án 229,76 ms. Mười lượt có hạn được chốt ở trạng thái `expired`. Mốc tải đạt trên release này và vùng máy tải trong bảng.

### Sao lưu tự động và diễn tập phục hồi

- Cài script `infrastructure/postgres/backup.sh` và timer `atlas-quizz-staging-backup.timer` trên VPS. Lịch hằng ngày trong khoảng 20:00–20:15 UTC. Snapshot xuất hiện sau khi `pg_dump`, kiểm TOC và ghi checksum hoàn tất. Kiểm thử bằng tên database không tồn tại trả lỗi và thư mục đích không có snapshot. [Tài liệu pg_dump](https://www.postgresql.org/docs/17/app-pgdump.html)
- Lần chạy systemd đầu tiên tạo dump 724.514 byte với quyền `0600`. `sha256sum --check` thành công. Dùng một container PostgreSQL 17.12 cô lập mạng để khôi phục trong database mới. Nội dung của các bảng đề, phiên bản, câu hỏi, lựa chọn, lượt thi, đáp án, receipt và view điểm có cùng SHA-256 với nguồn. Giữ đủ 630 câu hỏi, 2.432 lượt thi, 14.555 đáp án và 2.426 kết quả. Thời gian khởi động container và khôi phục là 6,8 giây. [Tài liệu pg_restore](https://www.postgresql.org/docs/17/app-pgrestore.html)
- Timer đang bật và ghi vào `/var/backups/atlas-quizz-staging` trên VPS. Bản dump staging mới được đóng gói cùng khóa ứng dụng, kiểm checksum, mã hóa bằng age và đẩy lên nhánh `backups/staging`. Runner GitHub tải bản sao mã hóa, xác minh checksum trong và ngoài, rồi phục hồi thành công trên PostgreSQL 17.12 cô lập mạng. [Bản sao trên GitHub](https://github.com/Anpham120/Atlas-Quizz/tree/backups/staging) · [Lần phục hồi ngoài VPS](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48298307594)
- Ngày 09/12/2026 gỡ timer sao lưu hằng ngày, script đẩy bản sao mã hóa, nhánh `backups/staging` và secret khóa giải mã. Dự án chỉ chạy khi cần và không lưu đề dài hạn. 

### Quy trình triển khai theo đợt trên một VPS

- Thêm lệnh `./atlas` và playbook `infrastructure/ansible/`. Ansible triển khai gói binary và asset Linux, khởi động Docker Compose, chạy migration với quyền riêng và kiểm tra `/readyz`. Kết nối ứng dụng dùng role PostgreSQL giới hạn quyền. Dùng một tệp sao lưu chứa dump, khóa ứng dụng và checksum để phục hồi sau khi xóa tài nguyên của instance.
- Kiểm thử trên Ubuntu 24.04 với Ansible Core 2.20.12 và Docker Compose 5.8.0, bằng một instance riêng của VPS. Chromium kiểm tra tạo tài khoản, nhập và công bố đề, đồng bộ ngoại tuyến, nộp bài và tra cứu kết quả. `cleanup` giải phóng cổng và xóa container, network, volume cùng bản release đã bung. Khi cố ý làm sao lưu thất bại, ứng dụng khởi động lại và hash dữ liệu giữ nguyên.
- Tệp sao lưu hỏng bị từ chối trước khi dựng instance. Sau khi phục hồi từ tệp `tar.gz` hợp lệ và khởi động lại, hash của tài khoản, câu hỏi, phiên bản đề, lượt thi, đáp án, kết quả và khóa ứng dụng đều trùng nguồn. Role ứng dụng bị PostgreSQL từ chối quyền đổi mật khẩu quản trị, `TRUNCATE` lượt thi và `CREATE` trong schema. Xem [cách vận hành](../README.md#triển-khai-theo-đợt-bằng-ansible).
- `./atlas package` build thành công gói release khoảng 17 MiB. `./atlas deploy` dùng gói mặc định này để chạy instance mới. `readyz` và trang đăng nhập hoạt động qua header proxy HTTPS. Lệnh phục hồi bị từ chối khi instance đích đang chạy. Hai instance thử đã được dọn và cổng được giải phóng.

### Provisioning VPS mới qua SSH

- Thêm inventory mẫu và `./atlas --inventory ... deploy`. Máy điều khiển chạy Ansible, chuyển gói binary và asset sang VPS, chuẩn bị Python nếu thiếu, cài Docker Engine và Compose v2 rồi khởi động ứng dụng. Mặc định truy cập qua SSH tunnel. Dữ liệu cấu hình trên VPS nằm dưới `/opt/atlas-quizz-managed`.
- Kiểm thử trên máy ảo Ubuntu 24.04.5 mới, xác nhận Docker chưa được cài trước lần chạy đầu. Ansible cài Docker 29.1.3 và Compose v2 2.40.3, khởi động Docker, lấy các image và trả `readyz` thành công. Qua SSH tunnel, Chromium đăng nhập bằng tài khoản tạo qua inventory, nhập và công bố đề, làm bài, đồng bộ ngoại tuyến và xem kết quả.
- Bản sao lưu được xác minh khi truyền về `backups/` trên máy điều khiển trước khi xóa volume trên VPS. Kiểm thử từ chối thư mục nhận có quyền quá rộng xác nhận ứng dụng được chạy lại và dữ liệu giữ nguyên. Sau khi xóa instance và chạy `restore` qua SSH, hash của tài khoản, đề thi, lượt làm, đáp án, kết quả và khóa ứng dụng trùng bản gốc. Lệnh triển khai tại chỗ cũng được chạy lại với gói release. [Hướng dẫn inventory](../README.md#triển-khai-từ-máy-cá-nhân)

### Runbook chạy trực tiếp từ bản clone trên máy cá nhân

- Thêm `infrastructure/ansible/runbook.yml` làm điểm chạy trực tiếp bằng `ansible-playbook`. Từ bản clone thử thiếu gói release, runbook chỉ chuyển các tệp build được theo dõi trong Git rồi chạy Node.js 24.23.0 và Rust 1.99.0 trong container trên VPS thử nghiệm. PostgreSQL khởi động, migration thành công, `/readyz`, trang đăng nhập và JavaScript Vite trả HTTP 200.
- Chạy lần hai cùng commit dùng lại release và giữ cùng container ứng dụng. Với gói release đã có trên máy điều khiển, cùng runbook đã triển khai, chuyển bản sao về repo, phục hồi từ đường dẫn tương đối `backups/...` và dọn cổng cùng volume. Điểm chạy mới mặc định triển khai. Chọn các thao tác khác bằng `-e atlas_action=...`. [Hướng dẫn trên máy cá nhân](../README.md#triển-khai-từ-máy-cá-nhân)

### Image Atlas Quizz trên GHCR

- GitHub Actions đã build và xuất bản image Linux amd64 tại `ghcr.io/anpham120/atlas-quizz@sha256:8b960f9d2df5004b26199de74ccccbfe8822b239a8b1213be9f463c618ad427b`. Runner khác tải image theo tag nguồn, đối chiếu digest và khởi chạy ứng dụng. Build từ gói Git cấp quyền đọc giao diện và asset cho người dùng runtime. [Lần xuất bản và kiểm chứng](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48293579369)
- Ansible ưu tiên kéo và thử image registry. Khi cần, runbook build image từ gói Git với builder tạm. Cấu hình đang vận hành được chọn bằng một symlink thay thế nguyên tử, phục vụ rollback nếu candidate chưa sẵn sàng. `cleanup` đối chiếu ID của container với image tải lại từ registry trước khi dừng ứng dụng. Bản sao cuối chứa digest để phục hồi đúng image. [Hướng dẫn sử dụng GHCR](../README.md#image-trên-ghcr)
- GitHub Actions chạy `./atlas deploy` với quyền đọc GHCR trên runner kiểm thử. Cấu hình Compose dùng digest đã tải. `/readyz`, trang đăng nhập và một tệp JavaScript từ trang trả HTTP 200. `cleanup` tải lại image trước khi sao lưu và giải phóng cổng ứng dụng. [Lần kiểm chứng luồng GHCR và cleanup](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48293841450)
- Với registry và dữ liệu thử, Ansible build từ Git khi image đã tải thiếu ứng dụng và thay image không khởi động được bằng bản build cùng mã nguồn. Chromium xác nhận nhập, công bố đề, làm bài, đồng bộ ngoại tuyến và chấm điểm. `cleanup` bị chặn nếu image chưa xuất bản hoặc registry mất kết nối. Sau `publish` và `cleanup`, `restore` kéo đúng digest trong bản sao. Hash của tài khoản, đề, lượt thi, đáp án, kết quả và khóa ứng dụng trùng trước khi dọn.

## Phase 8 — Triển khai dùng xong là xóa

- Gộp CI thành một pipeline chạy trên mọi nhánh: test frontend, Rust và smoke, build image `src-<mã nguồn>` lên GHCR, triển khai bằng `./atlas deploy`, triển khai lại, thu hồi và xác nhận không còn container, volume, network hay image. Chỉ sau đó image mới được gắn `branch-<tên nhánh>`, và thêm `latest` khi ở `main`. Lần chạy đầu trên nhánh `feat/ephemeral-deploy` đạt toàn bộ các bước. [Lần chạy CI](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48318983116)
- Runbook thử `latest`, rồi image CI của mã nguồn đang checkout, rồi bản build dự phòng đã đẩy trước đó. Khi tất cả đều lỗi, runbook build từ mã nguồn trên máy chủ và đẩy lên `src-<mã nguồn>-<kiến trúc>` nếu có token. Lần thử lỗi trên máy mới bị xóa sạch trước khi sang phương án tiếp theo. Quyền database được đọc từ `database/grants.sql` đóng sẵn trong image, nên luôn khớp với migration của image đó.
- Bỏ các lệnh `backup`, `restore`, `publish` và gói binary dự phòng. `cleanup` thu hồi theo nhãn Compose, nên vẫn dọn được khi thư mục cấu hình đã mất.
- Trên VPS staging, với registry không có image nào, runbook build từ mã nguồn trong 490 giây (đã gồm một lần mirror Ubuntu lỗi tạm thời được thử lại), tạo tài khoản giáo viên và đăng nhập được. Triển khai lại mất 38 giây. Thu hồi mất 12 giây. Ở chế độ máy chủ từ xa với `become`, runbook kéo image CI trong 71 giây, thu hồi trong 15 giây và xóa `/opt/atlas-quizz-managed`. Chạy thu hồi lần hai vẫn thành công. Cấu hình Caddy được kiểm tra bằng `docker compose config`. Chứng chỉ thật cần một tên miền trỏ về máy chủ mới.

## Phase 7 — Atlas Connect qua HTTPS staging

- Thêm adapter rmcp 3.12.1 trong `src/integrations/mcp/`, dịch vụ credential `src/actions/connections.rs`, migration `create_mcp_credentials`, handler quản trị, trang `Admin/Connect.tsx` và `tests/mcp_smoke.py`. Bảy tool phục vụ schema, parser, draft, batch, kiểm tra và hàng chờ duyệt. Credential có phạm vi, ngày hết hạn, quota và thu hồi. Tool dùng chung parser và dịch vụ draft với web.
- Smoke ban đầu bằng Python MCP SDK 1.26.0 xác minh các tool và quyền truy cập trên loopback. Sau đó cùng SDK hoàn tất luồng OAuth Authorization Code và PKCE S256 qua HTTPS staging với Keycloak 26.8.0. Bài kiểm tra xác minh metadata, audience, discovery, đọc schema, tạo nháp, nhập lô idempotent, gửi duyệt, cách ly quyền và thu hồi ngay. Tính năng Resource Indicators của Keycloak ở trạng thái thử nghiệm.
- Bài tải hỗn hợp chạy trên staging cô lập với database fixture. k6 mô phỏng 100 người thi qua TLS từ cùng VPS, đạt 3.400/3.400 kiểm tra và 0 lỗi trên 2.400 request. P95 là 156,16 ms. MCP hoàn tất 8 lô, mỗi lô 25 câu, khi có từ 90 đến 100 lượt đang làm. PostgreSQL đối chiếu đủ 100 lượt nộp, 600 đáp án đã xác nhận, 100 kết quả 10/10, 8 receipt và 200 câu trong nháp.

## Kiểm tra tổng hợp

- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` và `cargo test --locked` chạy thành công. Sau khi thêm OAuth, bộ test có 21 test Rust và đều qua trên PostgreSQL 17.12 tạm. Test mới kiểm tra `429` và `Retry-After` ở request vào đề vượt quota.
- `npm ci`, `npm run types:check`, `npm run check` và `npm run build` chạy thành công. Formatter frontend bỏ qua `infrastructure/ansible/` để giữ thụt lề 2 dấu cách của Ansible. `npm audit --audit-level=low` báo 0 mục. `.env` và `.env.testing` bị bỏ qua bởi Git. Master Prompt giữ nguyên checksum đã ghi ở Phase 1.
- Cargo Audit 0.23.0 kiểm tra 431 crate trong `Cargo.lock` với RustSec advisory DB mới tải và báo 0 mục sau khi tắt feature `chrono` dư của rmcp. Lần chạy cuối bỏ kiểm tra yanked vì crates.io index của Cargo Audit không cập nhật được. Cảnh báo bảo trì ban đầu nằm ở [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543).
- `tests/browser_smoke.py` và `tests/mcp_smoke.py` chạy lại thành công trên bản release sau khi thêm OAuth. Smoke Chromium chạy qua Playwright, từ nhập TXT, công bố QR, thử truy cập ngoài phiên, đồng bộ ngoại tuyến, chấm điểm đến màn hình kết quả và xếp hạng. Workflow CI khai báo build release, smoke Chromium/MCP và đóng gói artifact. Hosted GitHub Actions đã xác nhận baseline, workflow mới đang chờ lần chạy đầu trên GitHub.
