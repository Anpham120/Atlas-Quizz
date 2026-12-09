# Kiến trúc Atlas Quizz

Atlas Quizz là modular monolith trên Laravel Rust, Axum và Tokio. Binary Linux phục vụ HTML Inertia, asset Vite và JSON trên cùng origin. React và TypeScript chạy trên trình duyệt. PostgreSQL giữ session và dữ liệu ứng dụng. Nginx và Cloudflare là các lớp ở biên theo môi trường triển khai.

## Ranh giới Phase 0 và Phase 1

- Dùng convention từ skeleton Laravel Rust v0.2.0 cho cấu hình, route, console và migrations.
- Giữ version câu hỏi và đề thi bất biến sau khi seal/publish. Dùng khóa hàng cha cho giao dịch đổi version và nguồn thời gian PostgreSQL cho hạn làm bài.
- Tách dữ liệu xác thực quản trị và credential lượt thi. Các view kết quả chỉ phục vụ service nội bộ.
- Tách liveness của tiến trình và readiness của PostgreSQL.
- Điểm ghép MCP chuyển request Laravel sang Tower service của rmcp và dùng chung application services với web.

## API của Laravel Rust 0.2.0

Laravel Rust 0.2.0 cung cấp guard và database session. Hash tích hợp dùng bcrypt nên cần kết hợp kiểm tra Argon2id với API đăng nhập session. Migration PostgreSQL của framework quản lý transaction, vì vậy phần SQL nhúng phải bỏ BEGIN/COMMIT ngoài cùng.

