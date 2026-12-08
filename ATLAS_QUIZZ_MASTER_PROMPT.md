# ATLAS QUIZZ — MASTER PROMPT v1.0

> Đặc tả sản phẩm, kiến trúc, UI/UX, cơ sở dữ liệu và hướng dẫn thực thi dành cho AI coding agent.
> Ngày chốt: 07/12/2026. Đọc toàn bộ file (bao gồm Phụ lục A) trước khi sửa code.

## 0. Vai trò và cách làm việc của AI coding agent

Bạn là Senior Full-stack Rust Engineer, Software Architect và DevOps Engineer. Hãy khởi tạo và phát triển **Atlas Quizz**, một ứng dụng thi trắc nghiệm nội bộ, không quảng cáo, có hiệu năng cao và hỗ trợ AI bên ngoài tạo đề qua MCP.

File này là nguồn yêu cầu thống nhất. Những quyết định mới hơn trong file được ưu tiên hơn các ý tưởng cũ. Không tự ý mở rộng phạm vi hoặc đổi stack chỉ vì một thư viện quen thuộc hơn.

**Cách thực hiện:**

1. Kiểm tra thư mục hiện tại, Git, hệ điều hành, toolchain, Laravel CLI, Node/npm, PostgreSQL và khả năng chạy các công cụ. Không ghi đè dự án hoặc cấu hình đã tồn tại. Nếu repository trống, khởi tạo bằng skeleton Laravel Rust chính thức.
2. Đọc tài liệu chính thức và hướng dẫn agent đi kèm skeleton (AGENTS.md, skills nếu có). Xác minh API thực tế của đúng phiên bản; không dùng API Laravel PHP cho Rust, không bịa crate, macro hoặc lệnh CLI.
3. Tạo `docs/IMPLEMENTATION_PLAN.md`, `docs/ARCHITECTURE.md` và `docs/PROGRESS.md` với checklist, quyết định, giả định và rủi ro. Thực hiện từng milestone, bắt đầu từ Phase 0 và Phase 1. Sau khi một phase chạy được và có test, mới tiếp tục phase kế tiếp; không chỉ tạo UI giả hoặc kế hoạch rồi tuyên bố hoàn thành.
4. Nếu được yêu cầu khởi tạo dự án, hãy triển khai skeleton và lát cắt hoạt động nhỏ nhất có thể ngay trong repository, không chỉ trả lời bằng hướng dẫn. Nếu môi trường thiếu dependency, ghi rõ lệnh cần chạy và phần nào chưa kiểm chứng. Không thay đổi công nghệ hoặc tạo tài nguyên cloud có chi phí khi chưa được chủ dự án đồng ý.
5. Sử dụng dữ liệu demo rõ ràng, không tạo mật khẩu mặc định production, không commit bí mật, không sửa/xóa dữ liệu đang có. Không chạy migration phá hủy dữ liệu ngoài database test. Không triển khai lên production hay chạy load test ngoài môi trường được phép.
6. Kết thúc mỗi phase bằng danh sách file thay đổi, test/lệnh đã chạy và kết quả thực tế, lỗi còn tồn tại, hướng dẫn chạy local. Không báo pass nếu chưa chạy test. Nếu phải dừng, cập nhật tài liệu tiến độ để agent khác tiếp tục.

---

## 1. Product vision và phạm vi

**Tên:** Atlas Quizz  
**Tagline:** Learn. Practice. Repeat.  
**Mục tiêu:** Tạo đề nhanh bằng AI mà người dùng đã có; một giáo viên kiểm duyệt; mọi người truy cập đề nội bộ và làm bài không cần tài khoản; không quảng cáo; ưu tiên trải nghiệm và ổn định hơn số lượng tính năng.

**Mục tiêu tải:** 100 người làm bài đồng thời. Ưu tiên hạ tầng miễn phí và VPS hiện có, nhưng không đánh đổi tính toàn vẹn dữ liệu. Không cam kết chi phí 0 hoặc hiệu năng cho đến khi kiểm thử thực tế.

### Phạm vi MVP bắt buộc

- Một tài khoản Teacher/Admin duy nhất, không có đăng ký công khai, không có tài khoản học sinh.
- Câu hỏi single-choice: đúng 4 lựa chọn A–D, chính xác một đáp án đúng; nội dung và giải thích hỗ trợ Markdown. Có thể lưu nháp thiếu giải thích nhưng phải bổ sung trước khi xuất bản đề có phản hồi tức thì.
- Tạo thủ công, dán văn bản hoặc upload TXT; dấu `*` trước lựa chọn đúng; preview và báo lỗi theo dòng.
- Ngân hàng câu hỏi chung, tìm kiếm, phân trang, sửa bằng phiên bản mới, lưu trữ (archive), tái sử dụng; không đặt hạn mức số câu hỏi theo nghiệp vụ.
- Hàng đợi duyệt đề: AI/TXT/manual tạo nháp; chỉ giáo viên được chỉnh sửa, duyệt/từ chối và xuất bản.
- Đề xuất bản hiển thị tại trang chủ và có short link riêng; sao chép link, tạo QR, mở thử link.
- Người thi nhập tên bắt buộc; chỉ nhập mật khẩu nếu đề được đặt mật khẩu. Không đăng nhập, email, Google OAuth hoặc hồ sơ cá nhân cho thí sinh.
- Thời gian làm bài cấu hình theo từng lượt: `0` = không giới hạn; lớn hơn 0 = số phút; máy chủ quyết định thời gian bắt đầu và hạn cuối.
- Làm bài, autosave, khôi phục phiên, điều hướng, đánh dấu xem lại, xác nhận đáp án, nộp bài; mặc định phản hồi đúng/sai, đáp án đúng và giải thích ngay sau khi xác nhận. Có chế độ thi chỉ công bố sau nộp.
- Giáo viên theo dõi ai đang làm/đã nộp/có thể mất kết nối; kết quả từng lượt, bảng xếp hạng theo phiên bản đề và lọc đúng/sai/tất cả/chưa trả lời.
- Kiểm thử tự động, bảo mật cơ bản, backup/restore, kiểm thử tải.

### Mở rộng sau khi core ổn định (P1)

- Atlas Connect: MCP cho Claude Code, Codex, Antigravity và Grok/client tương thích MCP. Đây là tính năng chiến lược cần có ở bản hoàn thiện v1, nhưng không được chặn việc xây dựng và kiểm thử Exam Engine trước.
- Các loại câu hỏi khác (multiple-choice nhiều đáp án, đúng/sai, điền từ...), đảo câu/đáp án, import DOCX/PDF, xuất Excel, analytics nâng cao: chỉ phát triển theo nhu cầu sau MVP.

### Ngoài phạm vi hiện tại

Không quảng cáo, tracking quảng cáo, AI Studio, chatbot, gọi API LLM từ server, model gateway, inference, embeddings, vector database; không LMS/lớp học, OAuth đăng nhập học sinh, live game, gamification, proctoring phức tạp, microservices, Kubernetes, Kafka, RabbitMQ, Redis, Elasticsearch hoặc WebSocket trong MVP. Không tạo một hệ thống hàng đợi message broker chỉ để duyệt đề.

---

## 2. Stack kỹ thuật chốt

| Layer | Công nghệ / quyết định |
| --- | --- |
| Backend | Laravel Rust chính thức (không phải Laravel PHP), Rust Stable tương thích framework |
| Runtime/framework nền | Axum + Tokio do Laravel Rust quản lý; dùng convention framework |
| Frontend | React + TypeScript + Inertia.js, không SSR ở MVP |
| Build | Vite/toolchain theo skeleton Laravel Rust, npm lockfile |
| UI | Tailwind CSS, shadcn/ui tùy biến Atlas UI, Lucide React, Be Vietnam Pro self-host WOFF2 |
| Form | Form helper của Inertia hoặc React Hook Form + Zod khi thực sự cần; server validation bắt buộc |
| Data fetching | Inertia cho page navigation/props; fetch hoặc TanStack Query cho autosave/polling tương tác nếu cần, không trùng cache |
| Editor | CodeMirror 6, lazy load, có textarea fallback |
| Renderer | react-markdown, remark-gfm, remark-math, KaTeX/rehype-katex; sanitize theo allowlist; code block readable, highlighting tùy nhu cầu |
| Admin tables | TanStack Table hoặc bảng HTML/component nhẹ; cursor pagination từ server |
| QR | qrcode.react hoặc thư viện tương đương tương thích |
| Database | PostgreSQL, models/query builder/migrations tích hợp Laravel Rust; SQL trực tiếp cho query/constraint đặc thù |
| Password | Argon2id, thư viện có uy tín hoặc hỗ trợ đã kiểm chứng của framework |
| Sessions | Secure cookie + database session; token thí sinh ngẫu nhiên, lưu hash |
| Parser | Custom Rust state machine, không AI/NLP |
| MCP | Rust SDK chính thức `rmcp`, Streamable HTTP, scoped authorization theo MCP |
| Architecture | Modular Monolith, một deployable backend, REST/JSON + Inertia + MCP adapter dùng chung application services |
| Infra | Linux VPS hiện có, PostgreSQL local persistent nếu phù hợp, Neon thay thế; Nginx, Cloudflare CDN/DNS/TLS nếu có domain |
| Dev / CI | Git, GitHub Actions, Docker Compose cho local nếu có Docker, Cargo.lock và frontend lockfile |
| Testing | cargo test, framework integration tests, Vitest, Playwright, k6 |
| Observability | Structured logs, health/readiness, metrics; Prometheus/Grafana tùy tài nguyên |

**Quyết định về triển khai:** Inertia cần server render initial HTML và page props. Vì vậy chọn một origin cho app: Laravel Rust phục vụ trang Inertia, API, asset đã build, sau reverse proxy; Cloudflare có thể cache asset fingerprinted. Không mặc định đặt toàn bộ frontend Inertia tĩnh lên Cloudflare Pages. Nếu sau này chuyển sang SPA React/Vite + REST độc lập thì mới cân nhắc Pages và ghi ADR cho thay đổi đó. Không cần Node runtime production nếu không dùng SSR và skeleton hỗ trợ phục vụ asset đã build.

### Laravel Rust Beta — technical gate bắt buộc

