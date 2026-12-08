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
- Chạy lại bài tải chuẩn với workflow mới từ `eastus` cho p50 238,60 ms, p95 310,03 ms và p99 661,99 ms, cùng 3.400/3.400 assertion đạt và 0 lỗi trong 2.400 request. PostgreSQL xác nhận đủ 100 lượt, 100 receipt và 600 đáp án đã xác nhận. So với p95 293,65 ms ở lần chạy trước, lần chạy lại vượt ngưỡng 300 ms trên cùng release với vùng máy tải khác. Phase 6 còn độ ổn định p95, phép đo khởi động lạnh và nhập lô đồng thời, cùng kiểm chứng bản sao lưu ngoài VPS. [Lần chạy lại bài tải chuẩn](https://github.com/Anpham120/Atlas-Quizz/actions/runs/48188829567)

## Phase 7 — Atlas Connect thử nghiệm cục bộ

- Thêm adapter rmcp 3.12.1 trong `src/integrations/mcp/`, dịch vụ credential `src/actions/connections.rs`, migration `create_mcp_credentials`, handler quản trị, trang `Admin/Connect.tsx` và `tests/mcp_smoke.py`. Bảy tool phục vụ schema, parser, draft, batch, kiểm tra và hàng chờ duyệt. Credential có phạm vi, ngày hết hạn, quota và thu hồi. Tool dùng chung parser và dịch vụ draft với web.
- Smoke bằng Python MCP SDK chính thức 1.26.0 xác minh discovery, schema, parse TXT, tạo draft, replay lô, gửi duyệt, quyền chỉ đọc, cách ly connection và thu hồi. Môi trường đã kiểm thử dùng loopback và database fixture. Cổng còn lại cần issuer OAuth 2.1 được kiểm chứng, HTTPS staging, client từ xa và tải hỗn hợp giữa người thi với import. Cách bật chế độ thử và chạy smoke nằm trong README.

## Kiểm tra tổng hợp

- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` và `cargo test --locked` chạy thành công. Bộ test có 18 test Rust, trong đó 15 test dùng PostgreSQL 17.12 thật và 3 test dùng fixture/parser. Test mới kiểm tra `429` và `Retry-After` ở request vào đề vượt quota.
- `npm ci`, `npm run types:check`, `npm run check` và `npm run build` chạy thành công. `npm audit --audit-level=low` báo 0 mục. `.env` và `.env.testing` bị bỏ qua bởi Git. Master Prompt giữ nguyên checksum đã ghi ở Phase 1.
- Cargo Audit 0.23.0 kiểm tra 431 crate trong `Cargo.lock` với RustSec advisory DB mới tải và báo 0 mục sau khi tắt feature `chrono` dư của rmcp. Lần chạy cuối bỏ kiểm tra yanked vì crates.io index của Cargo Audit không cập nhật được. Cảnh báo bảo trì ban đầu nằm ở [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543).
- `tests/browser_smoke.py` chạy thành công trên Chromium qua Playwright, từ nhập TXT, công bố QR, thử truy cập ngoài phiên, đồng bộ ngoại tuyến, chấm điểm đến màn hình kết quả và xếp hạng. Workflow CI khai báo build release, smoke Chromium/MCP và đóng gói artifact. Hosted GitHub Actions đã xác nhận baseline, workflow mới đang chờ lần chạy đầu trên GitHub.