Nguồn phiên bản và API [skeleton v0.2.0](https://github.com/laravel/rust/tree/v0.2.0), [framework v0.2.0](https://github.com/laravel/rust-framework/tree/v0.2.0), [tài liệu cài đặt Laravel Rust](https://laravel.com/rust/docs/installation).

## Quyết định Phase 1

### Schema và phiên đăng nhập

Migration Rust gọi SQL của Phụ lục A qua AnyTransaction và unprepared để PostgreSQL thực thi cả PL/pgSQL trong giao dịch migration. Giữ BIGINT IDENTITY cho domain, SMALLINT cho admin singleton, TIMESTAMPTZ cho thời gian và composite FK cho con trỏ version. Guard của exam_questions chặn thêm hai version của cùng câu hỏi khi sửa draft, song song với kiểm tra lúc duyệt. Test đồng thời chạy với isolation READ COMMITTED mặc định của PostgreSQL.

Bảng sessions do Laravel quản lý thay cho admin_sessions tham chiếu. Session payload được mã hóa, cookie HttpOnly, SameSite=Lax mặc định, Secure ở production. Guard Laravel tìm admin qua bảng admin_accounts và kiểm tra dấu vân tay hash của session. Khi đăng nhập, service kiểm tra Argon2id trước khi gọi Auth::login. Khi đăng xuất, Laravel xóa session cũ và thay ID, CSRF token. Login có giới hạn theo IP và giới hạn chung qua PostgreSQL cache, với tối đa hai tác vụ Argon2id chạy đồng thời trong một process.

## Đề thi và lượt làm

Import TXT và Atlas Connect ghi cùng dịch vụ draft. Mỗi lô khóa hàng phiên bản đề và lưu receipt với hash của nội dung hợp lệ trong giao dịch. Published version tham chiếu question version đã seal. Publish đặt short code, trạng thái và con trỏ trên đề trong cùng giao dịch. Short code đã cấp giữ ổn định qua lần xuất bản tiếp theo.

Join lưu receipt theo đề và hash nonce. APP_KEY ký credential lượt làm bằng HMAC phân miền. PostgreSQL lưu SHA-256 của credential, trình duyệt giữ credential trong cookie HttpOnly theo lượt làm. Giữ APP_KEY trong quá trình triển khai lại để người thi có thể mở lại phiên và replay join. Mỗi route lượt làm kiểm tra credential và dùng phép chiếu dữ liệu riêng cho câu hỏi, xác nhận đáp án hoặc kết quả cuối.

Trang `/q/{code}` đối chiếu ID và hash credential từ các cookie lượt thi hiện có với đề tương ứng. Trang ưu tiên lượt đang làm mới nhất còn hạn, kể cả lượt thuộc phiên bản đã được thay thế. Khi chỉ còn lượt đã chốt hoặc hết hạn, trang dẫn đến kết quả gần nhất. Phản hồi có `Cache-Control: private, no-store` vì đường dẫn tiếp tục phụ thuộc cookie của trình duyệt.

Với lượt mới, PostgreSQL tạo lượt, ghi receipt và trả về thông tin ban đầu trong một câu lệnh. Giao dịch khóa nonce để serialize retry và kiểm tra phiên bản đề đang mở trước khi ghi.

Giới hạn vào đề công khai cập nhật bộ đếm PostgreSQL trong một câu lệnh. Với triển khai một tiến trình, `ATLAS_JOIN_LOCAL_QUOTA=true` chuyển bộ đếm công khai sang cache bộ nhớ của Laravel. Mỗi IP có 300 request trong một phút và nhận `429` khi vượt giới hạn. Giới hạn sai mật khẩu tiếp tục dùng bộ đếm PostgreSQL riêng theo IP và mã đề.

Trang chỉ đọc `/q/{code}` bỏ qua phiên web khi request HTTPS có `Sec-Fetch-Site` hợp lệ. Với HTTP hoặc client thiếu header, trang vẫn cấp phiên và token CSRF Laravel. API vào đề và API lượt làm bỏ qua phiên web khi trình duyệt gửi `Sec-Fetch-Site: same-origin` qua HTTPS. Request ghi cần thêm `Origin` trùng origin ứng dụng. Các request khác chạy qua `StartSession` và kiểm tra CSRF của Laravel. Cookie lượt làm vẫn được giải mã và đối chiếu hash. Trang và API quản trị vẫn dùng phiên PostgreSQL.

Autosave lưu hàng đợi chưa đồng bộ theo lượt trong IndexedDB. Server dùng revision và khóa hàng lượt làm để phối hợp lưu, xác nhận và nộp. Hạn dựa trên thời gian PostgreSQL, được kiểm tra ngay trong request và tác vụ Laravel chạy mỗi 5 giây. Khóa `SKIP LOCKED` cho phép chốt theo lô trong khi request đang xử lý lượt khác. Các view PostgreSQL tính kết quả và xếp hạng trên từng phiên bản. Giám sát dùng `last_seen_at` cùng polling có giới hạn.

Trong lần lưu mới, PostgreSQL kiểm tra lựa chọn thuộc phiên bản đề, ghi đáp án và cập nhật `last_seen_at` trong cùng câu lệnh. Savepoint cho phép chốt hết hạn sạch nếu trigger phát hiện vừa qua deadline. Đọc lời giải của đáp án đã khóa diễn ra sau khi giao dịch lưu commit.

## Atlas Connect

`/mcp` dùng rmcp Streamable HTTP. Chế độ thử trên loopback dùng credential ngẫu nhiên lưu dưới dạng SHA-256 và hết hạn sau bảy ngày. Khi cấu hình OAuth qua HTTPS, Atlas quảng bá metadata RFC 9728 và dùng introspection RFC 7662 tới issuer đã cấu hình. Token cần còn hiệu lực, đúng issuer, đúng audience HTTPS `/mcp` và là access token. Giáo viên cấp quyền theo cặp `sub` và `client_id`. Quyền ghi và gửi duyệt cần có trong cả grant và scope của token. Keycloak xử lý đăng nhập Authorization Code, PKCE S256 và Resource Indicators.

Mỗi request kiểm tra connection và quota. Số request introspection đồng thời và số giao dịch ghi MCP có giới hạn riêng. Dịch vụ khóa connection đang hoạt động trong giao dịch sửa draft, đồng bộ với thu hồi. Teacher chuyển draft chờ duyệt qua luồng review thông thường.

## Database và vận hành

- Role migration sở hữu đối tượng. Dùng role này hoặc một role vận hành được cấp quyền tương ứng để chạy lệnh bootstrap (`INSERT` vào `admin_accounts`) và đổi mật khẩu (`UPDATE` cột `password_hash`). Laravel kiểm tra dấu vân tay của mật khẩu khi đọc phiên, nên phiên cũ hết hiệu lực sau khi đổi hash. Role runtime cần `USAGE` trên schema và các sequence ứng dụng, quyền đọc các bảng mà service dùng và ba view kết quả. Cấp `INSERT, UPDATE` trên `questions`, `question_versions`, `exams`, `exam_versions`, `exam_attempts`, `attempt_answers`. Cấp `INSERT` trên `question_options`, `import_batches`, `join_receipts`. Cấp `INSERT, UPDATE, DELETE` trên `exam_questions`, `sessions`, `cache`, `cache_locks`.
- Khi bật Atlas Connect cục bộ, role runtime cần `SELECT, INSERT, UPDATE` trên `mcp_connections` và `SELECT, INSERT` trên `mcp_credentials`. Probe production kiểm tra tên các đối tượng readiness bằng role runtime. Cấp quyền với vai trò migration và kiểm tra role runtime không sở hữu bảng, không có quyền tạo schema object hoặc `TRUNCATE`.
- `/healthz` chạy trước web middleware. `/readyz` kiểm tra kết nối và đối tượng schema trong hai giây. Bật `ATLAS_LOCAL_METRICS=true` để scrape số lượng request, lỗi, histogram độ trễ, số lượt thi đang mở và số kết nối PostgreSQL qua loopback. Các nhóm độ trễ là loại thao tác cố định, không chứa ID lượt, tên người thi hoặc IP.
- Working directory chứa `resources/views` và `public/build`. Nginx kết thúc TLS và chuyển HTTP qua loopback. `ATLAS_TRUST_LOCAL_PROXY=true` chỉ tin forwarding headers từ loopback. Bản sao lưu được phục hồi vào một database riêng để kiểm tra schema và dữ liệu trước khi đưa vào quy trình vận hành.