Laravel Rust phát hành beta ngày 01/12/2026. Kiểm tra bản hiện có lúc chạy dự án, yêu cầu toolchain, migration, auth/session, PostgreSQL, Inertia, custom handler và khả năng mount MCP. Không dùng tên phiên bản không được xác minh. Pin phiên bản tương thích đã thử, giữ lockfile; không nâng dependency hàng loạt. Nếu blocker nghiêm trọng, viết ADR nêu lỗi và phương án **Axum + Tokio + SQLx + React/Vite SPA** để chủ dự án quyết định; không âm thầm đổi stack hoặc dùng PHP.

Tài liệu tham chiếu:

- https://laravel.com/blog/introducing-laravel-for-rust
- https://github.com/laravel/rust (application skeleton)
- https://github.com/laravel/rust-framework
- https://github.com/laravel/rust/releases
- https://modelcontextprotocol.io/ (specification/authorization)
- https://github.com/modelcontextprotocol/rust-sdk
- https://www.postgresql.org/docs/current/

Khởi tạo mới theo tài liệu CLI của bản đang dùng, ví dụ `laravel new atlas-quizz --rust`. Nếu đang ở trong repository đã đặt tên, chọn cách init tránh lồng thêm thư mục. Kiểm tra lệnh dev/migrate/test thực tế trong skeleton trước khi ghi README. Không chạy script cài đặt tải từ Internet mà không kiểm tra và được phép.

---

## 3. Kiến trúc và phân chia module

```mermaid
flowchart LR
    P[Participants browser] --> EDGE[HTTPS / Cloudflare optional]
    T[Teacher browser] --> EDGE
    A[External AI agent] --> EDGE
    EDGE --> N[Nginx / reverse proxy]
    N --> APP[Laravel Rust modular monolith]
    APP --> WEB[Inertia UI + JSON endpoints]
    APP --> MCP[MCP adapter P1]
    WEB --> CORE[Application services]
    MCP --> CORE
    CORE --> DB[(PostgreSQL)]
    JOB[Expiry scheduler] --> CORE
```

Tổ chức module theo domain: `identity`, `questions`, `imports`, `moderation`, `exams`, `attempts`, `results`, `integrations/mcp`. Routing/HTTP handler chỉ xác thực, parse input, gọi service và serialize DTO. Domain rules, transaction, repository và parser có test riêng. Tránh gọi ngược HTTP nội bộ từ MCP sang API. Một codebase, một database, không tự tạo nhiều service.

Ưu tiên cấu trúc official skeleton, không ép cấu trúc thư mục từ Laravel PHP hoặc monorepo SPA cũ:

```text
atlas-quizz/
  src/
    app.rs
    routes/                 # web, api
    http/                   # handlers, middleware
    models/
    domain/                 # modules / application services (tùy skeleton)
    parser/
    integrations/mcp/       # P1
    console/                # setup admin, expiry job
    config/
  database/migrations/
  resources/js/
    pages/                  # public, admin
    components/             # Atlas UI + question renderer
    features/
    hooks/
    lib/
  tests/
  load-tests/
  infrastructure/           # Nginx, local compose, deploy notes
  docs/
  .github/workflows/
  Cargo.toml
  Cargo.lock
  package.json
  .env.example
  README.md
```

Đây là cấu trúc mục tiêu, điều chỉnh theo skeleton thực tế; không nhân bản hệ thống routing, migrations hoặc authentication nếu framework đã cung cấp.

---

## 4. Nghiệp vụ và quy tắc bắt buộc

### 4.1. Teacher/Admin

Chỉ một tài khoản được bootstrap qua command/seed an toàn. Không public register, không student account. Teacher có quyền nhập đề, review, publish, đóng/mở đề, quản lý Question Bank, xem người làm bài, kết quả và cấu hình/thu hồi MCP. Password không commit, không in ra log; admin logout/revoke session. Bắt buộc kiểm tra quyền ở backend với mọi endpoint admin, không chỉ ẩn menu UI.

### 4.2. Vòng đời đề

```text
AI MCP / TXT / manual -> draft -> pending_review -> published
                                                -> rejected
```

- AI chỉ được sửa nháp thuộc kết nối của mình trước khi submit; sau submit không sửa trực tiếp. Giáo viên có thể sửa bản chờ duyệt, thay phiên bản câu hỏi, sắp xếp lại. Từ chối có lý do; nếu muốn gửi lại, tạo phiên bản mới, không sửa bản rejected.
- Khi giáo viên bấm Duyệt & xuất bản: validate toàn bộ đề, có ít nhất 1 câu, mỗi câu đúng 4 lựa chọn và 1 key, giải thích đầy đủ nếu instant; tạo/giữ short code, đánh dấu version published, cập nhật current published pointer và `is_open` trong cùng transaction.
- Giáo viên chỉnh sửa đề đã xuất bản bằng version mới. Lượt thi đang làm và kết quả cũ tiếp tục tham chiếu version cũ. Không sửa nội dung/đáp án đã seal.
- Trang chủ chỉ hiện đề đã xuất bản và đang mở. Link của đề đã đóng vẫn resolve trang thông báo, không cho tạo attempt mới. Đóng đề chỉ chặn lượt mới; lượt đang làm được tiếp tục theo hạn ban đầu. Quy tắc này tránh mất bài ngoài ý muốn.
- Hàng đợi duyệt chỉ là trạng thái `pending_review` trong PostgreSQL, không phải job broker. Không bao giờ hiện draft hoặc đáp án lên trang công khai.

### 4.3. Short link

- URL chuẩn `https://<app-domain>/q/<code>`; ví dụ `https://atlasq.app/q/K7mP2x` (domain minh họa, không mặc định đã sở hữu).
- Backend sinh ngẫu nhiên 6–8 ký tự chữ/số bằng CSPRNG, khuyến nghị 8 ký tự; unique constraint và retry khi collision. Mã là locator, không phải credential. Không dùng UUID dài, tên đề làm slug dài, ID tuần tự hoặc URL shortener bên ngoài.
- Sau publish hiển thị modal thành công, URL đầy đủ có thể copy, QR nội bộ, nút mở trang đề. Code giữ nguyên qua các version/đổi tên; không lưu full URL vào DB, lấy base URL từ config.

### 4.4. Participant journey

1. Mở `/` hoặc link `/q/:code` -> trang chi tiết đề gồm tiêu đề, mô tả, số câu, thời gian, có khóa mật khẩu hay không, chế độ phản hồi.
2. Bấm **Bắt đầu làm bài** -> form/modal: tên hiển thị bắt buộc (trim, 1–120 ký tự), password chỉ hiện nếu `requires_password=true`. Tên không phải danh tính xác thực, cho phép trùng tên.
3. Join API kiểm tra đề còn mở/version hiện hành/mật khẩu. Chỉ tạo attempt và tính thời gian khi join hợp lệ. Bảo vệ duplicate request khi double click/retry; không tạo thêm lượt ngoài ý muốn.
4. Tạo attempt ID riêng và token ngẫu nhiên >= 256 bit; lưu digest trong DB, credential qua HttpOnly/Secure cookie, URL chỉ mang ID công khai hoặc opaque locator không phải token bí mật. Kiểm tra cookie khớp attempt ở mọi endpoint. Hỗ trợ refresh cùng trình duyệt; không tìm lại bài chỉ dựa vào tên. Không hứa khôi phục khi mất cookie hoặc đổi thiết bị.
5. Thời gian: `duration_minutes=0` -> `expires_at=NULL`, không đếm ngược/auto-timeout; `>0` -> deadline từ server. Browser tính countdown từ server_now/deadline, không gọi API mỗi giây. Khi hết giờ, từ chối ghi đáp án mới và finalize từ dữ liệu đã lưu. Dùng scheduler chạy định kỳ, đồng thời kiểm tra lazy expiration trên read/write/submit; không phụ thuộc vào browser còn online.
6. Password để trống -> NULL, không hiển thị trường; có password -> Argon2id hash, không gửi hash về client. Giới hạn số lần thử và concurrency hash để không làm nghẽn async runtime. Nếu phiên bản đổi giữa xác thực password và tạo attempt, revalidate hoặc trả conflict; không dùng mật khẩu cũ để vào phiên bản mới.
7. Làm bài, lưu đáp án, xác nhận nếu instant, xem tiến độ và đánh dấu xem lại. Khi nộp, gửi/flush đáp án chưa đồng bộ nếu còn hạn, xác nhận nộp; nếu timeout chỉ tính dữ liệu server chấp nhận. Kết quả ngay khi finalize thành công.

### 4.5. Feedback, autosave, tính điểm

- Mặc định `feedback_mode=instant`: chọn đáp án, bấm Kiểm tra đáp án -> server validate, lưu atomically, khóa câu đã xác nhận, rồi trả verdict, correct option, explanation. Người chọn sai thấy lựa chọn sai và lựa chọn đúng; người chọn đúng thấy xác nhận; không cho đổi đáp án đã tiết lộ key. Replay cùng request trả kết quả cũ, không ghi lại.
- `after_submit`: có thể sửa câu chưa nộp, tuyệt đối không trả key, verdict hoặc explanation trong lúc làm bài; sau khi nộp/expired được xem kết quả. Không tạo chế độ chấm điểm theo tốc độ.
- Autosave: UI cập nhật local ngay; debounce/coalesce, gửi revision tăng dần và retry idempotent. IndexedDB lưu các thay đổi chưa được server xác nhận, không lưu token bí mật/answer key của câu chưa được phép xem. Hiển thị Đang lưu/Đã lưu/Mất kết nối rõ ràng; không gọi API cho mỗi tick của đồng hồ. Server là source of truth; không cho nhập bù câu trả lời hết hạn bằng timestamp client.
- Chốt nghiệp vụ: 4 đáp án, một key, điểm các câu bằng nhau. Tất cả lựa chọn đã lưu hợp lệ (kể cả chưa bấm xác nhận) được tính khi nộp/hết giờ; bỏ trống = 0 điểm. `score_10 = round(10 * correct_count / total_questions, 2)`.
- Kết quả: tổng điểm, đúng/sai/bỏ trống, thời gian, filter All/Correct/Incorrect/Unanswered và giải thích. Giáo viên xem mọi attempt; thí sinh chỉ xem attempt có cookie tương ứng. Leaderboard chỉ gồm attempt finalized cùng version; rank theo số đúng giảm dần, thời gian tăng dần, cùng giá trị thì đồng hạng. Giáo viên xem bảng xếp hạng; không công khai tên và kết quả của người khác mặc định.
- Presence: lưu `last_seen_at` qua request autosave/confirm hoặc heartbeat 20–30 giây khi không có hoạt động; dashboard polling 5–10 giây khi mở; quá 60–90 giây chưa thấy cập nhật thì gắn nhãn có thể mất kết nối, không tự kết luận gian lận hay tự nộp. Không chạy heartbeat sau khi finalize.

