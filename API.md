# Recursion — Đề xuất Kiến trúc Microservices & Đặc tả API

Tài liệu này mô tả kiến trúc **microservices tách theo nhóm người dùng** cho hệ thống **Recursion**, bám sát nghiệp vụ trong [CONTEXT.md](./CONTEXT.md), ràng buộc công nghệ trên **VPS 2GB RAM** trong [STACK.md](./STACK.md) và lược đồ dữ liệu trong [database/recursion.sql](./database/recursion.sql).

---

## 1. Kiến trúc tổng quan

Hệ thống tách tầng nghiệp vụ trong `services/` thành **2 microservice độc lập** theo đúng ranh giới quyền hạn của hệ thống:
- **`services/user-services/`**: Phục vụ **Sinh viên / Thí sinh** (`role = "student"`).
- **`services/admin-services/`**: Phục vụ **Ban tổ chức / Admin** (`role = "admin"`).

```text
                        ┌──────────────────────────────────────────────┐
                        │                  Caddy (HTTPS)               │
                        │   /                 → Frontend (React tĩnh)  │
                        │   /uploads/*        → Docker Volume (WebP)   │
                        │   /api/v1/admin/*   → admin-services (8002)  │
                        │   /api/v1/*, /ws/*  → user-services  (8001)  │
                        │   (hoặc qua API Gateway tại backend/)        │
                        └───────────────┬──────────────┬───────────────┘
                                        │              │
                        Docker Internal │              │ Docker Internal
                                        ▼              ▼
                        ┌──────────────────┐        ┌──────────────────┐
                        │  user-services   │        │  admin-services  │
                        │  (Rust + axum)   │        │  (Rust + axum)   │
                        │  • Role: student │        │  • Role: admin   │
                        │  • REST + WS     │        │  • REST + WebP   │
                        └────────┬─────────┘        └────┬─────────┬───┘
                                 │                       │         │
                                 └───────────┬───────────┘         ▼
                                             ▼            ┌─────────────────┐
                               ┌────────────────────────┐ │ Docker Volume   │
                               │ MySQL 8(InnoDB/utf8mb4)│ │ (/uploads)      │
                               │ database/recursion.sql │ └─────────────────┘
                               └────────────────────────┘
```

### Ưu điểm khi tách `user-services` và `admin-services` trên VPS 2GB RAM
1. **Cách ly bảo mật triệt để**: Luồng đăng nhập, cookie JWT và toàn bộ mã nguồn thao tác quản trị (xem đáp án `is_correct`, `reference_answer`, chấm điểm, upload ảnh, tạo tài khoản) nằm hoàn toàn ở `admin-services`. `user-services` không chứa bất kỳ route quản trị nào.
2. **Tối ưu tài nguyên 2GB RAM**: Thay vì chạy quá nhiều container nhỏ tốn overhead kết nối DB, 2 binary Rust (`axum` + `sqlx`) tiêu thụ chỉ ~15–30 MB RAM mỗi service, dùng chung 1 instance MySQL 8 bảo toàn toàn vẹn khóa ngoại phức hợp.
3. **Scale độc lập khi thi**: Trong giờ thi cao điểm, có thể ưu tiên tài nguyên hoặc scale riêng `user-services` mà không ảnh hưởng đến khu vực quản trị `admin-services` (và ngược lại khi BTC chấm bài).

---

## 2. Phân vai & cấu trúc module trong `services/`

| Thư mục | Port nội bộ | Role phục vụ | Trách nhiệm chính |
|---------|-------------|--------------|-------------------|
| `frontend/` | Static (Caddy) | Student & Admin | Ứng dụng React + Vite + TypeScript (CodeMirror 6 cho tự luận code tay). |
| `backend/` | `8000` (tùy chọn) | Gateway | Lớp API Gateway / BFF chung (nếu cần rate-limit tập trung, tổng hợp dữ liệu hoặc middleware chung giữa Caddy và `services/`). |
| `services/user-services/` | `8001` | `student` | Cargo workspace tách riêng từng service: `shared/`, `auth-service/`, `team-service/`, `round-service/`, `quiz-service/`, `relay-service/`, `app/`. |
| `services/admin-services/` | `8002` | `admin` | Cargo workspace tách riêng từng service: `shared/`, `auth-service/`, `team-service/`, `round-service/`, `quiz-service/`, `relay-service/`, `media-service/`, `app/`. |
| `database/` | `3306` | MySQL 8 | Lưu lược đồ `recursion.sql`, bảng dữ liệu và các view (`v_team_round_scores`, `v_leaderboard`). |

