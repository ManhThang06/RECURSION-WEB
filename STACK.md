# Recursion — Tech Stack

## Kiến trúc tổng quan

```
Trình duyệt ──HTTPS──> Caddy ──┬── /          → frontend (React build tĩnh)
                               ├── /api, /ws  → backend (Rust)  ──> MySQL
                               └── /uploads   → volume ảnh (file tĩnh)
```

Tất cả chạy bằng Docker Compose trên **một VPS 2GB RAM**.

## Công nghệ sử dụng

| Lớp | Công nghệ | Ghi chú |
|-----|-----------|---------|
| Backend | **Rust** + `axum` | REST API và WebSocket |
| Truy cập DB | `sqlx` | Kèm migration |
| Xác thực | `argon2` + JWT/session cookie | Cookie `HttpOnly`; tách role `admin` / `student` |
| Realtime | WebSocket (axum) | Dùng cho vòng truyền tin và đồng hồ đếm ngược |
| Frontend | **React** + Vite + TypeScript | Build ra file tĩnh |
| Thư viện FE | React Router, TanStack Query, CodeMirror 6 | CodeMirror dùng cho ô viết code tự luận (nhẹ hơn Monaco) |
| Database | **MySQL 8** (InnoDB, utf8mb4) | Schema trong `recursion.sql` |
| Lưu ảnh | Docker volume + Caddy | Thay cho Google Drive; ảnh phục vụ qua `/uploads` |
| Reverse proxy | **Caddy** | Tự cấp HTTPS, phục vụ frontend và ảnh |
| Container | **Docker** + Docker Compose | Mỗi dịch vụ một container |

## Quy ước chính

- **Mật khẩu** luôn băm bằng Argon2 ở backend, không bao giờ lưu plaintext.
- **Thời gian làm bài** do server quản lý, không tin đồng hồ của client.
- **Upload ảnh**: chỉ admin được tải lên; backend kiểm tra loại file, giới hạn kích thước, nén sang WebP; DB lưu đường dẫn (`image_path`), không lưu file.
- **Đáp án đúng** không bao giờ gửi xuống client khi đang thi.

## Tối ưu cho VPS 2GB

- MySQL: đặt `innodb_buffer_pool_size` khoảng 256–512MB, `max_connections` khoảng 50–100; giới hạn pool của `sqlx` tương ứng.
- Đặt `mem_limit` cho từng container; thêm swap 1–2GB.
- Không dùng Redis và MinIO (tốn RAM, chưa cần ở quy mô này).
- Backup `mysqldump` và thư mục uploads ra nơi khác trước ngày thi.

## Tùy chọn (nếu còn thời gian)

- **GitHub Actions** để build và đẩy image Docker.
- **k6** để thử tải trước ngày thi.
- **`tracing`** để ghi log có cấu trúc ở backend.
- **OpenAPI** (`utoipa`) để thống nhất hợp đồng API giữa FE và BE.