---

## 5. Smart Import: định dạng, parser và renderer

Đây là nghiệp vụ ưu tiên cao: dán hàng trăm câu do AI tạo, parse có tính xác định, giáo viên chỉ kiểm tra/sửa rồi xuất bản. Không gọi LLM trong Atlas.

### Định dạng chuẩn (UTF-8)

```text
Câu 1: HTTP thuộc tầng nào trong mô hình OSI?
A. Tầng mạng
*B. Tầng ứng dụng
C. Tầng vận chuyển
D. Tầng liên kết dữ liệu
Giải thích: HTTP là giao thức ở tầng ứng dụng.

Câu 2: Kết quả của $2^3 + 4$ là bao nhiêu?
A. 8
*B. 12
C. 16
D. 20
Giải thích: $2^3 = 8$, do đó $8+4=12$.
```

Parser requirements:

- Header `Câu <n>:`; có thể hỗ trợ `Câu <n>.`, `Question <n>:` và `A)` thay cho `A.` một cách xác định. Tài liệu template sử dụng format chuẩn trên. Hỗ trợ optional whitespace quanh marker (`*B.`, `* B.`); không tự suy đoán key từ chữ in đậm, nội dung giải thích hoặc dấu `*` trong Markdown.
- Chuẩn hóa BOM, CRLF/LF và unicode đầu vào thích hợp; giữ số dòng gốc cho diagnostics. Phân tích line-by-line/state machine, hỗ trợ continuation lines, fenced code block và công thức; không nhận marker trong code fence làm cấu trúc câu hỏi. Với trường hợp mơ hồ báo lỗi hoặc yêu cầu sửa, không bỏ qua dữ liệu.
- Mỗi câu phải có A, B, C, D không trùng, không rỗng, đúng 1 marker `*`; câu hỏi không rỗng; giải thích có thể nhiều dòng. Cảnh báo nội dung trùng nhưng không tự gộp/xóa câu; AI/teacher chịu trách nhiệm tính đúng sự thật của nội dung. Parse kết quả có errors/warnings, line, question_number, field và reason.
- Preview gồm tổng số câu, hợp lệ/lỗi/cảnh báo, lựa chọn đúng tô màu, giải thích, sửa ngay. Không được submit/publish đề lỗi. Cho lưu raw draft nếu cần nhưng không nhập câu lỗi vào Question Bank đã duyệt. Không tuyên bố đã kiểm chứng kiến thức chỉ vì validator hợp lệ.
- Frontend render Markdown an toàn; raw HTML mặc định bị vô hiệu hóa, chặn javascript/data URL nguy hiểm, không iframe/script, KaTeX trust=false; nếu bật sanitize/HTML phải có schema allowlist tương thích KaTeX. Không gửi HTML tin cậy trực tiếp từ AI. Code block và math dài wrap/scroll trong vùng riêng; không cuộn ngang toàn trang. Ảnh/media upload hoãn; không tự tải URL tùy ý do AI cung cấp.
- Batch import khởi điểm 50 câu/request, payload ví dụ <= 512 KiB/batch, configurable. Không giới hạn cứng tổng số câu trong ngân hàng/đề; có giới hạn dung lượng và rate thực tế. Import file lớn qua giới hạn upload cấu hình và chunk; không giữ hàng nghìn card DOM cùng lúc; preview có phân trang/virtualization. Batch thành công commit cùng ledger/idempotency key, retry cùng key+payload trả receipt cũ, key khác payload trả 409. Giới hạn đồng thời thấp để không ảnh hưởng exam APIs.

JSON contract cho question input (cả TXT parser và MCP dùng chung validation):

```json
{
  "type": "single_choice",
  "content": "HTTP thuộc tầng nào?",
  "options": [
    {"key":"A", "content":"Network"},
    {"key":"B", "content":"Application"},
    {"key":"C", "content":"Transport"},
    {"key":"D", "content":"Data Link"}
  ],
  "correct_option": "B",
  "explanation": "HTTP thuộc tầng ứng dụng."
}
```

Key A–D chỉ dùng ở biên import; DB lưu option ID/position. API làm bài trả DTO riêng chỉ chứa id, position, content; không serialize nguyên ORM/model đáp án. `question_type` hiện chỉ single_choice, để điểm mở rộng cho các loại khác qua migration.

---

## 6. Database PostgreSQL — chuẩn hóa, versioning, integrity

Dùng relational schema hướng đến 3NF. Không lưu nguyên danh sách đề/câu trả lời dưới một JSON lớn, không dùng cột option_a/b/c/d, không lưu trùng aggregate nếu chưa cần. Mỗi option là một row. `BIGINT GENERATED ... AS IDENTITY` cho ID nội bộ; timestamp `TIMESTAMPTZ` UTC; short code riêng. Không tạo bảng students, roles hoặc sessions học sinh kiểu tài khoản. Các bảng sau là contract dữ liệu; SQL tham khảo đầy đủ tại **Phụ lục A** (đã được nhúng để file tự chứa).

| Table | Trường chính / ràng buộc |
| --- | --- |
| admin_accounts | id singleton CHECK = 1, username unique, password_hash, created_at |
| admin_sessions | token_hash PK, admin_id FK, created/expires/revoked; có thể thay bằng bảng session tương đương của framework, không duy trì hai cơ chế |
| mcp_connections | id, admin_id FK, label, created/revoked; metadata kết nối, không phải OAuth server hoàn chỉnh |
| questions | id, current_version_id nullable, created_at, archived_at |
| question_versions | id, question_id FK, version_no, question_type, content, explanation, sealed_at; unique(question_id, version_no) |
| question_options | id, question_version_id FK, position 1..4, content, is_correct; unique(version, position), partial unique key đúng |
| exams | id, public_code unique nullable trước publish, published_version_id, is_open, created_at |
| exam_versions | id, exam_id, version_no, title, description, duration_minutes >= 0, password_hash nullable, feedback_mode, source_type, mcp_connection_id, status, submitted/reviewed timestamps, reviewer, rejection_reason |
| exam_questions | id, exam_version_id FK, question_version_id FK, position; unique(version, position), unique(version, question_version_id) |
| import_batches | PK(exam_version_id,idempotency_key), payload_hash, accepted_count, created_at |
| exam_attempts | id, exam_version_id FK, participant_name, token_hash unique, status, started_at, expires_at nullable, last_seen_at, finished_at |
| attempt_answers | PK(attempt_id,exam_question_id), selected_option_id nullable, revision, updated_at, confirmed_at nullable |

```mermaid
erDiagram
  ADMIN_ACCOUNTS ||--o{ ADMIN_SESSIONS : has
  ADMIN_ACCOUNTS ||--o{ MCP_CONNECTIONS : authorizes
  ADMIN_ACCOUNTS o|--o{ EXAM_VERSIONS : reviews
  MCP_CONNECTIONS o|--o{ EXAM_VERSIONS : submits
  QUESTIONS ||--o{ QUESTION_VERSIONS : contains
  QUESTION_VERSIONS ||--o{ QUESTION_OPTIONS : contains
  EXAMS ||--o{ EXAM_VERSIONS : contains
  EXAM_VERSIONS ||--o{ EXAM_QUESTIONS : includes
  QUESTION_VERSIONS ||--o{ EXAM_QUESTIONS : reused
  EXAM_VERSIONS ||--o{ IMPORT_BATCHES : receives
  EXAM_VERSIONS ||--o{ EXAM_ATTEMPTS : taken_by
  EXAM_ATTEMPTS ||--o{ ATTEMPT_ANSWERS : contains
  EXAM_QUESTIONS ||--o{ ATTEMPT_ANSWERS : answered
  QUESTION_OPTIONS o|--o{ ATTEMPT_ANSWERS : selected
```

### Database constraints và transaction

- FK composite để `current_version_id` thuộc chính question và `published_version_id` thuộc chính exam. Chỉ sealed version vào bank; published pointer chỉ đến published version. `question_versions` và options bất biến sau seal, exam version/questions bất biến sau publish/reject. Không cascade delete lịch sử kết quả; archive.
- CHECK và partial unique index chỉ bảo đảm *tối đa* một key; trigger hoặc transaction kiểm tra *chính xác* một key và đủ 4 options tại seal. Không seal câu chưa hợp lệ. Không dùng một câu gốc nhiều lần qua các versions trong cùng đề.
- Khóa hàng cha theo thứ tự nhất quán để allocate version number và tránh race; publish và bank pointer update một transaction. Chỉ Teacher được chuyển pending -> published/rejected; quyền đó phải được xác thực service-side vì trigger không tự biết người gọi là ai.
- Start kiểm tra mật khẩu trước, sau đó khóa/revalidate phiên bản mở hiện hành. Để hỗ trợ retry join, bổ sung idempotency receipt/unique key hoặc cơ chế tương đương trong migration mới; không dựa vào participant_name. Token phải được cấp lại an toàn cho cùng phiên hoặc hướng dẫn resume, không lưu token plaintext lâu dài.
- Mọi write autosave/confirm/submit/finalize khóa attempt trước rồi mới ghi answers (cùng lock order, tránh deadlock); kiểm tra version/option membership, deadline, revision, confirmed lock. Retry confirmed/submitted đọc lại trạng thái đã commit. Không trả feedback trước commit. Không giao cho client kiểm tra điểm.
- Scheduler finalize expired bằng batch nhỏ và row lock (`FOR UPDATE SKIP LOCKED` khi phù hợp), giữ finished_at=deadline. Có index deadline cho active attempts; không finalize `expires_at=NULL` bằng timer.
- Các view `v_attempt_results`, `v_attempt_question_review`, `v_exam_leaderboard` chỉ phục vụ truy vấn nội bộ. Không cấp truy cập DB trực tiếp cho thí sinh/MCP, không serialize view chứa key trước khi authorized. View review có thể chứa key cho cả attempt đang thi, vì vậy service phải áp dụng feedback policy và projection. Chỉ dùng aggregate/rank với filter version/attempt, pagination; nếu profiler chỉ ra chậm mới materialize/aggregate.
- Index chính: public_code unique, queue submitted_at/id partial pending, active bank id, options(version,position), exam_questions(version,position), attempts(token_hash), attempts(version,status,id), expiry partial, answers(attempt,question). Tránh index trùng PK/UQ; đo query plan. Tìm kiếm content bằng ILIKE có giới hạn trước, pg_trgm khi cần; không tạo full-text/vector service.