### Cấu trúc thư mục con theo từng service nghiệp vụ
- **`services/admin-services/`**:
  - `shared/`: Cấu hình, kết nối DB, xử lý lỗi chuẩn, Argon2 + JWT (`AdminUser`), seed admin ban đầu.
  - `auth-service/`: Đăng nhập/đăng xuất/hồ sơ BTC (`/api/v1/admin/auth/*`).
  - `team-service/`: Quản lý đội thi và sinh viên (`/api/v1/admin/teams/*`, `/api/v1/admin/students/*`).
  - `round-service/`: Quản lý vòng thi, phân đội, bảng điểm và bảng xếp hạng (`/api/v1/admin/rounds/*`, `/api/v1/admin/leaderboard`).
  - `quiz-service/`: Ngân hàng câu hỏi và chấm bài tự luận (`/api/v1/admin/rounds/{round_id}/questions`, `/api/v1/admin/questions/*`, `/api/v1/admin/submissions/*`).
  - `relay-service/`: Quản lý thông điệp gốc và phiên truyền tin chung kết (`/api/v1/admin/rounds/{round_id}/relay/*`, `/api/v1/admin/relay/*`).
  - `media-service/`: Upload, kiểm tra định dạng, nén ảnh WebP và xóa ảnh (`/api/v1/admin/media/*`).
  - `app/`: Entrypoint ghép router các service con, phục vụ `/api/v1/admin/*` trên cổng `8002`.
- **`services/user-services/`**:
  - `shared/`: Cấu hình, xử lý lỗi chuẩn, Argon2 + JWT (`StudentUser`), `RelayHub` (broadcast sự kiện WebSocket).
  - `auth-service/`: Đăng nhập MSSV, đăng xuất và hồ sơ sinh viên (`/api/v1/auth/*`).
  - `team-service/`: Xem thông tin đội và thành viên cùng đội (`/api/v1/team/me`).
  - `round-service/`: Xem vòng thi, bảng xếp hạng và WebSocket đồng hồ server (`/api/v1/rounds/*`, `/api/v1/leaderboard`, `WS /ws/rounds/{round_id}/timer`).
  - `quiz-service/`: Lấy câu hỏi (ẩn tuyệt đối đáp án), xem bài đã nộp và nộp bài theo đội (`/api/v1/rounds/{round_id}/questions`, `/submissions`, `/submission`).
  - `relay-service/`: Xem phiên truyền tin an toàn, gửi bước truyền tin (REST & `WS /ws/relay/{session_id}`), tính độ tương đồng Levenshtein.
  - `app/`: Entrypoint ghép router REST `/api/v1/*` và WebSocket `/ws/*` trên cổng `8001`.

---

## 3. Quy ước chung về API

### 3.1. Xác thực & Cookie
- Hai cookie tách biệt, đều bật `HttpOnly`, `SameSite=Lax` (và `Secure` khi chạy HTTPS):
  - `recursion_student_token` — JWT chứa `role = "student"`, `sub = student_id`, `team_id` (do `user-services` phát hành & kiểm tra).
  - `recursion_admin_token` — JWT chứa `role = "admin"`, `sub = admin_id`, `username` (do `admin-services` phát hành & kiểm tra).
- Mật khẩu luôn băm bằng **Argon2id** ở tầng ứng dụng; tuyệt đối không lưu plaintext và không ghi vào log.

### 3.2. Định dạng phản hồi chuẩn
Thành công:
```json
{
  "data": {},
  "meta": {
    "server_time": "2026-12-09T06:00:00Z"
  }
}
```
Lỗi:
```json
{
  "error": {
    "code": "ROUND_NOT_RUNNING",
    "message": "Vòng thi hiện không trong thời gian làm bài.",
    "details": null
  }
}
```

