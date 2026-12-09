# Atlas Quizz

Atlas Quizz là nền tảng thi trắc nghiệm nội bộ trên Laravel Rust, PostgreSQL và React Inertia. Giáo viên quản lý ngân hàng câu hỏi, nhập đề từ TXT, duyệt, xuất bản và chia sẻ bằng link hoặc mã QR. Người thi nhập tên, làm bài trên trình duyệt và xem kết quả riêng của mình. Giáo viên theo dõi lượt làm và xếp hạng theo phiên bản đề. Yêu cầu đầy đủ nằm trong [Master Prompt](ATLAS_QUIZZ_MASTER_PROMPT.md).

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

Mở http://127.0.0.1:8000/ và dùng nút **Quản trị**. Chọn **Nhập TXT** để xem mẫu, kiểm tra nội dung và gửi đề vào **Chờ duyệt**. Sau khi duyệt, mở **Đề thi** để chia sẻ link hoặc đóng đề khi cần. Dùng **Kết quả** trong trang phiên bản đề để xem tiến độ người thi. `GET /healthz` kiểm tra tiến trình. `GET /readyz` kiểm tra kết nối và schema PostgreSQL. Dùng `npm run dev` sau khi migrate để chạy Vite và Rust với theo dõi thay đổi.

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

Để chạy luồng trình duyệt trên database fixture, chạy binary với asset đã build, rồi đặt `ATLAS_BROWSER_TEST_URL`, `ATLAS_BROWSER_TEST_USER`, `ATLAS_BROWSER_TEST_PASSWORD` và chạy `python tests/browser_smoke.py` với Python `playwright==1.49.1` đã cài Chromium. CI chạy smoke Chromium và MCP, sau đó đóng gói artifact Linux gồm binary, views và asset build.

## Binary Linux và asset

Build bằng cargo build --locked --release và npm ci && npm run build. Chạy target/release/atlas-quizz với thư mục làm việc chứa resources/views, public/build và cấu hình môi trường. Reverse proxy HTTPS phục vụ trang Inertia, asset và endpoint chung origin. Giữ Host khớp hostname trong APP_URL khi proxy và khi probe trực tiếp qua loopback. Dùng APP_ENV=production, APP_DEBUG=false, APP_URL=https://<hostname> và APP_KEY riêng qua secret của môi trường. Giữ binary trên loopback khi reverse proxy chạy cùng máy.