**Lưu ý về SQL Phụ lục A:** đây là migration tham chiếu trước đó, chưa được chạy kiểm thử trên PostgreSQL trong lượt tạo prompt. Không copy và giả định production-ready. Kiểm tra convention kiểu ID/adapter của Laravel Rust, migration runner quản lý transaction (không lồng BEGIN/COMMIT nếu runner đã bọc), và auth session tương thích. Tạo migration mới cho join idempotency, OAuth grants hoặc audit nếu cần. Đừng dùng trigger để thay thế service authorization. Viết DB integration test (PostgreSQL thật, không chỉ SQLite/mock) cho các constraint và race. Các bảng MCP có thể được tạo lúc foundation hoặc Phase 7, nhưng giữ FK/migration order nhất quán. Nếu framework yêu cầu cột/kiểu khác, điều chỉnh có ghi ADR mà không làm thay đổi quy tắc nghiệp vụ.

---

## 7. API / route contract

Dùng Inertia pages với server-side routes; những thao tác làm bài/heartbeat/parser cần JSON API. Đây là route contract đề xuất, không bắt buộc tạo thêm SPA router trùng Inertia. Không expose admin models/keys qua page props công khai.

| Method | Route | Quyền / chức năng |
| --- | --- | --- |
| GET | `/` | Public list, search + cursor, chỉ published/open |
| GET | `/q/:code` | Public details, khóa mật khẩu dạng boolean |
| GET | `/exam/:attemptId` | Participant cookie, trang làm bài |
| GET | `/result/:attemptId` | Participant cookie, trang kết quả đã finalize |
| GET/POST | `/admin/login` | Admin login, rate limit |
| POST | `/admin/logout` | Admin logout |
| GET | `/admin` | Admin overview |
| GET | `/admin/review` | Admin moderation queue |
| GET | `/admin/review/:versionId` | Review editor |
| GET | `/admin/import` | TXT editor |
| GET | `/admin/questions` | Question Bank |
| GET | `/admin/exams` | Published exams/drafts |
| GET | `/admin/exams/:id/results` | Monitoring/results by version |
| GET | `/admin/connect` | MCP connection setup (P1) |
| POST | `/api/v1/admin/import/parse` | Parse TXT preview, no publish |
| POST | `/api/v1/admin/drafts` | Create draft |
| POST | `/api/v1/admin/drafts/:id/batches` | Add validated batch |
| PATCH | `/api/v1/admin/drafts/:id` | Edit draft/settings/questions |
| POST | `/api/v1/admin/drafts/:id/submit` | Pending review |
| POST | `/api/v1/admin/drafts/:id/publish` | Atomic approve + publish |
| POST | `/api/v1/admin/drafts/:id/reject` | Reject with reason |
| PATCH | `/api/v1/admin/exams/:id/availability` | Open/close |
| GET | `/api/v1/admin/questions` | Cursor pagination/search |
| POST/PATCH | `/api/v1/admin/questions[/ :id]` | Create version or edit via new version (actual routes without space/brackets) |
| GET | `/api/v1/admin/exam-versions/:id/attempts` | Presence/status + result list |
| GET | `/api/v1/admin/exam-versions/:id/leaderboard` | Ranked finalized attempts |
| GET | `/api/v1/admin/attempts/:id/review` | Review filters |
| POST | `/api/v1/public/exams/:code/join` | Name/password, idempotency, creates secure cookie |
| GET | `/api/v1/attempts/:id` | Resume, deadline, status, progress |
| GET | `/api/v1/attempts/:id/questions` | Safe question DTO, cursor/chunk as needed |
| PUT | `/api/v1/attempts/:id/answers/:examQuestionId` | Save option + revision |
| POST | `/api/v1/attempts/:id/answers/:examQuestionId/confirm` | Lock and return feedback if instant |
| POST | `/api/v1/attempts/:id/heartbeat` | Presence update |
| POST | `/api/v1/attempts/:id/submit` | Idempotent finalize |
| GET | `/api/v1/attempts/:id/result` | Final summary |
| GET | `/api/v1/attempts/:id/review?filter=correct` | Authorized review |
| GET | `/healthz`, `/readyz` | Liveness/readiness (không expose secrets) |
| POST/etc. | `/mcp` | Streamable HTTP according to SDK, P1 |

Join request: `{ "participant_name": "Nguyen Van A", "password": "..." }` (password field optional). Header idempotency key hoặc cơ chế equivalent. Response: attempt id, server_now, started_at, expires_at, feedback_mode; cookie credential. Public details trả `requires_password` nhưng không trả hash.

Save request: `{ "selected_option_id": 502, "revision": 3 }`. Server validates membership and status. Confirm request chọn đáp án/revision hoặc xác nhận bản mới nhất theo contract rõ ràng; chỉ return `is_correct`, correct_option, explanation sau commit. In after_submit không cho gọi confirm để lấy đáp án.

Errors có shape nhất quán, ví dụ `{ "error": { "code": "INVALID_EXAM_PASSWORD", "message": "Mật khẩu đề thi không đúng", "details": [] } }`. 401/403 cho auth, 404 cho tài nguyên không truy cập được nếu cần tránh enumeration, 409 cho state conflict/revision/payload mismatch, 422 validation, 429 rate limit + Retry-After. Không leak stack trace, database exception hoặc dữ liệu private.

---

## 8. UI/UX — Atlas UI, Soft Neo-Brutalism + Minimalist

**Chốt phong cách cuối cùng:** Soft Neo-Brutalism về component, Minimalist về layout, Bento Grid nhẹ cho trang chủ/dashboard. Đẹp, dễ dùng, không rối. Không áp dụng phong cách corporate SaaS toàn màu teal trầm thay cho nhận diện đã chọn. Các màu sau lấy cảm hứng từ reference Neo-Brutalism của người dùng.

### Design tokens

```css
:root {
  --atlas-bg: #FFF6EB;
  --atlas-surface: #FFFFFF;
  --atlas-ink: #202020;
  --atlas-primary: #49C9BD;
  --atlas-secondary: #A88BEA;
  --atlas-accent: #FFE675;
  --atlas-coral: #FF7478;
  --atlas-success-bg: #D5F3DC;
  --atlas-success-ink: #166534;
  --atlas-error-bg: #FFE0DD;
  --atlas-error-ink: #991B1B;
  --atlas-radius: 10px;
  --atlas-border: 2px solid #202020;
  --atlas-shadow: 3px 3px 0 #202020;
}
```

- Be Vietnam Pro (self-host WOFF2 có tiếng Việt; fallback system sans-serif). Typography rõ, body 16px trở lên khi thi, line-height 1.5–1.7. Màu pastel đi cùng chữ tối; kiểm tra contrast WCAG AA; không dùng màu làm tín hiệu duy nhất.
- Nền cream, card trắng/pastel, border 1.5–2px, radius 8–12px. Hard shadow chỉ dùng CTA/card chính; exam nội dung dài, form và table dùng nhẹ. Không gradient/glass/3D, không animation thừa; transition 100–150ms và reduced-motion.
- Lucide icons, không trang trí dày đặc. Logo concept compass + wordmark Atlas Quizz; dùng SVG tự tạo đơn giản, không lấy logo thương hiệu khác. Copy tiếng Việt nhất quán; có thể i18n sau.
- Accessibility: native form/radio semantics hoặc ARIA đúng; keyboard, focus visible, error message, live status cho autosave/feedback, không layout shift khi tải. Touch targets khoảng 44px trở lên, không khóa zoom, không scroll ngang toàn trang.
- CodeMirror, KaTeX và các admin-only components lazy load; không tải editor vào exam bundle. Không ép font/hình ảnh tải qua tracking third-party. Không ads/popups.

### Responsive rule đã chốt

| Viewport | Exam listing | Answer options |
| --- | --- | --- |
| <640px (phone) | 1 cột, cuộn dọc | 1 cột A/B/C/D |
| >=640px (tablet) | 2 cột | 1 cột |
| >=1024px (laptop) | 3 cột | 2×2 nếu nội dung ngắn |
| >=1280px (desktop) | 4 cột | 2×2 nếu nội dung ngắn |

Tailwind: `grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4` cho listing; `grid grid-cols-1 lg:grid-cols-2 gap-3` cho answer. Với đáp án dài, code hoặc math, dùng one-column kể cả desktop; xác định từ cấu trúc/nội dung, không cần JS theo dõi viewport. Card listing chiều cao đồng đều, chữ wrap; kiểm thử 360px, 768px, 1024px, 1440px. Admin sidebar thu thành drawer/mobile nav. Exam navigator desktop bên phải, mobile collapsible/bottom sheet, không chiếm hết màn hình. Smart Import desktop split pane, mobile tabs Editor/Preview.

### Màn hình bắt buộc và nội dung

**Public Home (`/`)**: header logo, link quản trị nhỏ; hero pastel vàng nhẹ "Hôm nay học gì?", search; grid đề thi 4 cột desktop/1 cột mobile. Card có title, số câu, thời gian ("Không giới hạn" nếu 0), biểu tượng khóa nếu cần mật khẩu, CTA "Làm bài". Chỉ đề đang mở. Loading skeleton nhẹ, empty state, lỗi + retry, cursor/load more. Không cần student dashboard.