### 3.3. Quy tắc bảo mật dữ liệu thi
- Thời gian lưu ở DB theo **UTC** và do server kiểm soát; frontend tự chuyển sang múi giờ `Asia/Ho_Chi_Minh`.
- `user-services` chỉ trả câu hỏi khi `rounds.status = 'running'` và đội có trong `team_rounds`; tuyệt đối loại bỏ `question_options.is_correct`, `questions.reference_answer` và `relay_messages.content` trước khi gửi xuống sinh viên.
- Upload ảnh chỉ tồn tại ở `admin-services`, bắt buộc kiểm tra định dạng ảnh (magic bytes), giới hạn dung lượng (mặc định 5 MB), nén sang **WebP** và lưu vào Docker volume `/uploads`.

---

## 4. Đặc tả Endpoints — `services/admin-services` (Role: `admin`)

Base prefix: `/api/v1/admin` (mọi endpoint trừ `/health`, `/time` và `/auth/login` đều yêu cầu JWT cookie `role = "admin"`).

### 4.1. Hệ thống & Xác thực BTC
| Method | Endpoint | Auth | Mô tả |
|--------|----------|------|-------|
| `GET` | `/api/v1/admin/health` | Public | Kiểm tra trạng thái hoạt động và kết nối MySQL của `admin-services` |
| `GET` | `/api/v1/admin/time` | Public | Trả về thời gian UTC hiện tại của server |
| `POST` | `/api/v1/admin/auth/login` | Public | Đăng nhập BTC với `{ username, password }`, kiểm tra Argon2, cập nhật `last_login_at`, set cookie `HttpOnly` |
| `POST` | `/api/v1/admin/auth/logout` | Admin | Xóa cookie phiên đăng nhập BTC |
| `GET` | `/api/v1/admin/auth/me` | Admin | Lấy thông tin tài khoản BTC hiện tại |

### 4.2. Quản lý Đội thi & Sinh viên
| Method | Endpoint | Auth | Mô tả |
|--------|----------|------|-------|
| `GET` | `/api/v1/admin/teams` | Admin | Danh sách đội thi kèm số lượng thành viên |
| `POST` | `/api/v1/admin/teams` | Admin | Tạo đội thi mới (`{ name }`) |
| `GET` | `/api/v1/admin/teams/{team_id}` | Admin | Chi tiết đội thi và danh sách sinh viên thuộc đội |
| `PATCH` | `/api/v1/admin/teams/{team_id}` | Admin | Cập nhật tên đội thi |
| `DELETE` | `/api/v1/admin/teams/{team_id}` | Admin | Xóa đội thi (trả về `409 Conflict` nếu đội vẫn còn sinh viên) |
| `GET` | `/api/v1/admin/students` | Admin | Danh sách sinh viên (hỗ trợ query `?team_id=&mssv=&q=`) |
| `POST` | `/api/v1/admin/students` | Admin | Tạo sinh viên và gán vào đúng 1 đội (`mssv`, `full_name`, `team_id`, `password` → băm Argon2) |
| `POST` | `/api/v1/admin/students/bulk` | Admin | Tạo hàng loạt sinh viên trong cùng 1 transaction |
| `PATCH` | `/api/v1/admin/students/{student_id}` | Admin | Cập nhật `full_name`, `team_id`, `is_active`, hoặc đặt lại `password` |
| `DELETE` | `/api/v1/admin/students/{student_id}` | Admin | Xóa sinh viên |

### 4.3. Quản lý Vòng thi, Phân đội & Bảng xếp hạng
| Method | Endpoint | Auth | Mô tả |
|--------|----------|------|-------|
| `GET` | `/api/v1/admin/rounds` | Admin | Danh sách tất cả vòng thi sắp xếp theo `round_order` |
| `POST` | `/api/v1/admin/rounds` | Admin | Tạo vòng thi (`name`, `round_type`: `quiz`\|`relay`, `round_order`, `description`, `duration_minutes`, `start_time`, `end_time`) |
| `GET` | `/api/v1/admin/rounds/{round_id}` | Admin | Chi tiết vòng thi |
| `PATCH` | `/api/v1/admin/rounds/{round_id}` | Admin | Cập nhật thông tin vòng thi |
| `PATCH` | `/api/v1/admin/rounds/{round_id}/status` | Admin | Chuyển trạng thái vòng (`draft` / `scheduled` / `running` / `finished`) |
| `DELETE` | `/api/v1/admin/rounds/{round_id}` | Admin | Xóa vòng thi |
| `GET` | `/api/v1/admin/rounds/{round_id}/teams` | Admin | Danh sách đội tham gia vòng (`team_rounds`) kèm trạng thái và `final_rank` |
| `POST` | `/api/v1/admin/rounds/{round_id}/teams` | Admin | Gán một hoặc nhiều đội vào vòng (`{ team_ids: [...] }`) |
| `PATCH` | `/api/v1/admin/rounds/{round_id}/teams/{team_id}` | Admin | Cập nhật `status` (`participating`/`qualified`/`eliminated`) và `final_rank` |
| `DELETE` | `/api/v1/admin/rounds/{round_id}/teams/{team_id}` | Admin | Gỡ đội khỏi vòng |
| `GET` | `/api/v1/admin/rounds/{round_id}/scores` | Admin | Bảng điểm quiz từng đội trong vòng (từ view `v_team_round_scores`) |
| `GET` | `/api/v1/admin/leaderboard` | Admin | Bảng xếp hạng tổng toàn cuộc thi (từ view `v_leaderboard`) |