Chạy `atlas-quizz migrate --force` với role migration trước khi khởi động binary mới. Dùng role runtime riêng theo [quyền PostgreSQL](docs/ARCHITECTURE.md#database-và-vận-hành). Với Nginx trên cùng máy, dùng [cấu hình proxy](infrastructure/nginx/atlas-quizz.conf) trong virtual host HTTPS và bật `ATLAS_TRUST_LOCAL_PROXY=true`. `ATLAS_LOCAL_METRICS=true` bật `/metrics` cho scrape qua loopback. Kết quả kiểm tra nằm trong [báo cáo tiến độ](docs/PROGRESS.md).

## Triển khai theo đợt bằng Ansible

Bộ lệnh `./atlas` chạy trên một VPS Linux từ thư mục repo. Cần Python 3.12 trở lên, `ansible-core`, Docker Compose và quyền dùng Docker. Môi trường kiểm thử dùng Ubuntu 24.04 và `ansible-core 2.20.12`. Cài Ansible một lần bằng các lệnh sau nếu máy chưa có `ansible-playbook`. [Tài liệu Ansible](https://docs.ansible.com/projects/ansible/latest/user_guide/playbooks_intro.html)

```bash
python3 -m venv .atlas-artifacts/ansible
.atlas-artifacts/ansible/bin/python -m pip install ansible-core==2.20.12
export PATH="$PWD/.atlas-artifacts/ansible/bin:$PATH"
```

```bash
./atlas deploy
./atlas teacher
./atlas backup
./atlas publish
./atlas cleanup
./atlas restore backups/ten-ban-sao.tar.gz
```

- `deploy` ưu tiên image Atlas Quizz ở `ghcr.io/anpham120/atlas-quizz`, dùng digest của image tải được để chạy ứng dụng và migration. Cấu hình Docker Compose giữ PostgreSQL trong volume riêng. Runbook kiểm tra `/readyz` và trang đăng nhập sau khởi động.
- Khi image thiếu hoặc không chạy được, runbook dùng Dockerfile chung để build image từ các tệp Git cần thiết trên VPS. Build dùng builder tạm. Có thể chỉ định `atlas_release_bundle` hoặc truyền `./atlas deploy atlas-quizz-linux.tar.gz` để dùng gói binary làm đầu vào dự phòng sau khi thử registry.
- `teacher` hỏi tên và mật khẩu qua terminal cho cơ sở dữ liệu mới. Bản phục hồi đã có tài khoản giáo viên từ dữ liệu gốc.
- `backup` lưu một tệp `.tar.gz` trong `backups/`. Tệp chứa dữ liệu PostgreSQL, khóa ứng dụng cần cho phiên thi và checksum. Thư mục có quyền `0700`, tệp có quyền `0600` và đường dẫn được Git bỏ qua.
- `publish` đưa chính image dự phòng đang chạy lên registry dưới tag gắn với ID image và lưu digest đã xác minh. Dùng digest này làm `atlas_image` khi triển khai mới hoặc chạy `restore` với bản sao do `cleanup` tạo.
- `cleanup` tải lại image từ registry và so ID với image đang dùng trước khi dừng ứng dụng. Sau khi lưu tệp sao lưu cuối đã kiểm checksum trong `backups/`, lệnh xóa container, network, volume PostgreSQL và thư mục triển khai của instance. Nếu sao lưu lỗi, lệnh chạy lại ứng dụng nếu nó đang chạy trước đó. Tệp sao lưu và cache image có thể dùng lại cho lần triển khai tiếp.
- `restore` kiểm checksum, phục hồi vào PostgreSQL của một instance trống và ưu tiên digest đã lưu trong bản sao tạo bởi `cleanup`. Dùng lại cùng tên instance và địa chỉ HTTPS để tiếp tục sử dụng liên kết và cookie đã cấp cho trình duyệt.

Ứng dụng lắng nghe mặc định tại `127.0.0.1:18025` và PostgreSQL tại `127.0.0.1:55433` trên VPS. Có thể dùng SSH port forwarding để truy cập nội bộ. Với HTTPS, cấu hình reverse proxy trỏ đến cổng ứng dụng và truyền `Host`, `X-Forwarded-Proto` như [mẫu Nginx](infrastructure/nginx/atlas-quizz.conf). Đặt `ATLAS_APP_URL=https://ten-mien` khi triển khai. Có thể dùng `ATLAS_INSTANCE`, `ATLAS_APP_PORT` và `ATLAS_DB_PORT` để chạy một instance thử riêng. Dùng lại cùng thư mục repo và `ATLAS_INSTANCE` khi chạy `backup`, `cleanup` hoặc `restore`. Bản staging đã cài thủ công dùng tài nguyên riêng.

### Image trên GHCR

GitHub Actions build image và xuất bản theo định danh của mã nguồn build. Runbook mặc định chọn tag tương ứng mã nguồn đang checkout. Có thể đặt `atlas_image` trong inventory thành một tag hoặc digest đã xuất bản. Dùng digest để ghim đúng bản khi chuyển VPS. [Gói Atlas Quizz trên GitHub](https://github.com/users/Anpham120/packages/container/package/atlas-quizz)

GHCR tạo gói mới ở chế độ riêng tư. Trên máy chạy Ansible, đặt tên tài khoản và nhập PAT classic có quyền `read:packages` để triển khai, phục hồi hoặc dọn máy. Thao tác `publish` cho image dự phòng cần `write:packages`. Runbook dùng cấu hình đăng nhập tạm. [Tài liệu quyền truy cập GHCR](https://docs.github.com/en/packages/working-with-a-github-packages-registry/working-with-the-container-registry)

```bash
export ATLAS_GHCR_USER=Anpham120
read -rs ATLAS_GHCR_TOKEN
export ATLAS_GHCR_TOKEN
```

### Triển khai từ máy cá nhân

Clone repo trên máy cá nhân có Git, Python, Ansible và SSH client. Với Windows, chạy Git và Ansible trong WSL. VPS đích là Ubuntu 24.04 với một tài khoản SSH có quyền `sudo`. Mỗi inventory chứa một VPS trong nhóm `atlas_vps`. Điền `ansible_host` bằng địa chỉ VPS và điều chỉnh tài khoản, cổng, đường dẫn khóa SSH nếu khác mẫu. [Yêu cầu của máy điều khiển Ansible](https://docs.ansible.com/projects/ansible/latest/installation_guide/intro_installation.html)

```bash
git clone --branch staging/atlas-load https://github.com/Anpham120/Atlas-Quizz.git
cd Atlas-Quizz
cp infrastructure/ansible/inventory.example.yml infrastructure/ansible/inventory.local.yml
# Sửa IP, tài khoản và đường dẫn khóa SSH trong inventory.local.yml.
ansible-playbook -i infrastructure/ansible/inventory.local.yml infrastructure/ansible/runbook.yml
```

Đối chiếu fingerprint của VPS với thông tin từ nhà cung cấp khi Ansible hỏi xác nhận host key lần đầu.

Runbook tự cài Python nếu thiếu, Docker Engine, Compose v2 và công cụ tạo tài khoản giáo viên qua SSH. VPS kéo image đã xuất bản từ GHCR. Khi cần build dự phòng, runbook chuyển các tệp build từ commit đang checkout hoặc gói `atlas_release_bundle` đã chỉ định. Ứng dụng chạy từ image trong cả hai trường hợp. Runbook khởi động PostgreSQL, chạy migration và nghiệm thu ứng dụng trước khi ghi nhận bản triển khai. Thêm `--ask-become-pass` nếu `sudo` yêu cầu mật khẩu. [Gói Docker trên Ubuntu 24.04](https://packages.ubuntu.com/search?keywords=docker&suite=noble)

Khi build dự phòng, runbook cài Docker Buildx trên VPS nếu thiếu. Dùng `atlas_build_jobs` trong inventory để giới hạn số tác vụ biên dịch Rust đồng thời.

Mặc định truy cập bằng SSH tunnel. Thay cổng, khóa và tên máy bằng thông tin trong inventory.

```bash
ssh -N -L 18025:127.0.0.1:18025 -p 22 -i ~/.ssh/id_ed25519 ubuntu@192.0.2.25
```

Mở `http://127.0.0.1:18025`. Khi dùng tên miền công khai, đặt `atlas_target_url` thành địa chỉ HTTPS và cấu hình reverse proxy như mẫu Nginx ở trên.

```bash
ansible-playbook -i infrastructure/ansible/inventory.local.yml infrastructure/ansible/runbook.yml -e atlas_action=teacher
ansible-playbook -i infrastructure/ansible/inventory.local.yml infrastructure/ansible/runbook.yml -e atlas_action=backup
ansible-playbook -i infrastructure/ansible/inventory.local.yml infrastructure/ansible/runbook.yml -e atlas_action=publish
ansible-playbook -i infrastructure/ansible/inventory.local.yml infrastructure/ansible/runbook.yml -e atlas_action=cleanup
ansible-playbook -i infrastructure/ansible/inventory.local.yml infrastructure/ansible/runbook.yml -e atlas_action=restore -e atlas_snapshot_file=backups/ten-ban-sao.tar.gz
```

Với SSH, `backup` và `cleanup` chuyển tệp về `backups/` trong repo trên máy điều khiển. `cleanup` xác minh image trên registry rồi khóa dữ liệu để chụp bản sao cuối. Volume được xóa sau khi tệp đã được lưu và kiểm checksum truyền trên máy điều khiển. Tệp cuối chứa digest image để `restore` chọn đúng bản. Dùng cùng tên instance khi đổi IP hoặc chuyển sang VPS mới để phục hồi cookie của ứng dụng trên cùng tên miền.

## Tài khoản giáo viên trên staging

Mở [Quản trị Atlas Quizz](https://quizz.atlasplatform12.tech/admin) và đăng nhập bằng tài khoản giáo viên. Môi trường staging hiện dùng tên đăng nhập `atlas-stage-teacher`.

Người vận hành có quyền `sudo` trên VPS có thể đặt lại mật khẩu từ terminal. Lệnh hỏi mật khẩu hai lần bằng chế độ nhập ẩn và thu hồi các phiên giáo viên đang đăng nhập. Dữ liệu đề và lượt thi được giữ nguyên.

```bash
sudo bash -c '
    set -e
    cd /opt/atlas-quizz-staging/current
    set -a
    . /etc/atlas-quizz-staging/service.env
    set +a
    export DATABASE_URL="$(cat /etc/atlas-quizz-staging/migration-url)"
    exec ./atlas-quizz atlas:teacher-password
'
```

## Sao lưu PostgreSQL trên staging

Timer systemd chạy hằng ngày từ 20:00 đến 20:15 UTC. Mỗi lần chạy lưu một thư mục mới trong `/var/backups/atlas-quizz-staging`, gồm dump định dạng custom và checksum SHA-256. Thư mục có quyền `0700` và các file có quyền `0600`. [Script sao lưu](infrastructure/postgres/backup.sh)

```bash
sudo install -D -m 0700 infrastructure/postgres/backup.sh /usr/local/libexec/atlas-quizz-postgres-backup
sudo install -m 0644 infrastructure/systemd/atlas-quizz-staging-backup.{service,timer} /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now atlas-quizz-staging-backup.timer
sudo systemctl start atlas-quizz-staging-backup.service
sudo journalctl -u atlas-quizz-staging-backup.service -n 10 --no-pager
```

Để diễn tập phục hồi, chọn thư mục snapshot đã tạo và tạo một database trống trên một instance PostgreSQL riêng. Kiểm checksum bằng `sha256sum --check database.dump.sha256` trong thư mục snapshot, sau đó phục hồi bằng `pg_restore --single-transaction --no-owner --no-privileges --dbname=atlas_quizz_drill database.dump`. Đối chiếu đề, lượt thi, đáp án và view điểm trước khi sử dụng bản phục hồi. Giữ APP_KEY và cấu hình cấp quyền của môi trường trong kho bí mật riêng để phục hồi ứng dụng. [Tài liệu pg_dump](https://www.postgresql.org/docs/17/app-pgdump.html) · [Tài liệu pg_restore](https://www.postgresql.org/docs/17/app-pgrestore.html)

### Bản sao mã hóa trong GitHub

Bản sao mới nhất nằm ở nhánh `backups/staging` tại `latest.tar.gz.age`. Lịch sử nhánh giữ các bản trước. Tệp chứa dump, APP_KEY và checksum bên trong lớp mã hóa age. GitHub Actions dùng khóa riêng từ secret `ATLAS_STAGING_BACKUP_AGE_IDENTITY` để thử phục hồi trên runner tạm. Giữ một bản khóa riêng ngoài VPS để có thể tự phục hồi. [Nhánh sao lưu](https://github.com/Anpham120/Atlas-Quizz/tree/backups/staging)

Từ máy cá nhân, chạy playbook để nhận bản dump mới nhất đã hoàn tất về `backups/`. Cần inventory trỏ tới VPS staging và quyền `sudo` trên VPS. Chạy lệnh thứ hai với đúng tên tệp trả về và tệp recipient công khai để cập nhật nhánh sao lưu.

```bash
ansible-playbook -i infrastructure/ansible/inventory.local.yml infrastructure/ansible/staging-backup.yml
bash infrastructure/postgres/publish-backup.sh backups/ten-ban-sao.tar.gz ~/.config/atlas-quizz/staging-backup.recipient
```

Trên VPS staging hiện tại, lệnh sau tạo dump mới, mã hóa và cập nhật nhánh GitHub trong một lần chạy. Tài khoản chạy lệnh cần quyền `sudo` và quyền push repo.

```bash
bash infrastructure/postgres/publish-backup.sh --staging ~/.config/atlas-quizz/staging-backup.recipient
```

Để lấy bản GitHub về và giải mã trên một máy mới, dùng khóa age đã lưu riêng. Tệp `.tar.gz` đầu ra dùng được với lệnh `restore` ở phần Ansible.

```bash
umask 077
mkdir -m 700 -p backups
git fetch origin backups/staging
git show FETCH_HEAD:latest.tar.gz.age > backups/latest.tar.gz.age
git show FETCH_HEAD:latest.tar.gz.age.sha256 > backups/latest.tar.gz.age.sha256
(cd backups && sha256sum --check latest.tar.gz.age.sha256)
age --decrypt --identity ~/.config/atlas-quizz/staging-backup.agekey \
    --output backups/staging-restored.tar.gz backups/latest.tar.gz.age
```

## Kiểm thử tải trên staging

Xuất bản một đề fixture có ít nhất sáu câu, đặt đáp án đúng ở B trong các câu đầu dùng cho fixture và dùng chế độ phản hồi tức thì cho lượt kiểm tra xác nhận. Chạy từ máy phát tải độc lập với VPS, với URL HTTPS staging đã được cấp phép và short code của đề fixture.

```bash
export ATLAS_STAGING_URL=https://staging.example.invalid
export ATLAS_STAGING_CODE=REPLACE_ME
export ATLAS_ALLOW_LOAD=staging
k6 run load-tests/exam.js
```

Mặc định script mở 100 lượt. Dùng `ATLAS_WORKLOAD` để chọn tình huống riêng và `ATLAS_VUS` để đặt số người thi mô phỏng.

- `password` dùng đề có mật khẩu và đọc mật khẩu từ `ATLAS_EXAM_PASSWORD`. Workflow dùng 2 người thi để đo với giới hạn hai tác vụ xác minh mật khẩu chạy đồng thời của ứng dụng.
- `spike` cho 100 lượt bắt đầu nộp trong cùng cửa sổ hai giây.
- `timeout` dùng đề một phút. Fixture cần thêm ít nhất một câu bỏ trống để kiểm tra lưu sau hạn. Workflow dùng 10 người thi.
- `reconnect` cho 100 lượt tạm ngưng sau lần lưu đầu, tải lại đáp án, gửi thử một bản sửa xung đột và tiếp tục làm bài.

[Workflow kiểm thử tải](.github/workflows/staging-load.yml) chạy k6 trên runner GitHub-hosted, tách khỏi VPS. Cấu hình URL và mã đề chuẩn bằng `ATLAS_QUIZZ_STAGING_URL` và `ATLAS_QUIZZ_STAGING_CODE` trong GitHub Actions Secrets. Bộ tình huống riêng cần thêm mã đề `ATLAS_QUIZZ_PASSWORD_CODE`, `ATLAS_QUIZZ_TIMEOUT_CODE` và mật khẩu fixture `ATLAS_QUIZZ_EXAM_PASSWORD`. Trên nhánh `staging/atlas-load`, push với `[run staging load]` chạy bài tải chuẩn, còn `[run staging scenarios]` chạy bốn tình huống riêng.

Dùng ID lần chạy để đối chiếu lượt thi trong PostgreSQL. Ghi cấu hình VPS, vùng máy tải, fixture, số lượt chốt, tỷ lệ lỗi và p50/p95/p99, gồm độ trễ riêng cho vào đề, tải câu, lưu, xác nhận và nộp bài. Kết quả trên VPS nằm trong [báo cáo tiến độ](docs/PROGRESS.md).

## Atlas Connect

Chạy ứng dụng trên loopback với `APP_ENV=local` và `ATLAS_LOCAL_MCP=true` nếu cần smoke test bằng credential cục bộ. Trong **Atlas Connect**, chọn quyền và sao chép token sau khi tạo. Client truyền token Bearer tới `http://127.0.0.1:8000/mcp`. Smoke test dùng `mcp==1.26.0` và `python tests/mcp_smoke.py` với `ATLAS_MCP_TEST_URL`, `ATLAS_MCP_TEST_USER` và `ATLAS_MCP_TEST_PASSWORD` từ database fixture.

### Kết nối OAuth qua HTTPS

Keycloak 26.8.0 cấp token Authorization Code + PKCE S256 cho client đã đăng ký. Dùng tính năng Resource Indicators thử nghiệm của Keycloak để ràng buộc token với URL HTTPS `/mcp`. Atlas kiểm tra issuer, audience, hạn dùng và trạng thái token qua introspection RFC 7662, rồi áp dụng quyền theo kết nối đã được giáo viên cấp. [Hướng dẫn tích hợp MCP của Keycloak](https://github.com/keycloak/keycloak/blob/26.8.0/docs/guides/securing-apps/mcp-authz-server.adoc) · [Đặc tả MCP Authorization](https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization)

1. Tạo một secret mạnh cho `ATLAS_MCP_INTROSPECTION_SECRET` và đăng ký chính xác redirect URI của client. Chạy `python3 infrastructure/oauth/realm.py --resource https://quizz.example.com/mcp --client-id atlas-client --redirect-uri http://127.0.0.1:18184/callback --output /duong-dan-rieng/realm.json`. Cấp quyền đọc tệp cho container Keycloak bên trong thư mục riêng lẻ có quyền `0700`.
2. Đặt `ATLAS_OAUTH_HOSTNAME=https://quizz.example.com/atlas-oauth`, `ATLAS_OAUTH_IMPORT_FILE` là đường dẫn tuyệt đối tới `realm.json` và `ATLAS_OAUTH_DB_PASSWORD` là mật khẩu riêng. Chạy `docker compose --env-file /duong-dan-rieng/issuer.env -f infrastructure/oauth/compose.yml up -d`. Dùng `kcadm.sh` trong container để quản trị người dùng, tránh công khai giao diện quản trị Keycloak.
3. Cấu hình hai template Nginx trong `infrastructure/nginx/atlas-connect*.conf`. Dùng hostname HTTPS làm `APP_URL`. Đặt `ATLAS_MCP_OAUTH_ISSUER` thành `https://quizz.example.com/atlas-oauth/realms/atlas-connect`, URL introspection thành issuer cộng `/protocol/openid-connect/token/introspect` và cấp secret đã tạo. Với Ansible, đặt hai URL trong inventory và secret trong môi trường máy điều khiển.
4. Trong **Atlas Connect**, cấp quyền cho đúng cặp `sub` và `client_id` của tài khoản đã đăng ký. Client dùng endpoint `https://quizz.example.com/mcp`. Giáo viên thu hồi từng kết nối trong cùng trang. Các scope hỗ trợ là `drafts:read`, `drafts:write` và `drafts:submit`.

Chạy `tests/mcp_oauth_smoke.py` với Python MCP SDK 1.26.0 và Playwright 1.49.1 trên fixture riêng. Cần `ATLAS_MCP_OAUTH_RESOURCE`, `ATLAS_MCP_OAUTH_CLIENT_ID`, `ATLAS_MCP_OAUTH_REDIRECT`, một cặp danh tính thử `ATLAS_MCP_OAUTH_USER` và `ATLAS_MCP_OAUTH_OTHER` kèm subject và mật khẩu, cùng tài khoản giáo viên thử. Script dùng redirect IPv4 loopback cho callback OAuth.