**Exam Details (`/q/:code`)**: tiêu đề/mô tả, số câu, thời gian, khóa, chế độ feedback, nút Bắt đầu làm bài. Form tên bắt buộc xuất hiện sau CTA, password field chỉ khi có yêu cầu; thông báo lỗi đúng trường, loading chống double click. Nếu đề đóng, hiển thị closed state và không CTA join.

**Exam Taking (`/exam/:attemptId`)**: header nhỏ title, countdown nếu có deadline (nếu không, nhãn không giới hạn), progress bar, câu số i/N, question body, 4 answer cards, nút Kiểm tra đáp án hoặc Lưu/Tiếp theo tùy mode; previous/next, đánh dấu xem lại, navigator, autosave status, nút Nộp bài + dialog cảnh báo câu bỏ trống. Instant feedback hiển thị đúng/sai bằng icon + màu, key đúng và explanation; khóa card đã confirm. Giữ trạng thái khi điều hướng, refresh, reconnect. Không hiện score/key trước khi được phép. Không auto-submit ngay khi đến câu cuối mà chưa có quyết định nộp.

**Result (`/result/:attemptId`)**: score/10 lớn, đúng/sai/bỏ trống, thời gian; filter Tất cả/Đúng/Sai/Chưa trả lời, từng câu hiển thị lựa chọn người thi, key đúng, explanation. Quay về danh sách hoặc làm lại bằng join mới; không tự tạo lịch sử tài khoản.

**Admin Overview**: bento stats (câu hỏi, chờ duyệt, đã xuất bản, đang làm), link review queue, menu quản lý. Dùng số liệu DB thật, không hardcode demo metrics trong production.

**Smart Import / Review Editor**: trái CodeMirror/textarea + upload TXT + format guide, phải preview câu hỏi có đáp án đúng highlight, error list có số dòng và nhảy tới vị trí; sửa nhanh, search/filter lỗi, paging. Màn review MCP dùng chung renderer và editing. Cấu hình title, description, duration minutes mặc định 0, password optional (blank = no password), feedback mode mặc định instant. CTA rõ Lưu nháp/Gửi duyệt/Duyệt & xuất bản/Từ chối. Nếu sửa password của đề đang có hash, UI cần action giữ/đổi/xóa rõ ràng, không trả hash về client. Sau publish modal copy link + QR + mở thử.

**Question Bank**: table/list, search, pagination, create/edit/archive, preview, chọn để tạo đề; sửa tạo version mới. Không cần taxonomy phức tạp; categories/tag sau nếu cần.

**Admin Exams & Results**: danh sách đề và version, open/close, copy link; tabs Results/Monitoring/Leaderboard, tên attempt, số đã trả lời, trạng thái, thời gian, chi tiết từng câu/filter. Chỉ admin thấy dữ liệu người khác. Polling dừng khi tab không active.

**Atlas Connect (P1)**: danh sách kết nối AI, trạng thái, endpoint, quyền, hướng dẫn theo client, thu hồi, lịch sử gửi đề; không AI chat hoặc model picker. Không hiện kết nối thành công nếu chưa authorize/test thực tế.

---

## 9. Atlas Connect — MCP only (P1)

External agents tạo nội dung bằng model của họ; Atlas không chịu inference workload/chi phí token, không gọi model API. MCP server chỉ quản lý metadata, validation, batch, draft và quyền hạn. Không mặc định mọi giao diện Claude/Grok hỗ trợ remote MCP giống nhau; xác minh phiên bản client (Claude Code, Codex, Antigravity, Grok/client tương thích). TXT là fallback luôn hoạt động.

### Tools (đề xuất schema tối thiểu)

| Tool | Input / result |
| --- | --- |
| `get_question_schema` | Không input; JSON Schema, TXT template, constraints và limits |
| `create_exam_draft` | title, description, optional duration/feedback; trả draft ID thuộc connection |
| `add_questions_batch` | draft_id, idempotency_key, questions[]; trả receipt + diagnostics |
| `parse_txt_exam` | text có giới hạn; trả structured questions hoặc diagnostics, không tự publish |
| `validate_exam_draft` | draft_id; errors/warnings/counts |
| `submit_exam_draft` | draft_id; chuyển pending_review, idempotent |
| `get_exam_draft` | draft_id, cursor; chỉ draft được cấp quyền, status/review outcome |

MCP Resources/Prompts tùy SDK: `atlas://question-schema`, `atlas://import-format`, prompt template cho tạo single-choice có giải thích. REST và MCP phải dùng cùng validator/service/transaction, không ghi SQL trực tiếp từ tool. Không cung cấp tool publish/approve, delete hàng loạt, xem kết quả, đổi quyền, đọc bí mật hoặc dữ liệu của connection khác. Không truyền password đề plaintext qua AI nếu không cần; giáo viên cấu hình lúc review.

### Authorization

- Remote Streamable HTTP qua HTTPS, áp dụng spec MCP Authorization hiện hành và OAuth 2.1 + PKCE theo khả năng client, scope tối thiểu `drafts:read`, `drafts:write`, `drafts:submit`; dùng authorization implementation/issuer đã kiểm chứng. Không tự bịa OAuth flow hay dùng access token của provider cho Atlas. Token audience/resource, expiry, revocation phải được kiểm tra.
- Nếu MVP core chưa triển khai OAuth hoàn chỉnh thì MCP chưa public/production-ready. Có thể thử local authenticated adapter với credential scoped/revocable cho client hỗ trợ, nhưng ghi rõ chế độ thử, không tuyên bố OAuth tương thích. Không mở MCP anonymous.
- Mỗi connection được admin cấp phép và thu hồi riêng. Không cho connection chỉnh draft đã pending/published; metadata nguồn và timestamps để audit. Quota/bounded concurrency ưu tiên bảo vệ exam workload. Không log token hoặc tài liệu private; AI input là untrusted content, không thực thi lệnh nhúng trong tài liệu.
- Kiểm thử real client trên staging, test tool discovery/schema, batch/retry, submit queue, reject scope publish, isolation/revocation. Cấu hình mẫu dùng domain placeholder, chỉ dùng cú pháp được xác minh trong tài liệu client lúc thực hiện.

---

## 10. Performance, security và deployment

### Performance targets (mục tiêu, chưa benchmark)

- 100 examinees đồng thời; bài test 100 người *cùng* start, save, confirm, submit; không chỉ GET trang chủ. P95 API thường <=300ms khi hệ thống warm, HTTP failure rate ngoài lỗi nghiệp vụ dự kiến <1%; không mất câu đã được xác nhận/lưu, không duplicate result/attempt do retry. Đo riêng cold-start, password verification, bulk import và spike submit; ghi workload/dataset/region/hardware và p50/p95/p99 thật. Nếu chưa đạt, tối ưu theo profile, không chỉnh threshold để pass giả.
- DB pool khởi đầu khoảng 5–10 connections tổng cho instance, điều chỉnh theo limit CPU/DB; timeout hữu hạn. Query có filter, index, pagination, không N+1; prefetch câu hỏi theo chunk (ví dụ 20–50 câu), không tải cả bank; không gọi API khi chuyển câu đã tải. Avoid blocking async; password hash dùng bounded blocking workers. Import throttling và giới hạn payload; không thêm Redis trước khi có evidence.
- Static assets cache fingerprinted; API/HTML có personalized data `private, no-store` khi cần; không cache answer key, admin/session, attempt/result hay join ở CDN. Gzip/Brotli cho asset nếu phù hợp. Không dùng service worker cache bí mật. Mục tiêu LCP <=2.5s, INP <=200ms, CLS <=0.1 trên cấu hình test mô tả, không coi là số đo thật.
- k6 scripts: realistic think time, 100 concurrent attempts, warm/cold, burst start/submit, reconnect/retry, vừa thi vừa import nhỏ, duration=0/timeout. Run từ máy riêng không dùng chính VPS làm load generator. Test DB correctness bằng assertion, không chỉ HTTP 200.

### Security

- Argon2id cho admin/exam password, CSPRNG cho token/public code, digest SHA-256 cho token high entropy; không tự chế crypto. HttpOnly, Secure trong production, SameSite phù hợp, CSRF protection cho mutation cookie-based, CORS same origin mặc định. Rotate/revoke admin session, rate-limit join/login/MCP; không lấy IP làm xác thực người thi.
- Admin/participant/MCP credentials tách biệt, scope và ownership kiểm tra trên từng request. Không có IDOR, không serialize raw answer key trong public Inertia props, API, hydration HTML, source bundle hoặc logs. Không nhúng đáp án vào payload trước đúng thời điểm. Escape tên/nội dung, prevent XSS/SQL injection, dùng bind parameters. Không expose secret trong error/health/metrics.
- `.env.example` chỉ placeholder; secret env runtime; HTTPS; least-privilege PostgreSQL migration role riêng application role; role app không sở hữu schema, không DDL/TRUNCATE. Backup được bảo vệ, log không ghi password/tokens/answer body, không telemetry PII. Internal use không đồng nghĩa miễn bảo mật; nếu Internet thì password bảo vệ đề được đặt khi cần, cân nhắc VPN/Access riêng cho admin.
- Giáo viên có thể duyệt AI output nhưng validator chỉ kiểm tra cấu trúc. Không tuyên bố AI luôn đúng. Không coi tên nhập là danh tính; không có giới hạn chính xác một lượt/người vì không có account. Sau này có thể thêm invite code nếu cần.

### Infra

