# Kiến trúc, công nghệ và quy ước

## Mục tiêu

- Backend **Rust**, frontend **React**, CSDL **MySQL**, triển khai bằng **Docker**.
- **Google Drive API** lưu ảnh câu hỏi/đề thi, bài làm và kết quả xuất ra.
- Kiến trúc **microservice**; cách chia service quyết định sau.

## Hiện trạng

```text
Trình duyệt ─HTTPS─> Caddy ─┬─ /api/v1/admin/*   → admin-services :8002 (role admin)
                            ├─ /api/v1/*, /ws/*  → user-services  :8001 (role student)
                            ├─ /uploads/*        → Docker volume (ảnh WebP)
                            └─ /                 → frontend React (build tĩnh trong image Caddy, /srv)
admin-services, user-services ──> MySQL 8 (một DB chung)
```

Tất cả chạy bằng Docker Compose trên **một VPS 2GB RAM**.

| Lớp | Công nghệ | Ghi chú |
|-----|-----------|---------|
| Backend | Rust, `axum` 0.8, `sqlx` 0.8 (MySQL) | REST + WebSocket |
| Xác thực | `argon2` + JWT (`jsonwebtoken` 9) trong cookie `HttpOnly` | Tách role `admin` / `student` |
| Realtime | WebSocket của axum | Đồng hồ vòng thi, vòng truyền tin |
| Frontend | React 19 + Vite + TypeScript, React Router 7, TanStack Query; CodeMirror 6 dự kiến cho tự luận | **Skeleton** trong `frontend/`: routing theo vai trò, đăng nhập, API client, theme mùa; tính năng thật chưa làm. Xem bên dưới |
| CSDL | MySQL 8, InnoDB, utf8mb4 | [data-model.md](data-model.md) |
| Lưu ảnh | Docker volume `uploads_data`, Caddy serve `/uploads` | Đang **thay cho** Google Drive, lệch mục tiêu |
| Reverse proxy | Caddy 2 | Tự cấp HTTPS |
| Container | Docker + Docker Compose | |

### Frontend (`frontend/`)

| Thư mục | Vai trò |
|---------|---------|
| `src/api/` | `client.ts` gọi API với `credentials: 'include'` (cookie HttpOnly, không lưu token ở client), bóc `{ data }`, ném `ApiError` từ `{ error }`. Mỗi nhóm endpoint một file. |
| `src/auth/` | `AuthProvider` lấy hồ sơ qua `/api/v1/auth/me` rồi `/api/v1/admin/auth/me`; `RequireRole` chặn route theo vai trò và ép đổi mật khẩu khi có cờ `must_change_password`. |
| `src/themes/` | Theme mùa (lõi không biết theme cụ thể). `types.ts` là hợp đồng; `registry.ts` tự nạp mọi thư mục `themes/<theme_key>/`. |
| `src/ui/` | Giao diện nền dùng chung (xem [seasons-themes.md](seasons-themes.md)): `ui.css` (class `btn`, `card`, `rows`, `badge`, `table`, `form`, `exam-shell`…), `index.tsx` (`Backdrop`, `Logo`, `HexCard`, `Modal`, `Loading`, `EmptyState`), `toast.tsx` (`useToast`). Token nằm trong `src/index.css`. |
| `src/layouts/` | Khung BTC/giám khảo (giao diện nền) và menu thí sinh dùng chung. |
| `src/pages/` | Trang theo vai trò. BTC (quyền cao nhất) có CRUD đủ: mùa, vòng, câu hỏi, đội, tài khoản, nội dung trang (`pages/admin/CrudPages.tsx`, dựng từ `ui/crud.tsx` + `api/admin.ts`, endpoint `/api/v1/admin/<resource>` là đề xuất, mock lưu trong bộ nhớ). Chấm bài, nhật ký, công bố vẫn là dữ liệu mẫu (`pages/demo.ts`). |

Route: `/login` (thí sinh), `/admin/login` (BTC/giám khảo), `/change-password`, `/contestant/*`, `/admin/*`, `/grader/*`; `/dev/ui` (bảng mẫu giao diện, chỉ có khi chạy dev/mock). Khi dev, Vite proxy `/api/v1/admin` → 8002, `/api` và `/ws` → 8001.

### Cách chia service

Chia theo **nhóm người dùng**, mỗi nhóm một binary, một container:

- `services/user-services/` (cổng 8001, `student`): `shared`, `auth-service`, `team-service`, `round-service`, `quiz-service`, `relay-service`, `app`.
- `services/admin-services/` (cổng 8002, `admin`): như trên + `media-service`.

Các service con là **crate thư viện** ghép vào binary `app`, không phải tiến trình riêng; hai binary dùng chung một DB. Lý do đã ghi trong repo:

1. Cách ly bảo mật: mọi thao tác quản trị (xem đáp án, chấm, upload, tạo tài khoản) chỉ nằm ở `admin-services`.
2. Tiết kiệm RAM: hai binary Rust ~15–60 MB mỗi cái, dùng chung một MySQL, giữ được khóa ngoại phức hợp.
3. Scale độc lập: ưu tiên `user-services` lúc thi, `admin-services` lúc chấm.

Thư mục `backend/` (API Gateway/BFF cổng 8000) được nhắc trong tài liệu cũ là **tùy chọn, chưa tồn tại**.

### Phân bổ tài nguyên dự kiến (VPS 2GB)

| Container | RAM (idle / cao điểm) | Ghi chú |
|-----------|-----------------------|---------|
| `mysql` | ~400–650 MB | `innodb_buffer_pool_size=256M` |
| `caddy` | ~20–40 MB | |
| `admin-services` | ~15–35 MB | Nén ảnh WebP |
| `user-services` | ~20–60 MB | REST + WebSocket |
| OS + Docker | ~300–400 MB | Tổng ~0.8–1.2 GB |

## Quy ước code và bảo mật

- **Mật khẩu** băm Argon2id ở backend; không lưu plaintext, không log.
- **Thời gian làm bài** do server quản lý, không tin đồng hồ client. Lưu UTC.
- **Đáp án đúng** (`is_correct`, `reference_answer`, `relay_messages.content`) không bao giờ gửi xuống thí sinh khi đang thi.
- **Upload ảnh**: chỉ admin; kiểm tra magic bytes, tối đa 5 MB (`MAX_UPLOAD_BYTES`), nén WebP, DB lưu đường dẫn (`image_path`) chứ không lưu file.
- **Cookie**: `HttpOnly`, `SameSite=Lax`, `Secure` khi chạy HTTPS (`COOKIE_SECURE`).
- **Phản hồi API**: `{ data, meta: { server_time } }` hoặc `{ error: { code, message, details } }`. Chi tiết trong [API.md](../../API.md).
- **Ngôn ngữ**: văn xuôi tiếng Việt, định danh trong code tiếng Anh.
