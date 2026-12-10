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

Để chạy luồng trình duyệt trên database fixture, chạy binary với asset đã build, rồi đặt `ATLAS_BROWSER_TEST_URL`, `ATLAS_BROWSER_TEST_USER`, `ATLAS_BROWSER_TEST_PASSWORD` và chạy `python tests/browser_smoke.py` với Python `playwright==1.49.1` đã cài Chromium. CI chạy smoke Chromium và MCP trước khi build image.

## Binary Linux và asset

Build bằng cargo build --locked --release và npm ci && npm run build. Chạy target/release/atlas-quizz với thư mục làm việc chứa resources/views, public/build và cấu hình môi trường. Reverse proxy HTTPS phục vụ trang Inertia, asset và endpoint chung origin. Giữ Host khớp hostname trong APP_URL khi proxy và khi probe trực tiếp qua loopback. Dùng APP_ENV=production, APP_DEBUG=false, APP_URL=https://<hostname> và APP_KEY riêng qua secret của môi trường. Giữ binary trên loopback khi reverse proxy chạy cùng máy.

Chạy `atlas-quizz migrate --force` với role migration trước khi khởi động binary mới. Dùng role runtime riêng theo [quyền PostgreSQL](docs/ARCHITECTURE.md#database-và-vận-hành). Với Nginx trên cùng máy, dùng [cấu hình proxy](infrastructure/nginx/atlas-quizz.conf) trong virtual host HTTPS và bật `ATLAS_TRUST_LOCAL_PROXY=true`. `ATLAS_LOCAL_METRICS=true` bật `/metrics` cho scrape qua loopback. Kết quả kiểm tra nằm trong [báo cáo tiến độ](docs/PROGRESS.md).

## Triển khai bằng Ansible

Mỗi lần push nhánh, CI kiểm thử rồi đẩy image lên GHCR. Chỉ image đã triển khai thử thành công trên `main` mới được gắn `latest`. Runbook dựng máy chủ từ `latest`, lùi dần sang các image khác, và chỉ build từ mã nguồn khi tất cả đều lỗi. Thu hồi xóa sạch, không sao lưu.

```mermaid
flowchart LR
    subgraph CI["CI trên GitHub, mỗi lần push nhánh"]
        A[Push nhánh] --> B[Kiểm thử] --> C[Build image src-…] --> D[Deploy thử rồi thu hồi] --> E[Gắn tag nhánh, latest]
    end
    C -- đẩy --> G[(GHCR)]
    E -- gắn tag --> G
    subgraph RB["Runbook trên máy chủ: dừng ở image đầu tiên chạy được"]
        R1[1. latest] -- lỗi --> R2[2. Image CI cùng mã nguồn] -- lỗi --> R3[3. Bản dự phòng đã đẩy] -- lỗi --> R4[4. Tự build từ mã nguồn]
    end
    G -- kéo --> R1
    G --> R2
    G --> R3
    R4 -- đẩy bản build --> G
```

Bản tự build được đẩy lại GHCR, nên lần triển khai sau dùng nó ở bước 3 thay vì build lại.

### Chuẩn bị máy điều khiển

Máy điều khiển là máy chạy lệnh Ansible, thường là máy cá nhân. Máy cần Linux, macOS hoặc WSL trên Windows, có Git, Python 3.12 trở lên và SSH client.

```bash
git clone https://github.com/Anpham120/Atlas-Quizz.git
cd Atlas-Quizz
python3 -m venv ~/.venvs/atlas-ansible
~/.venvs/atlas-ansible/bin/pip install ansible-core==2.20.12
export PATH="$HOME/.venvs/atlas-ansible/bin:$PATH"
ansible-playbook --version
```

Để runbook đẩy được bản build dự phòng lên GHCR, đăng nhập `gh` CLI và cấp quyền `write:packages` một lần. Runbook lấy token từ `ATLAS_GHCR_TOKEN` nếu có, không thì dùng `gh auth token`. Thiếu token thì ứng dụng vẫn chạy, chỉ là bản build không được lưu lên GHCR.

```bash
gh auth login
gh auth refresh -h github.com -s write:packages
```

Bản build dự phòng lấy mã nguồn từ commit đang checkout. Thay đổi chưa commit sẽ không được đưa lên máy chủ.

### Chuẩn bị máy chủ

Máy chủ là Ubuntu 24.04 LTS mới cài, không cần cài gì thêm. Runbook từ chối các bản Ubuntu khác và tự cài Python, Docker Engine và Compose v2.

- **Tài khoản SSH có quyền `sudo`.** Nếu `sudo` hỏi mật khẩu, thêm `-K` vào lệnh `ansible-playbook`.
- **Host key:** SSH thử một lần trước khi chạy runbook để xác nhận fingerprint với thông tin của nhà cung cấp: `ssh ubuntu@203.0.113.10 'sudo -n true && echo ok'`.
- **Kiến trúc CPU:** image trên GHCR chỉ có bản `linux/amd64`. Trên máy chủ ARM, runbook build từ mã nguồn. Bước build biên dịch Rust nên cần nhiều RAM hơn lúc chạy; nếu thiếu, giảm `atlas_build_jobs`.
- **Tên miền (nếu muốn mở công khai):** trỏ bản ghi A (và AAAA nếu có IPv6) về IP máy chủ trước khi chạy runbook. Mở cổng 80 và 443 trên tường lửa của nhà cung cấp. Caddy cần cả hai cổng để xin chứng chỉ Let's Encrypt.
- **Không có tên miền:** không cần mở thêm cổng nào. Ứng dụng chỉ nghe trên `127.0.0.1` của máy chủ và được truy cập qua SSH tunnel.

### Cấu hình inventory

Inventory khai báo đúng một máy chủ trong nhóm `atlas_vps`. Tạo bản riêng từ mẫu; tệp `inventory.local.yml` đã được Git bỏ qua nên không bị commit.

```bash
cp infrastructure/ansible/inventory.example.yml infrastructure/ansible/inventory.local.yml
```

Có tên miền: ứng dụng mở công khai qua HTTPS, Caddy tự xin chứng chỉ.

```yaml
atlas_vps:
  hosts:
    atlas:
      ansible_host: 203.0.113.10
      ansible_user: ubuntu
      ansible_port: 22
      ansible_ssh_private_key_file: ~/.ssh/id_ed25519
      atlas_target_url: https://quizz.example.com
      atlas_teacher_user: giaovien
```

Không có tên miền: bỏ `atlas_target_url`, ứng dụng nghe trên `127.0.0.1:18025` của máy chủ.

```yaml
atlas_vps:
  hosts:
    atlas:
      ansible_host: 203.0.113.10
      ansible_user: ubuntu
      ansible_ssh_private_key_file: ~/.ssh/id_ed25519
      atlas_teacher_user: giaovien
```

`atlas_target_url` phải có dạng `https://ten-mien`, chữ thường, không kèm cổng hay đường dẫn. Các biến khác có giá trị mặc định, xem [Tham chiếu nhanh](#tham-chiếu-nhanh).

### Khởi tạo

Một lệnh dựng toàn bộ trên máy chủ mới. Khi có image trên GHCR, lệnh xong trong khoảng 1–2 phút. Phải build từ mã nguồn thì mất khoảng 8 phút (đo trên VPS staging, 4 luồng biên dịch).

```bash
read -rs ATLAS_TEACHER_PASSWORD && export ATLAS_TEACHER_PASSWORD   # ít nhất 12 ký tự
ansible-playbook -i infrastructure/ansible/inventory.local.yml infrastructure/ansible/runbook.yml
```

Runbook làm lần lượt:

1. Kiểm tra Ubuntu 24.04, cài Python, Docker Engine, Compose v2 và bật Docker.
2. Tạo `/opt/atlas-quizz-managed` (quyền `0700`, chủ root) và sinh khóa ứng dụng cùng mật khẩu database riêng cho instance.
3. Thử từng image theo thứ tự ở sơ đồ trên. Mỗi lần thử: kéo image, kiểm tra binary, khởi động PostgreSQL, chạy migration, cấp quyền database theo tệp đi kèm image, khởi động ứng dụng, kiểm tra `/readyz` và trang đăng nhập, rồi bật Caddy nếu có tên miền.
4. Lần thử lỗi bị xóa sạch container và database trước khi sang image tiếp theo. Image đầu tiên chạy được thì dừng thử.
5. Tất cả đều lỗi: đóng gói mã nguồn của commit đang checkout, chuyển lên máy chủ, build image, chạy thử, rồi đẩy lên GHCR.
6. Ghi nhận cấu hình đã chạy được, tạo tài khoản giáo viên nếu chưa có, và kiểm tra HTTPS công khai trong tối đa khoảng 60 giây.

Dòng cuối báo kết quả, ví dụ `Atlas Quizz đã chạy với image ghcr.io/anpham120/atlas-quizz@sha256:… Mở https://quizz.example.com`. Chạy lại cùng lệnh trên máy đã triển khai là an toàn: dữ liệu được giữ và ứng dụng được cập nhật lên image mới nhất.

Trong log có thể có dòng `fatal:` ngay trước dòng `Chuyển sang phương án tiếp theo`. Đó là một lần thử image không thành công, đã được xử lý. Lệnh chỉ thất bại khi dòng `PLAY RECAP` báo `failed=1`.

### Truy cập ứng dụng

Trang quản trị nằm ở `/admin`. Người thi dùng liên kết hoặc mã QR của đề đã công bố.

- **Có tên miền:** mở `https://quizz.example.com/admin`.
- **Không có tên miền:** mở SSH tunnel rồi vào `http://127.0.0.1:18025/admin` trên máy cá nhân. Cách này chỉ dành cho người có quyền SSH, người thi không vào được.

```bash
ssh -N -L 18025:127.0.0.1:18025 -i ~/.ssh/id_ed25519 ubuntu@203.0.113.10
```

Mỗi instance có một tài khoản giáo viên. Thiếu `atlas_teacher_user` hoặc `ATLAS_TEACHER_PASSWORD` lúc khởi tạo thì runbook chỉ nhắc, không tạo tài khoản. Khi đó, tạo sau bằng lệnh dưới đây; lệnh hỏi tên, mật khẩu và mật khẩu nhập lại (ít nhất 12 ký tự). Instance đã có giáo viên thì lệnh không thay đổi gì.

```bash
ansible-playbook -i infrastructure/ansible/inventory.local.yml infrastructure/ansible/runbook.yml -e atlas_action=teacher
```

### Cập nhật phiên bản

Phiên bản mới đến máy chủ qua tag `latest`, và `latest` chỉ đổi khi một image đã chạy thử thành công trên `main`.

1. Tạo nhánh, sửa code, commit và push: `git switch -c feat/ten-thay-doi`, rồi `git push -u origin feat/ten-thay-doi`.
2. Chờ [CI](.github/workflows/ci.yml) đạt đủ các bước: test, build image, triển khai thử rồi thu hồi, gắn tag `branch-feat-ten-thay-doi`.
3. Mở pull request và merge vào `main`. CI trên `main` chạy lại và gắn `latest`.
4. Trên máy điều khiển: `git switch main && git pull`, rồi chạy lại lệnh khởi tạo. Dữ liệu đề và lượt thi được giữ; migration mới chạy tự động.

Nếu image mới đã chạy migration mà không khởi động được, runbook khôi phục cấu hình cũ và dừng lại. Khi đó, thu hồi rồi khởi tạo lại để bắt đầu từ database trống.

Muốn chạy thử image của một nhánh chưa merge, thêm `atlas_image_tag: branch-feat-ten-thay-doi` vào inventory. Tag nhánh dùng tên nhánh viết thường, ký tự ngoài chữ, số, `_`, `.` và `-` đổi thành `-`. Gọi tay workflow CI với `fallback=true` để kiểm tra thêm nhánh build từ mã nguồn.

### Thu hồi và chuyển máy chủ

Thu hồi xóa toàn bộ dữ liệu của instance mà không sao lưu, mất khoảng 15 giây. Chạy lại nhiều lần vẫn an toàn, kể cả khi instance đã bị xóa dở.

```bash
ansible-playbook -i infrastructure/ansible/inventory.local.yml infrastructure/ansible/runbook.yml -e atlas_action=cleanup
```

| Loại | Thu hồi | Giữ lại |
| --- | --- | --- |
| Container và network | Ứng dụng, PostgreSQL, Caddy | — |
| Dữ liệu | Volume PostgreSQL (đề, lượt thi, tài khoản), chứng chỉ HTTPS | — |
| Image | Atlas Quizz, `postgres:17.12`, `caddy:2.11.9`, builder còn sót | Image đang được container khác dùng |
| Cấu hình | Khóa ứng dụng, mật khẩu database, `/opt/atlas-quizz-managed` khi không còn instance nào | — |
| Hệ thống | — | Docker Engine, Compose v2, Python |
| GHCR | — | Mọi image đã đẩy lên registry |

Để chuyển sang máy chủ mới:

1. Thu hồi trên máy cũ. Nếu xóa luôn VPS cũ ở nhà cung cấp thì có thể bỏ qua bước này.
2. Nếu dùng tên miền, đổi bản ghi DNS sang IP máy chủ mới.
3. Sửa `ansible_host` (và `ansible_user` nếu khác) trong `inventory.local.yml`.
4. Chạy lệnh khởi tạo. Máy chủ mới bắt đầu với database trống; đề cần được nhập lại từ tệp TXT.

### Xử lý sự cố

Hầu hết lỗi dừng runbook trước khi chạm vào máy chủ. Khởi tạo thất bại trên máy mới thì runbook tự dọn những gì đã tạo, nên sửa xong chỉ cần chạy lại.

| Thông báo | Nguyên nhân | Cách xử lý |
| --- | --- | --- |
| `Inventory cần đúng một VPS trong nhóm atlas_vps.` | Inventory không có hoặc có nhiều hơn một máy | Giữ một host dưới `atlas_vps.hosts` |
| `Provisioning yêu cầu Ubuntu 24.04 LTS.` | Máy chủ không phải Ubuntu 24.04 | Cài lại máy chủ bằng Ubuntu 24.04 LTS |
| `Missing sudo password` | `sudo` cần mật khẩu | Thêm `-K` vào lệnh |
| `Dùng atlas_target_url dạng https://ten-mien …` | URL có cổng, đường dẫn, chữ hoa hoặc dùng `http://` | Viết lại dạng `https://quizz.example.com` |
| `Khai báo atlas_teacher_user và ATLAS_TEACHER_PASSWORD …` | Chỉ có một trong hai, hoặc mật khẩu dưới 12 ký tự | Đặt cả hai, hoặc bỏ cả hai rồi tạo giáo viên sau |
| `Docker còn volume của instance này từ lần chạy trước.` | Lần chạy trước bị ngắt giữa chừng | Chạy thu hồi rồi khởi tạo lại |
| `mkdir: cannot create directory … .default.lock: File exists` | Một lần chạy khác đang diễn ra, hoặc lần trước bị kill | Chờ lần chạy kia xong. Nếu chắc không còn lệnh nào: `sudo rmdir /opt/atlas-quizz-managed/.atlas-deploy/.default.lock` trên máy chủ |
| `… chưa trả lời qua HTTPS. Kiểm tra bản ghi DNS và cổng 80/443 của VPS.` | DNS chưa trỏ hoặc cổng bị chặn; ứng dụng vẫn đang chạy | Sửa DNS hoặc tường lửa. Caddy tự thử xin chứng chỉ lại, không cần chạy lại runbook |
| `Image mới đã chạy migration nhưng không khởi động được …` | Bản cập nhật lỗi trên instance đang có dữ liệu | Cấu hình cũ đã được khôi phục. Thu hồi rồi khởi tạo lại nếu muốn dùng bản mới |
| `Chưa đẩy được image lên GHCR.` | Máy điều khiển không có token `write:packages` | Chạy `gh auth refresh -h github.com -s write:packages`. Ứng dụng vẫn chạy bình thường |
| `Không image nào khởi động được, kể cả bản build từ mã nguồn.` | Mã nguồn đang checkout bị lỗi, hoặc build hỏng do mạng | Xem bước lỗi trong log. Bước build tự thử lại 2 lần khi mirror Ubuntu lỗi tạm thời; checkout lại `main` nếu đang ở nhánh lỗi |

### Tham chiếu nhanh

Các lệnh chạy từ thư mục gốc của repo trên máy điều khiển, với `R="ansible-playbook -i infrastructure/ansible/inventory.local.yml infrastructure/ansible/runbook.yml"`.

| Việc | Lệnh |
| --- | --- |
| Khởi tạo hoặc cập nhật | `$R` |
| Tạo tài khoản giáo viên | `$R -e atlas_action=teacher` |
| Thu hồi toàn bộ | `$R -e atlas_action=cleanup` |
| Chạy trên chính máy đang dùng (CI dùng cách này) | `./atlas deploy`, `./atlas teacher`, `./atlas cleanup` |

Biến đặt trong inventory, hoặc biến môi trường trên máy điều khiển:

| Inventory | Biến môi trường | Mặc định | Ý nghĩa |
| --- | --- | --- | --- |
| `ansible_host`, `ansible_user`, `ansible_port`, `ansible_ssh_private_key_file` | — | cổng 22 | Kết nối SSH tới máy chủ |
| `atlas_target_url` | `ATLAS_APP_URL` | `http://127.0.0.1:<cổng app>` | `https://ten-mien` để bật Caddy và HTTPS |
| `atlas_teacher_user` | `ATLAS_TEACHER_USER` | trống | Tên giáo viên tạo sẵn |
| — | `ATLAS_TEACHER_PASSWORD` | trống | Mật khẩu giáo viên, ít nhất 12 ký tự |
| `atlas_image_tag` | — | `latest` | Tag ưu tiên, ví dụ `branch-feat-x` |
| `atlas_image` | `ATLAS_IMAGE` | trống | Ghim đúng một image (tag hoặc `@sha256:` digest) |
| `atlas_image_repository` | `ATLAS_IMAGE_REPOSITORY` | `ghcr.io/anpham120/atlas-quizz` | Registry chứa image |
| — | `ATLAS_GHCR_TOKEN`, `ATLAS_GHCR_USER` | `gh auth token`, `Anpham120` | Token để đẩy bản build dự phòng |
| `atlas_build_jobs` | `ATLAS_BUILD_JOBS` | `2` | Số luồng biên dịch Rust khi build tại máy chủ |
| `atlas_target_instance` | `ATLAS_INSTANCE` | `default` | Tên instance, cho phép nhiều bản trên một máy |
| `atlas_target_app_port` | `ATLAS_APP_PORT` | `18025` | Cổng ứng dụng trên `127.0.0.1` |
| `atlas_target_db_port` | `ATLAS_DB_PORT` | `55433` | Cổng PostgreSQL trên `127.0.0.1` |
| `atlas_target_oauth_issuer`, `atlas_target_oauth_introspection` | `ATLAS_MCP_INTROSPECTION_SECRET` | trống | Bật Atlas Connect với issuer OAuth bên ngoài |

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