- Local: PostgreSQL container hoặc instance local, Laravel Rust dev + frontend toolchain; Docker Compose chỉ khi host hỗ trợ. Database test riêng và seeds an toàn. README có setup Windows/WSL/Linux theo môi trường thực tế.
- Production: VPS hiện có chạy compiled Rust binary qua cơ chế process supervisor/container mà nhà cung cấp cho phép; Nginx reverse proxy nếu cần. Nếu VPS là môi trường container hạn quyền (Nodaroo), kiểm tra port mapping, disk persistence, process restart, TLS và backup; không giả định có root/systemd hoặc Docker-in-Docker. Build binary trên runner tương thích target để giảm RAM/CPU build trên VPS; artifact deploy gồm assets và binary tương thích.
- PostgreSQL ưu tiên cùng region/host nếu persistent storage đủ tin cậy; Neon là managed fallback, kiểm tra quota, idle/cold start, TLS, network latency và backup tại thời điểm triển khai. Không tự tạo cloud trả phí. Cloudflare dùng DNS/CDN nếu có domain; chi phí domain có thể phát sinh, short link giữ path ngắn dù hostname chưa đẹp.
- CI: rustfmt, clippy, cargo test, frontend lint/typecheck/test/build, integration PostgreSQL, Playwright smoke, dependency/security checks (cargo audit/npm audit theo policy), build release, migration có kiểm soát, smoke check và rollback app tương thích schema. Không chạy test cần production secrets trong PR. Migration backward-compatible khi có dữ liệu.
- Metrics/health: requests, latency, errors, pool usage, active attempts, save/confirm failures, import duration; không high-cardinality labels chứa tên/attempt id. Prometheus/Grafana optional khi tài nguyên cho phép. Backup pg_dump/restore test, lưu bản sao ngoài VPS, retention theo nhu cầu nội bộ. Không log token hoặc answer key.

---

## 11. Acceptance tests — definition of done

Tất cả test liên quan phải có assertion và ghi kết quả thật. Checklist:

- [ ] Một admin có thể bootstrap/login/logout; user khác không vào route/API admin; không có đăng ký học sinh hoặc admin công khai.
- [ ] Parser đọc UTF-8/BOM/CRLF, đúng marker `*`, multiline, Markdown, code/math; báo line cho thiếu/trùng option, 0/2 key, malformed question; không bỏ dữ liệu silently.
- [ ] 100+ câu import được qua nhiều batch, retry cùng key không nhân đôi, payload mismatch 409, lỗi batch không để ledger/data nửa chừng.
- [ ] AI/TXT draft không xuất hiện trên home; admin review/edit/reject/publish; chỉ version hợp lệ được publish, code unique; copy URL/QR đúng; code giữ nguyên khi sửa title/version.
- [ ] Published old version và kết quả không đổi khi sửa câu gốc; FK ngăn pointer sai, không sửa sealed options; rollback transaction không để trạng thái nửa published.
- [ ] Short link mở trang chi tiết rồi mới join; blank/whitespace name rejected; password blank không field, password sai rejected, đúng accepted; không có hash trong response. Trùng tên tạo phiên riêng, cookie A không đọc bài B. Join retry không tạo attempt thứ hai.
- [ ] duration=0 tạo NULL deadline, không tự hết giờ; duration dương tính từ join thành công, clock client không ảnh hưởng; hết giờ dù browser đóng, scheduler finalizes, answer mới bị từ chối; đóng đề chặn new attempts, active attempts giữ nguyên.
- [ ] 4 answer cards; save/retry/revision out-of-order không ghi đè; refresh/reconnect resume; confirm đúng/sai trả key/explanation sau commit, khóa câu, replay an toàn; after_submit không leak key hoặc explanation trước finalize. Test cả response JSON, Inertia props và HTML.
- [ ] Nộp nhiều lần đồng thời chỉ một kết quả; save vs submit/expiry không race sai; đúng/sai/bỏ trống và điểm 10 chính xác; review filter đúng; leaderboard partition theo version, tie handling đúng. Không show private results mặc định.
- [ ] Monitoring heartbeat/polling đúng và không tự nộp khi mất kết nối. 1/2/3/4 card columns ở breakpoints, desktop answer grid 2×2, mobile dọc, đáp án dài một cột, keyboard/focus, no horizontal page scroll.
- [ ] MCP (P1) authenticated, scoped, can draft/submit, cannot publish, cannot read others or results, revoke có hiệu lực; test ít nhất một real client trước khi báo tương thích, ghi rõ client chưa kiểm thử.
- [ ] Security tests cho CSRF, IDOR, XSS/Markdown, rate limit, cookie, secrets. Build/test reproducible. 100 concurrent test và backup/restore có báo cáo trước khi production.

---

## 12. Roadmap thực hiện theo thứ tự

| Phase | Deliverable / exit gate |
| --- | --- |
| 0 — Technical spike | Official Laravel Rust skeleton + PostgreSQL + React Inertia + một endpoint/page + build/test; pin dependencies; xác minh auth/migration/deploy target; báo blocker beta nếu có |
| 1 — Foundation | DB migrations + constraints/views + admin bootstrap/session + Atlas UI shell + health + README + CI cơ bản; PostgreSQL integration tests |
| 2 — Question & Import | Versioned question bank, parser, preview, batch import, validation, review queue; fixture tests và editor responsive |
| 3 — Publish | Draft/review/editor, exam settings, atomic publish, short link/QR, public list/detail, join idempotency và secure attempt cookie |
| 4 — Exam Engine | Autosave/revision, timeout/scheduler, instant vs after_submit, locked feedback, refresh/reconnect, submit; concurrency tests |
| 5 — Results | Review filters, leaderboard, admin monitoring/presence, UI/accessibility polish |
| 6 — Reliability | Staging deploy, k6 100 users, database tuning, security regression, backup/restore, CI/CD và metrics |
| 7 — Atlas Connect | MCP server + scoped auth, batch tools, queue, external client test, mixed exam/import load test |

**Hành động ngay khi nhận prompt:** đọc toàn bộ yêu cầu, kiểm tra repository và toolchain, tạo plan, thực thi Phase 0/1 theo khả năng hiện tại. Dừng trước thao tác có chi phí hoặc phá hủy dữ liệu. Không bắt đầu bằng dựng hàng chục feature không cần thiết. Giữ repository luôn ở trạng thái chạy/test được, chỉ chuyển phase khi điều kiện nghiệm thu tương ứng đạt hoặc blocker được ghi rõ. Sau khi core đạt mục tiêu, phát triển MCP chứ không thêm AI nội bộ.

---

## Phụ lục A — SQL Schema v1 tham chiếu (PostgreSQL)

Nguồn: schema `atlas_quizz_schema_v1.sql` đã tạo trong quá trình thiết kế Atlas Quizz, nhúng nguyên văn để coding agent không cần file đính kèm khác. Xem lưu ý ở mục 6; cần chuyển sang migration theo framework, bổ sung các khoảng trống đã nêu và kiểm thử trước khi sử dụng. SQL dưới đây không phải là OAuth server hoặc ứng dụng hoàn chỉnh.

