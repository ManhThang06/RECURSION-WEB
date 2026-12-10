# Recursion

Website phục vụ cuộc thi tổng hợp kiến thức dành cho sinh viên (thi theo đội, gồm các vòng trắc nghiệm + tự luận code tay và vòng chung kết truyền tin), được tổ chức theo kiến trúc **microservices**.

## Cấu trúc thư mục

```text
Recursion_Web/
├── frontend/                       # Giao diện React + Vite + TypeScript (skeleton, xem mục "Chạy frontend")
├── backend/                        # (chưa có, tùy chọn) API Gateway / BFF
├── services/                       # Các microservices nghiệp vụ (Rust + axum + sqlx)
│   ├── user-services/              # Nhóm service phục vụ sinh viên (role: student, port 8001)
│   │   ├── shared/                 # Config, error, response, StudentUser JWT/Argon2, RelayHub
│   │   ├── auth-service/           # Đăng nhập MSSV, đăng xuất, /auth/me
│   │   ├── team-service/           # Xem đội thi của mình (/team/me)
│   │   ├── round-service/          # Danh sách vòng thi, leaderboard & WS đồng hồ đếm ngược
│   │   ├── quiz-service/           # Lấy đề thi (ẩn đáp án), nộp bài trắc nghiệm & tự luận
│   │   ├── relay-service/          # Truyền tin chung kết (REST + WS realtime)
│   │   └── app/                    # Entrypoint chạy user-services
│   └── admin-services/             # Nhóm service phục vụ Ban tổ chức (role: admin, port 8002)
│       ├── shared/                 # Config, error, response, AdminUser JWT/Argon2, seed admin
│       ├── auth-service/           # Đăng nhập BTC, đăng xuất, /auth/me
│       ├── team-service/           # Quản lý đội thi và tài khoản sinh viên
│       ├── round-service/          # Quản lý vòng thi, phân đội, điểm vòng & leaderboard
│       ├── quiz-service/           # Ngân hàng câu hỏi và chấm bài tự luận
│       ├── relay-service/          # Quản lý thông điệp gốc và phiên truyền tin
│       ├── media-service/          # Upload ảnh kiểm tra định dạng & nén WebP vào /uploads
│       └── app/                    # Entrypoint chạy admin-services
├── database/                       # Lược đồ và script khởi tạo cơ sở dữ liệu MySQL 8
│   └── recursion.sql               # Schema bảng dữ liệu và các view hệ thống
├── docker-compose.yml              # Chạy toàn bộ stack (MySQL 8, user-services, admin-services, Caddy)
├── Caddyfile                       # Reverse proxy, auto HTTPS và serve /uploads
├── .env.example                    # Mẫu biến môi trường cho Docker Compose
├── docs/context/                   # Ngữ cảnh dự án: mục tiêu, hiện trạng, việc chưa chốt
├── CLAUDE.md                       # Mục lục tài liệu, điểm vào cho người mới và công cụ AI
├── AGENTS.md                       # Trỏ các công cụ AI khác về CLAUDE.md
├── CONTEXT.md, STACK.md            # (đã chuyển vào docs/context/, chỉ còn link)
├── API.md                          # Đặc tả REST API / WebSocket
└── README.md                       # Tổng quan dự án và hướng dẫn chạy
```

## Các file tài liệu (`.md`)

Mỗi chủ đề có đúng một file nguồn. Bắt đầu từ **[CLAUDE.md](./CLAUDE.md)** (mục lục, dùng chung cho người và công cụ AI).

| File | Công dụng |
|------|-----------|
| [CLAUDE.md](./CLAUDE.md) | Mục lục tài liệu và quy tắc làm việc trong repo. |
| [docs/context/](./docs/context/) | Mục tiêu và hiện trạng theo chủ đề: tổng quan, phân quyền, luồng thi, chống gian lận, chấm điểm, mùa thi/theme, dữ liệu, kiến trúc, việc chưa chốt. |
| [API.md](./API.md) | Đặc tả đầy đủ REST API / WebSocket. |
| [README.md](./README.md) | Cấu trúc thư mục và hướng dẫn khởi chạy bằng Docker. |

------|-----------|
| [CONTEXT.md](./CONTEXT.md) | Mô tả tổng quan cuộc thi, phân quyền BTC/sinh viên, luồng nghiệp vụ, mô hình dữ liệu và các giả định cần chốt. |
| [STACK.md](./STACK.md) | Quy định ràng buộc công nghệ (Rust/axum, React/Vite, MySQL 8, Caddy, Docker Compose trên VPS 2GB RAM) và quy ước bảo mật. |
| [API.md](./API.md) | Kiến trúc microservices (`user-services`, `admin-services`) và đặc tả đầy đủ REST API / WebSocket. |
| [README.md](./README.md) | Giải thích cấu trúc thư mục, bản đồ tài liệu và hướng dẫn khởi chạy bằng Docker. |