### 4.4. Ngân hàng Câu hỏi & Chấm bài (Quiz)
| Method | Endpoint | Auth | Mô tả |
|--------|----------|------|-------|
| `GET` | `/api/v1/admin/rounds/{round_id}/questions` | Admin | Danh sách câu hỏi của vòng kèm đầy đủ `options` (gồm `is_correct`) và `reference_answer` |
| `POST` | `/api/v1/admin/rounds/{round_id}/questions` | Admin | Tạo câu hỏi (`multiple_choice` kèm `options`, hoặc `essay_code`) |
| `PATCH` | `/api/v1/admin/questions/{question_id}` | Admin | Sửa nội dung, điểm, thứ tự, `reference_answer` và cập nhật danh sách `options` |
| `DELETE` | `/api/v1/admin/questions/{question_id}` | Admin | Xóa câu hỏi |
| `GET` | `/api/v1/admin/rounds/{round_id}/submissions` | Admin | Xem danh sách bài nộp của vòng (lọc `?team_id=&question_id=&question_type=&ungraded=true`) |
| `PATCH` | `/api/v1/admin/submissions/{submission_id}/grade` | Admin | Chấm bài tự luận (`score`, `feedback`, tùy chọn `is_correct`); hệ thống tự ghi `graded_by` và `graded_at` |

### 4.5. Quản lý Chung kết Truyền tin (Relay)
| Method | Endpoint | Auth | Mô tả |
|--------|----------|------|-------|
| `GET` | `/api/v1/admin/rounds/{round_id}/relay/messages` | Admin | Danh sách thông điệp gốc (`relay_messages`) của vòng |
| `POST` | `/api/v1/admin/rounds/{round_id}/relay/messages` | Admin | Tạo thông điệp gốc mới |
| `PATCH` | `/api/v1/admin/relay/messages/{message_id}` | Admin | Cập nhật tiêu đề / nội dung thông điệp gốc |
| `DELETE` | `/api/v1/admin/relay/messages/{message_id}` | Admin | Xóa thông điệp gốc |
| `GET` | `/api/v1/admin/rounds/{round_id}/relay/sessions` | Admin | Danh sách phiên truyền tin kèm chi tiết các bước `relay_steps` |
| `POST` | `/api/v1/admin/rounds/{round_id}/relay/sessions` | Admin | Khởi tạo phiên truyền tin cho đội (`team_id`, `message_id`, `student_ids` theo thứ tự truyền tin) |
| `POST` | `/api/v1/admin/relay/sessions/{session_id}/start` | Admin | Bắt đầu phiên (`status = 'running'`, ghi `started_at`, cấp thông điệp gốc vào `received_message` của bước 1) |
| `POST` | `/api/v1/admin/relay/sessions/{session_id}/abort` | Admin | Hủy phiên (`status = 'aborted'`, ghi `ended_at`) |
| `PATCH` | `/api/v1/admin/relay/sessions/{session_id}/score` | Admin | Cập nhật/chốt điểm `score`, `similarity_percent` (và `status` nếu cần) cho phiên truyền tin |