```sql
-- Atlas Quizz v1.0 - PostgreSQL schema (fresh database)
-- Execute with a migration role; the application must not own these objects.
-- No optional PostgreSQL extensions are required.
-- This is a reference migration, not a complete application or OAuth server.
BEGIN;

-- 1. Identity and external MCP connection metadata
CREATE TABLE admin_accounts (
    id smallint PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    username text NOT NULL UNIQUE CHECK (btrim(username) <> ''),
    password_hash text NOT NULL CHECK (btrim(password_hash) <> ''),
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE admin_sessions (
    token_hash bytea PRIMARY KEY CHECK (octet_length(token_hash) = 32),
    admin_id smallint NOT NULL REFERENCES admin_accounts(id),
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL,
    revoked_at timestamptz,
    CHECK (expires_at > created_at)
);
CREATE INDEX admin_sessions_expiry_idx ON admin_sessions(expires_at);

-- Authorization server/SDK owns OAuth credentials and grants. This table only
-- identifies an authorized connection and provides application-level revocation.
CREATE TABLE mcp_connections (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    admin_id smallint NOT NULL REFERENCES admin_accounts(id),
    label text NOT NULL CHECK (btrim(label) <> ''),
    created_at timestamptz NOT NULL DEFAULT now(),
    revoked_at timestamptz
);

-- 2. Normalized question bank and immutable versions
CREATE TABLE questions (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    current_version_id bigint,
    created_at timestamptz NOT NULL DEFAULT now(),
    archived_at timestamptz
);

CREATE TABLE question_versions (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    question_id bigint NOT NULL REFERENCES questions(id),
    version_no integer NOT NULL CHECK (version_no > 0),
    question_type text NOT NULL DEFAULT 'single_choice'
        CHECK (question_type = 'single_choice'),
    content text NOT NULL CHECK (btrim(content) <> ''),
    explanation text,
    created_at timestamptz NOT NULL DEFAULT now(),
    sealed_at timestamptz,
    UNIQUE (question_id, version_no),
    UNIQUE (question_id, id)
);

ALTER TABLE questions ADD CONSTRAINT questions_current_version_fk
    FOREIGN KEY (id, current_version_id)
    REFERENCES question_versions(question_id, id);

CREATE TABLE question_options (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    question_version_id bigint NOT NULL REFERENCES question_versions(id),
    position smallint NOT NULL CHECK (position BETWEEN 1 AND 4),
    content text NOT NULL CHECK (btrim(content) <> ''),
    is_correct boolean NOT NULL DEFAULT false,
    UNIQUE (question_version_id, position)
);

-- At most one correct option; sealing also checks exactly four and exactly one.
CREATE UNIQUE INDEX question_options_single_key_idx
    ON question_options(question_version_id) WHERE is_correct;
CREATE INDEX questions_bank_idx ON questions(id DESC)
    WHERE current_version_id IS NOT NULL AND archived_at IS NULL;

CREATE FUNCTION guard_question_version() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE n integer; correct_n integer;
BEGIN
    IF TG_OP = 'INSERT' THEN
        IF NEW.sealed_at IS NOT NULL THEN RAISE EXCEPTION 'Insert unsealed version first'; END IF;
        RETURN NEW;
    END IF;
    IF OLD.sealed_at IS NOT NULL THEN RAISE EXCEPTION 'Question version is immutable'; END IF;
    IF TG_OP = 'DELETE' THEN RETURN OLD; END IF;
    IF (NEW.id, NEW.question_id, NEW.version_no) IS DISTINCT FROM
       (OLD.id, OLD.question_id, OLD.version_no) THEN
        RAISE EXCEPTION 'Question version identity cannot change';
    END IF;
    IF NEW.sealed_at IS NOT NULL THEN
        SELECT count(*)::integer, (count(*) FILTER (WHERE is_correct))::integer
        INTO n, correct_n FROM question_options WHERE question_version_id = OLD.id;
        IF n <> 4 OR correct_n <> 1 THEN
            RAISE EXCEPTION 'A sealed question requires four options and one correct option';
        END IF;
        NEW.sealed_at := clock_timestamp();
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER question_version_guard BEFORE INSERT OR UPDATE OR DELETE ON question_versions
    FOR EACH ROW EXECUTE FUNCTION guard_question_version();

CREATE FUNCTION guard_question_option() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE qid bigint; sealed timestamptz;
BEGIN
    IF TG_OP = 'UPDATE' AND (NEW.id, NEW.question_version_id) IS DISTINCT FROM
       (OLD.id, OLD.question_version_id) THEN RAISE EXCEPTION 'Option identity cannot change'; END IF;
    IF TG_OP = 'DELETE' THEN qid := OLD.question_version_id;
    ELSE qid := NEW.question_version_id; END IF;
    SELECT sealed_at INTO sealed FROM question_versions WHERE id = qid FOR UPDATE;
    IF NOT FOUND THEN RAISE EXCEPTION 'Question version not found'; END IF;
    IF sealed IS NOT NULL THEN RAISE EXCEPTION 'Options of sealed version are immutable'; END IF;
    IF TG_OP = 'DELETE' THEN RETURN OLD; END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER question_option_guard BEFORE INSERT OR UPDATE OR DELETE ON question_options
    FOR EACH ROW EXECUTE FUNCTION guard_question_option();

CREATE FUNCTION guard_bank_pointer() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.current_version_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM question_versions v
        WHERE v.id = NEW.current_version_id AND v.question_id = NEW.id AND v.sealed_at IS NOT NULL
    ) THEN RAISE EXCEPTION 'Bank must reference a sealed version of this question'; END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER bank_pointer_guard BEFORE INSERT OR UPDATE OF current_version_id ON questions
    FOR EACH ROW EXECUTE FUNCTION guard_bank_pointer();

-- 3. Stable exam identity, versioned content/settings, and moderation
CREATE TABLE exams (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    public_code varchar(8) UNIQUE,
    published_version_id bigint,
    is_open boolean NOT NULL DEFAULT false,
    created_at timestamptz NOT NULL DEFAULT now(),
    CHECK (public_code IS NULL OR public_code ~ '^[A-Za-z0-9]{6,8}$'),
    CHECK ((public_code IS NULL) = (published_version_id IS NULL)),
    CHECK (NOT is_open OR published_version_id IS NOT NULL)
);

CREATE TABLE exam_versions (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    exam_id bigint NOT NULL REFERENCES exams(id),
    version_no integer NOT NULL CHECK (version_no > 0),
    title text NOT NULL CHECK (btrim(title) <> ''),
    description text,
    duration_minutes integer NOT NULL DEFAULT 0 CHECK (duration_minutes >= 0),
    password_hash text CHECK (password_hash IS NULL OR btrim(password_hash) <> ''),
    feedback_mode text NOT NULL DEFAULT 'instant'
        CHECK (feedback_mode IN ('instant', 'after_submit')),
    source_type text NOT NULL DEFAULT 'manual' CHECK (source_type IN ('manual','txt','mcp')),
    mcp_connection_id bigint REFERENCES mcp_connections(id),
    status text NOT NULL DEFAULT 'draft'
        CHECK (status IN ('draft','pending_review','rejected','published')),
    created_at timestamptz NOT NULL DEFAULT now(),
    submitted_at timestamptz,
    reviewed_at timestamptz,
    reviewed_by smallint REFERENCES admin_accounts(id),
    rejection_reason text,
    UNIQUE (exam_id, version_no),
    UNIQUE (exam_id, id),
    CHECK ((source_type = 'mcp') = (mcp_connection_id IS NOT NULL)),
    CHECK ((status = 'draft') = (submitted_at IS NULL)),
    CHECK ((status IN ('published','rejected')) = (reviewed_at IS NOT NULL)),
    CHECK ((reviewed_at IS NULL) = (reviewed_by IS NULL)),
    CHECK ((status = 'rejected') = (rejection_reason IS NOT NULL)),
    CHECK (rejection_reason IS NULL OR btrim(rejection_reason) <> ''),
    CHECK (reviewed_at IS NULL OR reviewed_at >= submitted_at)
);

ALTER TABLE exams ADD CONSTRAINT exams_published_version_fk
    FOREIGN KEY (id, published_version_id) REFERENCES exam_versions(exam_id, id);

CREATE TABLE exam_questions (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    exam_version_id bigint NOT NULL REFERENCES exam_versions(id),
    question_version_id bigint NOT NULL REFERENCES question_versions(id),
    position integer NOT NULL CHECK (position > 0),
    CONSTRAINT exam_questions_position_unique UNIQUE (exam_version_id, position)
        DEFERRABLE INITIALLY IMMEDIATE,
    UNIQUE (exam_version_id, question_version_id)
);
CREATE INDEX exam_questions_question_version_idx ON exam_questions(question_version_id);
CREATE INDEX exam_review_queue_idx ON exam_versions(submitted_at, id) WHERE status = 'pending_review';
CREATE INDEX exams_open_idx ON exams(created_at DESC, id DESC) WHERE is_open;

CREATE FUNCTION guard_exam_version() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'INSERT' THEN
        IF NEW.status <> 'draft' THEN RAISE EXCEPTION 'New exam version must be a draft'; END IF;
        RETURN NEW;
    END IF;
    IF OLD.status IN ('published','rejected') THEN RAISE EXCEPTION 'Finalized exam version is immutable'; END IF;
    IF TG_OP = 'DELETE' THEN RETURN OLD; END IF;
    IF (NEW.id, NEW.exam_id, NEW.version_no, NEW.source_type, NEW.mcp_connection_id) IS DISTINCT FROM
       (OLD.id, OLD.exam_id, OLD.version_no, OLD.source_type, OLD.mcp_connection_id) THEN
        RAISE EXCEPTION 'Exam version identity/source cannot change';
    END IF;
    IF NEW.status <> OLD.status AND NOT (
        (OLD.status = 'draft' AND NEW.status = 'pending_review') OR
        (OLD.status = 'pending_review' AND NEW.status IN ('published','rejected'))
    ) THEN RAISE EXCEPTION 'Invalid exam version status transition'; END IF;
    IF NEW.status IN ('pending_review','published') THEN
        IF NOT EXISTS (SELECT 1 FROM exam_questions WHERE exam_version_id = NEW.id) THEN
            RAISE EXCEPTION 'Exam must contain questions';
        END IF;
        IF EXISTS (
            SELECT 1 FROM exam_questions eq JOIN question_versions qv ON qv.id = eq.question_version_id
            WHERE eq.exam_version_id = NEW.id GROUP BY qv.question_id HAVING count(*) > 1
        ) THEN RAISE EXCEPTION 'Exam contains multiple versions of the same question'; END IF;
    END IF;
    IF NEW.status = 'published' AND NEW.feedback_mode = 'instant' AND EXISTS (
        SELECT 1 FROM exam_questions eq JOIN question_versions qv ON qv.id = eq.question_version_id
        WHERE eq.exam_version_id = NEW.id AND nullif(btrim(qv.explanation), '') IS NULL
    ) THEN RAISE EXCEPTION 'Instant feedback requires an explanation for every question'; END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER exam_version_guard BEFORE INSERT OR UPDATE OR DELETE ON exam_versions
    FOR EACH ROW EXECUTE FUNCTION guard_exam_version();

CREATE FUNCTION guard_exam_question() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE eid bigint; state text;
BEGIN
    IF TG_OP = 'UPDATE' AND (NEW.id, NEW.exam_version_id) IS DISTINCT FROM
       (OLD.id, OLD.exam_version_id) THEN RAISE EXCEPTION 'Exam question identity cannot change'; END IF;
    IF TG_OP = 'DELETE' THEN eid := OLD.exam_version_id; ELSE eid := NEW.exam_version_id; END IF;
    SELECT status INTO state FROM exam_versions WHERE id = eid FOR UPDATE;
    IF NOT FOUND OR state NOT IN ('draft','pending_review') THEN RAISE EXCEPTION 'Exam version cannot be edited'; END IF;
    IF TG_OP = 'DELETE' THEN RETURN OLD; END IF;
    IF NOT EXISTS (SELECT 1 FROM question_versions WHERE id = NEW.question_version_id AND sealed_at IS NOT NULL)
    THEN RAISE EXCEPTION 'Exam must reference sealed questions'; END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER exam_question_guard BEFORE INSERT OR UPDATE OR DELETE ON exam_questions
    FOR EACH ROW EXECUTE FUNCTION guard_exam_question();

CREATE FUNCTION guard_exam_pointer() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'UPDATE' AND OLD.public_code IS NOT NULL AND
       NEW.public_code IS DISTINCT FROM OLD.public_code THEN RAISE EXCEPTION 'Public code is immutable'; END IF;
    IF NEW.published_version_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM exam_versions v WHERE v.id = NEW.published_version_id AND v.exam_id = NEW.id AND v.status = 'published'
    ) THEN RAISE EXCEPTION 'Current public version must be published'; END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER exam_pointer_guard BEFORE INSERT OR UPDATE ON exams
    FOR EACH ROW EXECUTE FUNCTION guard_exam_pointer();

-- Import batch ledger. Insert ledger and all accepted questions in ONE transaction.
-- A retried key with a different payload digest must be rejected by the service.
CREATE TABLE import_batches (
    exam_version_id bigint NOT NULL REFERENCES exam_versions(id),
    idempotency_key text NOT NULL CHECK (char_length(idempotency_key) BETWEEN 1 AND 128),
    payload_hash bytea NOT NULL CHECK (octet_length(payload_hash) = 32),
    accepted_count integer NOT NULL CHECK (accepted_count >= 0),
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (exam_version_id, idempotency_key)
);

-- 4. Anonymous attempt sessions and answers
CREATE TABLE exam_attempts (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    exam_version_id bigint NOT NULL REFERENCES exam_versions(id),
    participant_name text NOT NULL CHECK (char_length(btrim(participant_name)) BETWEEN 1 AND 120),
    token_hash bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
    status text NOT NULL DEFAULT 'in_progress' CHECK (status IN ('in_progress','submitted','expired')),
    started_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz,
    last_seen_at timestamptz NOT NULL DEFAULT now(),
    finished_at timestamptz,
    CHECK (expires_at IS NULL OR expires_at > started_at),
    CHECK (last_seen_at >= started_at),
    CHECK ((status = 'in_progress') = (finished_at IS NULL)),
    CHECK (finished_at IS NULL OR finished_at >= started_at),
    CHECK (status <> 'expired' OR (expires_at IS NOT NULL AND finished_at = expires_at))
);
CREATE INDEX attempts_version_status_idx ON exam_attempts(exam_version_id, status, id);
CREATE INDEX attempts_expiry_idx ON exam_attempts(expires_at, id)
    WHERE status = 'in_progress' AND expires_at IS NOT NULL;

-- No redundant exam_version_id/question_version_id in answer records.
-- Cross-table membership checks below ensure the option belongs to the question
-- and the question belongs to the exact exam version taken by the participant.
CREATE TABLE attempt_answers (
    attempt_id bigint NOT NULL REFERENCES exam_attempts(id),
    exam_question_id bigint NOT NULL REFERENCES exam_questions(id),
    selected_option_id bigint REFERENCES question_options(id),
    revision bigint NOT NULL DEFAULT 1 CHECK (revision > 0),
    updated_at timestamptz NOT NULL DEFAULT now(),
    confirmed_at timestamptz,
    PRIMARY KEY (attempt_id, exam_question_id),
    CHECK (confirmed_at IS NULL OR selected_option_id IS NOT NULL)
);
CREATE INDEX attempt_answers_question_idx ON attempt_answers(exam_question_id);

CREATE FUNCTION guard_attempt() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE active_version bigint; open_flag boolean; minutes integer; t timestamptz;
BEGIN
    IF TG_OP = 'INSERT' THEN
        -- Application must verify password and authorization BEFORE creating attempt.
        SELECT e.published_version_id, e.is_open, v.duration_minutes
        INTO active_version, open_flag, minutes
        FROM exam_versions v JOIN exams e ON e.id = v.exam_id
        WHERE v.id = NEW.exam_version_id FOR SHARE OF e;
        IF NOT FOUND OR NOT open_flag OR active_version IS DISTINCT FROM NEW.exam_version_id
        THEN RAISE EXCEPTION 'Exam is not open for new attempts'; END IF;
        IF NEW.status <> 'in_progress' THEN RAISE EXCEPTION 'New attempt must be in progress'; END IF;
        t := clock_timestamp();
        NEW.started_at := t; NEW.last_seen_at := t; NEW.finished_at := NULL;
        NEW.participant_name := btrim(NEW.participant_name);
        NEW.expires_at := CASE WHEN minutes = 0 THEN NULL ELSE t + make_interval(mins => minutes) END;
        RETURN NEW;
    END IF;
    IF OLD.status <> 'in_progress' THEN RAISE EXCEPTION 'Finalized attempt is immutable'; END IF;
    IF (NEW.id, NEW.exam_version_id, NEW.participant_name, NEW.token_hash, NEW.started_at, NEW.expires_at)
       IS DISTINCT FROM (OLD.id, OLD.exam_version_id, OLD.participant_name, OLD.token_hash, OLD.started_at, OLD.expires_at)
    THEN RAISE EXCEPTION 'Attempt identity and timing configuration cannot change'; END IF;
    IF NEW.last_seen_at < OLD.last_seen_at THEN RAISE EXCEPTION 'Heartbeat cannot move backwards'; END IF;
    t := clock_timestamp();
    IF NEW.status = 'expired' THEN
        IF OLD.expires_at IS NULL OR t < OLD.expires_at THEN RAISE EXCEPTION 'Attempt has not expired'; END IF;
        NEW.finished_at := OLD.expires_at;
    ELSIF NEW.status = 'submitted' THEN
        IF OLD.expires_at IS NOT NULL AND t >= OLD.expires_at THEN
            NEW.status := 'expired'; NEW.finished_at := OLD.expires_at;
        ELSE NEW.finished_at := t; END IF;
    ELSE NEW.finished_at := NULL;
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER attempt_guard BEFORE INSERT OR UPDATE ON exam_attempts
    FOR EACH ROW EXECUTE FUNCTION guard_attempt();

CREATE FUNCTION guard_attempt_answer() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE av bigint; qv bigint; eqv bigint; state text; deadline timestamptz; mode text; t timestamptz;
BEGIN
    IF TG_OP = 'DELETE' THEN RAISE EXCEPTION 'Clear an unconfirmed answer by setting its option to NULL'; END IF;
    IF TG_OP = 'UPDATE' THEN
        IF (NEW.attempt_id, NEW.exam_question_id) IS DISTINCT FROM (OLD.attempt_id, OLD.exam_question_id)
        THEN RAISE EXCEPTION 'Answer identity cannot change'; END IF;
        IF OLD.confirmed_at IS NOT NULL THEN RAISE EXCEPTION 'Confirmed answer is immutable'; END IF;
        IF NEW.revision <= OLD.revision THEN RAISE EXCEPTION 'Stale answer revision'; END IF;
    END IF;
    SELECT exam_version_id, status, expires_at INTO av, state, deadline
    FROM exam_attempts WHERE id = NEW.attempt_id FOR UPDATE;
    IF NOT FOUND OR state <> 'in_progress' THEN RAISE EXCEPTION 'Attempt is not active'; END IF;
    t := clock_timestamp();
    IF deadline IS NOT NULL AND t >= deadline THEN RAISE EXCEPTION 'Attempt has expired'; END IF;
    SELECT eq.exam_version_id, eq.question_version_id, ev.feedback_mode INTO eqv, qv, mode
    FROM exam_questions eq JOIN exam_versions ev ON ev.id = eq.exam_version_id WHERE eq.id = NEW.exam_question_id;
    IF NOT FOUND OR eqv <> av THEN RAISE EXCEPTION 'Question does not belong to this attempt'; END IF;
    IF NEW.selected_option_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM question_options WHERE id = NEW.selected_option_id AND question_version_id = qv
    ) THEN RAISE EXCEPTION 'Selected option does not belong to the question'; END IF;
    IF NEW.confirmed_at IS NOT NULL THEN
        IF mode <> 'instant' OR NEW.selected_option_id IS NULL THEN RAISE EXCEPTION 'Invalid answer confirmation'; END IF;
        NEW.confirmed_at := t;
    END IF;
    NEW.updated_at := t;
    RETURN NEW;
END;
$$;
CREATE TRIGGER attempt_answer_guard BEFORE INSERT OR UPDATE OR DELETE ON attempt_answers
    FOR EACH ROW EXECUTE FUNCTION guard_attempt_answer();

-- 5. Read models: no duplicated correctness flags or stored aggregate scores.
-- Internal views: never grant guest clients direct database/view access.
CREATE VIEW v_attempt_question_review AS
SELECT a.id AS attempt_id, eq.id AS exam_question_id, eq.position,
       qv.id AS question_version_id, qv.content, qv.explanation,
       aa.selected_option_id, correct.id AS correct_option_id,
       aa.confirmed_at,
       CASE WHEN aa.selected_option_id IS NULL THEN 'unanswered'
            WHEN chosen.is_correct THEN 'correct' ELSE 'incorrect' END AS answer_status
FROM exam_attempts a
JOIN exam_questions eq ON eq.exam_version_id = a.exam_version_id
JOIN question_versions qv ON qv.id = eq.question_version_id
JOIN question_options correct ON correct.question_version_id = qv.id AND correct.is_correct
LEFT JOIN attempt_answers aa ON aa.attempt_id = a.id AND aa.exam_question_id = eq.id
LEFT JOIN question_options chosen ON chosen.id = aa.selected_option_id;

CREATE VIEW v_attempt_results AS
WITH counts AS (
    SELECT a.id AS attempt_id, a.exam_version_id, a.participant_name,
           a.started_at, a.finished_at, a.status,
           count(eq.id)::bigint AS total_questions,
           (count(*) FILTER (WHERE chosen.is_correct))::bigint AS correct_count,
           (count(*) FILTER (WHERE aa.selected_option_id IS NOT NULL AND NOT chosen.is_correct))::bigint AS incorrect_count,
           (count(*) FILTER (WHERE aa.selected_option_id IS NULL))::bigint AS unanswered_count
    FROM exam_attempts a
    JOIN exam_questions eq ON eq.exam_version_id = a.exam_version_id
    LEFT JOIN attempt_answers aa ON aa.attempt_id = a.id AND aa.exam_question_id = eq.id
    LEFT JOIN question_options chosen ON chosen.id = aa.selected_option_id
    WHERE a.status IN ('submitted','expired')
    GROUP BY a.id
)
SELECT counts.*, round(10.0 * correct_count / nullif(total_questions,0), 2) AS score_10,
       floor(extract(epoch FROM (finished_at - started_at)))::bigint AS elapsed_seconds
FROM counts;

CREATE VIEW v_exam_leaderboard AS
SELECT r.*, rank() OVER (PARTITION BY exam_version_id ORDER BY correct_count DESC, elapsed_seconds ASC) AS rank
FROM v_attempt_results r;

COMMIT;

-- Application responsibilities not implemented by this migration:
-- * Create the one admin with a securely generated Argon2id password hash.
-- * Verify teacher sessions, MCP OAuth grants, exam passwords, attempt tokens.
-- * Generate high-entropy tokens; store SHA-256 digests only. Set secure cookies.
-- * Allocate version_no under parent row locks; publish and update pointer in one transaction.
-- * Generate public codes with a CSPRNG; retry UNIQUE conflicts; do not treat them as secrets.
-- * Only teacher may set reviewed_by, approve, change published pointer, or expose results.
-- * For MCP allow draft mutations only before submission; verify connection ownership and revocation.
-- * Handle duplicate request keys/revisions with read-only replay responses, not blind writes.
-- * Validate request sizes, normalize names, rate-limit password attempts, and bound import concurrency.
-- * Sanitize/render Markdown; parser must validate before creating sealed question versions.
-- * Use periodic expiry finalization (small batches; FOR UPDATE SKIP LOCKED); no browser is authoritative.
-- * Result APIs must enforce feedback mode and authorization; never expose raw internal views.
-- * Adopt an explicit backup/retention policy; immutable rows need a privileged maintenance path.

```

---

**END OF MASTER PROMPT — ATLAS QUIZZ v1.0**
