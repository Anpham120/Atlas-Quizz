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

## Phase 2 — Ngân hàng câu hỏi và nhập TXT

- [x] Tạo, sửa theo phiên bản, tìm kiếm, phân trang và lưu trữ câu hỏi.
- [x] Phân tích TXT, preview Markdown/math, báo lỗi theo dòng, nhập theo lô và hàng chờ duyệt.
- [x] Kiểm thử fixture, retry, xung đột, rollback lô và giao diện Chromium.

## Phase 3 — Xuất bản

- [x] Cài đặt đề, biên tập khi duyệt, từ chối và xuất bản trong giao dịch.
- [x] Short link ổn định, QR, danh sách và trang chi tiết công khai.
- [x] Join idempotent, mật khẩu tùy chọn, khóa phiên bằng cookie và test PostgreSQL.

## Phase 4 — Làm bài

- [x] Lưu theo revision, đồng bộ lại khi kết nối trở lại và khóa đáp án đã xác nhận.
- [x] Hết giờ do PostgreSQL quyết định, tác vụ định kỳ và nộp idempotent.
- [x] Kiểm thử HTTP, PostgreSQL và Chromium cho hai chế độ phản hồi.

## Phase 5 — Kết quả

- [x] Xem từng câu, lọc kết quả, bảng xếp hạng cùng phiên bản.
- [x] Giám sát Teacher với heartbeat/polling và trạng thái kết nối.
- [x] Kiểm thử bảo mật phạm vi truy cập, dữ liệu và giao diện.

## Phase 6 — Vận hành

- [x] Kiểm tra staging cục bộ Linux sau Nginx/TLS và phục hồi backup PostgreSQL vào database riêng.
- [x] Chạy regression PostgreSQL, bổ sung endpoint metrics cục bộ và kịch bản k6.
- [x] Chạy workload 100 người từ GitHub-hosted runner trên HTTPS staging. Đối chiếu độ trễ, lỗi và tính toàn vẹn với PostgreSQL.
- [x] Ghi nhận một bài tải chuẩn 100 người có p95 đầu cuối dưới 300 ms trên staging một tiến trình.
- [x] Đo riêng xác minh mật khẩu với hai lượt đồng thời trên staging.
- [x] Kiểm tra đề tự chốt khi hết giờ và từ chối chọn thêm sau hạn với 10 lượt đồng thời.
- [x] Kiểm tra tính toàn vẹn khi 100 lượt nộp dồn và khi 100 lượt tải lại sau gián đoạn.
- [x] Giữ p95 đầu cuối trong ngưỡng 300 ms qua các bài tải chuẩn, nộp dồn và kết nối lại trên release `6148e12`.
- [x] Đo thời gian tiến trình khởi động lại và phản hồi trang đề đầu tiên qua HTTPS staging.
- [x] Đo nhập tám lô 25 câu khi chạy riêng và khi 100 lượt thi đang hoạt động. Đối chiếu bản nháp, receipt và kết quả trong PostgreSQL.
- [x] Xác minh deploy và rollback binary trên staging bằng `/readyz` qua HTTPS.
- [x] Đã kiểm chứng sao lưu hằng ngày và bản sao mã hóa ngoài VPS, sau đó gỡ bỏ ngày 09/12/2026 vì dự án chỉ chạy khi cần và không lưu đề dài hạn.

## Phase 7 — Atlas Connect

- [x] Adapter Streamable HTTP loopback với credential theo kết nối, phạm vi quyền và thu hồi.
- [x] Luồng tạo nháp, kiểm tra, nhập lô và gửi duyệt bằng Python MCP SDK chính thức trên loopback.
- [x] Tích hợp issuer OAuth 2.1 với PKCE, kiểm thử MCP SDK qua HTTPS staging và đo 100 lượt thi đồng thời với 8 lô nhập MCP.

## Phase 8 — Triển khai dùng xong là xóa

- [x] CI chạy trên mọi nhánh: test, build image lên GHCR, triển khai thử bằng Ansible, thu hồi, rồi gắn tag nhánh và `latest` cho `main`.
- [x] Runbook dựng máy chủ Ubuntu 24.04 mới, ưu tiên image `latest`, build từ mã nguồn và đẩy lên GHCR khi mọi image đều lỗi.
- [x] HTTPS tự động bằng Caddy khi có tên miền và tạo sẵn tài khoản giáo viên.
- [x] Lệnh thu hồi không sao lưu, xóa toàn bộ container, volume, image, cấu hình và thư mục quản lý.
