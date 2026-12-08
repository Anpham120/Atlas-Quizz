# Kiến trúc Atlas Quizz

Atlas Quizz là modular monolith trên Laravel Rust, Axum và Tokio. Binary Linux phục vụ HTML Inertia, asset Vite và JSON trên cùng origin. React và TypeScript chạy trên trình duyệt. PostgreSQL giữ session và dữ liệu ứng dụng. Nginx và Cloudflare là các lớp ở biên theo môi trường triển khai.

## Ranh giới Phase 0 và Phase 1

- Dùng convention từ skeleton Laravel Rust v0.2.0 cho cấu hình, route, console và migrations.
- Giữ version câu hỏi và đề thi bất biến sau khi seal/publish. Dùng khóa hàng cha cho giao dịch đổi version và nguồn thời gian PostgreSQL cho hạn làm bài.
- Tách dữ liệu xác thực quản trị và credential lượt thi. Các view kết quả chỉ phục vụ service nội bộ.
- Tách liveness của tiến trình và readiness của PostgreSQL.
- MCP là adapter Phase 7 dùng chung application services. Technical spike kiểm tra điểm ghép route và runtime. OAuth và client thật thuộc Phase 7.

## API của Laravel Rust 0.2.0

Laravel Rust 0.2.0 cung cấp guard và database session. Hash tích hợp dùng bcrypt nên cần kết hợp kiểm tra Argon2id với API đăng nhập session. Migration PostgreSQL của framework quản lý transaction, vì vậy phần SQL nhúng phải bỏ BEGIN/COMMIT ngoài cùng.

Nguồn phiên bản và API [skeleton v0.2.0](https://github.com/laravel/rust/tree/v0.2.0), [framework v0.2.0](https://github.com/laravel/rust-framework/tree/v0.2.0), [tài liệu cài đặt Laravel Rust](https://laravel.com/rust/docs/installation).

## Quyết định Phase 1

### Schema và phiên đăng nhập

Migration Rust gọi SQL của Phụ lục A qua AnyTransaction và unprepared để PostgreSQL thực thi cả PL/pgSQL trong giao dịch migration. Giữ BIGINT IDENTITY cho domain, SMALLINT cho admin singleton, TIMESTAMPTZ cho thời gian và composite FK cho con trỏ version. Guard của exam_questions chặn thêm hai version của cùng câu hỏi khi sửa draft, song song với kiểm tra lúc duyệt. Test đồng thời chạy với isolation READ COMMITTED mặc định của PostgreSQL.

Bảng sessions do Laravel quản lý thay cho admin_sessions tham chiếu. Session payload được mã hóa, cookie HttpOnly, SameSite=Lax mặc định, Secure ở production. Guard Laravel tìm admin qua bảng admin_accounts và kiểm tra dấu vân tay hash của session. Khi đăng nhập, service kiểm tra Argon2id trước khi gọi Auth::login. Khi đăng xuất, Laravel xóa session cũ và thay ID, CSRF token. Login có giới hạn theo IP và giới hạn chung qua PostgreSQL cache, với tối đa hai tác vụ Argon2id chạy đồng thời trong một process.

### Database và vận hành

- Role migration sở hữu bảng, view và trigger. Chạy lệnh bootstrap bằng role có quyền INSERT admin_accounts. Role chạy ứng dụng Phase 1 cần USAGE trên schema, SELECT trên admin_accounts, questions, exam_versions, exams, exam_attempts và quyền SELECT/INSERT/UPDATE/DELETE trên sessions, cache và cache_locks. Giữ quyền bổ sung của các phase sau theo truy vấn thực tế.
- /healthz chạy trước web middleware. /readyz dùng query có hạn 2 giây và kiểm tra các bảng cùng view chính của schema bằng kết nối runtime. Session và bộ giới hạn đăng nhập dùng PostgreSQL cùng instance.
- Deploy đặt working directory chứa resources/views và public/build. Dùng HTTPS qua reverse proxy và khai báo đúng proxy tin cậy để limiter nhận địa chỉ client. Binary đã chạy được trên Ubuntu 24.04.4 x86_64. Các phép đo tải 100 người, backup/restore và cấu hình staging theo Phase 6.