### 4.6. Upload & Quản lý Ảnh (Media)
| Method | Endpoint | Auth | Mô tả |
|--------|----------|------|-------|
| `POST` | `/api/v1/admin/media/images` | Admin | Upload ảnh (`multipart/form-data`, trường `file`); kiểm tra magic bytes & kích thước tối đa, chuyển sang **WebP**, lưu vào `/uploads/{uuid}.webp` và trả về `image_path` |
| `DELETE` | `/api/v1/admin/media/images/{filename}` | Admin | Xóa ảnh theo tên file hợp lệ khỏi volume `/uploads` |

---

## 5. Đặc tả Endpoints — `services/user-services` (Role: `student`)

Base prefix: `/api/v1` và `/ws` (dành cho sinh viên, sẽ được triển khai trong `services/user-services/`).

### 5.1. REST Endpoints
| Method | Endpoint | Auth | Mô tả |
|--------|----------|------|-------|
| `GET` | `/api/v1/health` | Public | Kiểm tra trạng thái hoạt động của `user-services` |
| `GET` | `/api/v1/time` | Public | Trả về thời gian UTC hiện tại của server |
| `POST` | `/api/v1/auth/login` | Public | Đăng nhập sinh viên bằng `{ mssv, password }`, set cookie `HttpOnly` (`role=student`) |
| `POST` | `/api/v1/auth/logout` | Student | Xóa cookie phiên đăng nhập sinh viên |
| `GET` | `/api/v1/auth/me` | Student | Lấy thông tin sinh viên hiện tại (`id`, `mssv`, `full_name`, `team_id`) |
| `GET` | `/api/v1/team/me` | Student | Xem thông tin đội của mình và các thành viên cùng đội |
| `GET` | `/api/v1/rounds` | Student | Danh sách vòng thi mà đội được phân vào (`team_rounds`) |
| `GET` | `/api/v1/rounds/{round_id}` | Student | Chi tiết vòng thi và thời gian còn lại tính theo server |
| `GET` | `/api/v1/leaderboard` | Student | Bảng xếp hạng tổng (`v_leaderboard`) |
| `GET` | `/api/v1/rounds/{round_id}/questions` | Student | Lấy đề thi của vòng đang `running` (**ẩn** `is_correct` và `reference_answer`) |
| `GET` | `/api/v1/rounds/{round_id}/submissions` | Student | Danh sách bài đội đã nộp trong vòng |
| `PUT` | `/api/v1/rounds/{round_id}/questions/{question_id}/submission` | Student | Nộp hoặc cập nhật bài làm cho 1 câu (trắc nghiệm tự chấm ở backend; tự luận lưu `answer_text` & `language`) |
| `GET` | `/api/v1/rounds/{round_id}/relay/session` | Student | Xem trạng thái phiên truyền tin của đội và vị trí `step_order` của bản thân |
| `POST` | `/api/v1/relay/sessions/{session_id}/steps/submit` | Student | Nộp `sent_message` cho bước hiện tại (dự phòng khi WebSocket gián đoạn) |

### 5.2. WebSocket Channels
| Channel | Auth | Mục đích |
|---------|------|----------|
| `WS /ws/rounds/{round_id}/timer` | Student | Đồng bộ đồng hồ đếm ngược từ server (`timer:sync`) và trạng thái vòng (`round:status_changed`). |
| `WS /ws/relay/{session_id}` | Student (đúng đội) | Điều phối truyền tin realtime: `relay:state`, `relay:your_turn` (chỉ gửi riêng người tới lượt), `relay:step_submit`, `relay:step_completed`, `relay:session_finished`. |

---

## 6. Phân bổ tài nguyên dự kiến (VPS 2GB RAM)

| Container | RAM dự kiến (Idle / Cao điểm) | Ghi chú cấu hình |
|-----------|-------------------------------|------------------|
| `mysql` (MySQL 8) | ~400 – 650 MB | `innodb_buffer_pool_size=256M`, charset `utf8mb4` |
| `caddy` | ~20 – 40 MB | Reverse proxy, auto HTTPS, serve `/uploads/*` & frontend tĩnh |
| `admin-services` | ~15 – 35 MB | Rust/Axum, xử lý quản trị & nén ảnh WebP |
| `user-services` | ~20 – 60 MB | Rust/Axum, REST + WebSocket cho thí sinh |
| Hệ điều hành & Docker overhead | ~300 – 400 MB | Tổng dùng ~0.8 – 1.2 GB, còn dư lớn cho giờ cao điểm |