---

## Hướng dẫn chạy bằng Docker

### 1. Yêu cầu
- Đã cài đặt **Docker** và **Docker Compose** (v2+).

### 2. Tạo file biến môi trường
Sao chép `.env.example` thành `.env` tại thư mục gốc và chỉnh lại mật khẩu / `JWT_SECRET`:

```bash
cp .env.example .env
```

*(Trên Windows PowerShell: `Copy-Item .env.example .env`)*

Các biến quan trọng trong `.env`:
- `MYSQL_ROOT_PASSWORD`, `MYSQL_PASSWORD`: mật khẩu MySQL 8.
- `JWT_SECRET`: chuỗi bí mật ký JWT (tối thiểu 16 ký tự; khuyến nghị >= 32 ký tự ngẫu nhiên).
- `SEED_ADMIN_USERNAME`, `SEED_ADMIN_PASSWORD`: tài khoản BTC đầu tiên được `admin-services` tự động tạo bằng **Argon2** ở lần khởi động đầu tiên nếu chưa tồn tại.
- `SITE_ADDRESS` & `COOKIE_SECURE`: để `:80` và `false` khi chạy local; đổi sang tên miền thật (ví dụ `recursion.example.com`) và `true` khi triển khai HTTPS trên VPS.

### 3. Khởi động hệ thống
```bash
docker compose up -d --build
```

Hệ thống sẽ khởi chạy 4 container:
1. **`recursion-mysql`**: MySQL 8.0 tự động nạp schema từ `database/recursion.sql` (cấu hình `innodb_buffer_pool_size=256M` tối ưu cho VPS 2GB RAM).
2. **`recursion-user-services`**: Nhóm microservice dành cho sinh viên (cổng `8001`), phục vụ `/api/v1/*` và `/ws/*`.
3. **`recursion-admin-services`**: Nhóm microservice dành cho Ban tổ chức (cổng `8002`), phục vụ `/api/v1/admin/*` và lưu ảnh WebP vào volume `uploads_data`.
4. **`recursion-caddy`**: Reverse proxy (cổng `80`/`443`), định tuyến `/api/v1/admin/*` → `admin-services`, `/api/v1/*` & `/ws/*` → `user-services` và serve ảnh tĩnh tại `/uploads/*`.

### 4. Kiểm tra nhanh
Kiểm tra trạng thái container và healthcheck:
```bash
docker compose ps
curl http://localhost/api/v1/health
curl http://localhost/api/v1/admin/health
```

Đăng nhập tài khoản BTC mặc định (lưu cookie vào `admin_cookies.txt`):
```bash
curl -i -c admin_cookies.txt -X POST http://localhost/api/v1/admin/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"Admin@123456"}'

curl -b admin_cookies.txt http://localhost/api/v1/admin/auth/me
```

Sau khi BTC tạo đội & sinh viên, đăng nhập phía sinh viên bằng MSSV (lưu cookie vào `student_cookies.txt`):
```bash
curl -i -c student_cookies.txt -X POST http://localhost/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"mssv":"52400036","password":"<mat_khau_btc_cap>"}'

curl -b student_cookies.txt http://localhost/api/v1/auth/me
```

### 5. Chạy frontend khi phát triển
Cần Node.js 22+. Chạy backend trước (`docker compose up -d mysql user-services admin-services`), rồi:

```bash
cd frontend
npm install
npm run dev      # http://localhost:5173, proxy /api và /ws sang 8001/8002 giống Caddy
npm run build    # kiểm tra kiểu + build
npm run lint
```

- Thí sinh đăng nhập ở `/login`, BTC ở `/admin/login`.
- Xem giao diện không cần backend: `npm run mock` (dữ liệu giả trong `frontend/src/mocks/handlers.ts`). Đăng nhập bằng thông tin bất kỳ; ở `/admin/login` gõ tên `grader` để vào vai giám khảo. Chuyển vai nhanh: `?as=student|admin|grader`.
- Xem trước theme mùa: thêm `?theme=<theme_key>`, ví dụ `http://localhost:5173/login?theme=sample-season`.
- Thêm mùa mới: sao chép `frontend/src/themes/sample-season/` thành `frontend/src/themes/<theme_key>/` rồi sửa; không cần sửa code lõi.
- Khi chạy `docker compose up --build`, image `caddy` được build từ `frontend/Dockerfile` và phục vụ frontend tại `/`.

### 6. Xem log & Dừng hệ thống
```bash
# Xem log realtime
docker compose logs -f user-services admin-services

# Dừng các container (giữ nguyên dữ liệu DB và ảnh đã upload)
docker compose down

# Dừng và xóa toàn bộ volume dữ liệu (chỉ dùng khi muốn reset trắng CSDL)
docker compose down -v
```
