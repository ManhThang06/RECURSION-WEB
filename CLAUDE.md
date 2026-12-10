# Recursion — điểm vào cho AI và người mới

Hệ thống thi trực tuyến (trắc nghiệm + tự luận, nhiều vòng, theo đội, nhiều mùa với theme riêng) cho các cuộc thi kiến thức tổng hợp của CLB học thuật **ICON**. Rust + React + MySQL + Docker.

File này chỉ là mục lục. Mỗi chủ đề có **đúng một file nguồn** bên dưới; đọc file đó thay vì đoán.

## Đọc gì cho việc gì

| Chủ đề | File nguồn |
|--------|-----------|
| Mục tiêu, phạm vi, người dùng | [docs/context/overview.md](docs/context/overview.md) |
| Vai trò, phân quyền, đăng nhập | [docs/context/roles-permissions.md](docs/context/roles-permissions.md) |
| Luồng thi (cấp tài khoản → thi → công bố), vòng truyền tin | [docs/context/exam-flow.md](docs/context/exam-flow.md) |
| Chống gian lận | [docs/context/anti-cheat.md](docs/context/anti-cheat.md) |
| Chấm điểm, xếp hạng | [docs/context/grading.md](docs/context/grading.md) |
| Mùa thi và theme | [docs/context/seasons-themes.md](docs/context/seasons-themes.md) |
| Bảng, view, ràng buộc CSDL | [docs/context/data-model.md](docs/context/data-model.md) (schema thật: `database/recursion.sql`) |
| Kiến trúc, công nghệ, quy ước code và bảo mật | [docs/context/architecture.md](docs/context/architecture.md) |
| Đặc tả REST/WebSocket | [API.md](API.md) |
| Cài đặt, chạy bằng Docker, cấu trúc thư mục | [README.md](README.md) |
| Việc chưa chốt, chỗ code lệch yêu cầu | [docs/context/open-decisions.md](docs/context/open-decisions.md) |

## Quy tắc khi làm việc trong repo

- Mỗi file trong `docs/context/` có hai phần: **Mục tiêu** (yêu cầu đã chốt với chủ dự án) và **Hiện trạng** (code đang làm gì). Khi hai phần khác nhau, đừng tự chọn: ghi vào `open-decisions.md` hoặc hỏi người phụ trách.
- Sửa code làm thay đổi hiện trạng thì cập nhật phần **Hiện trạng** của file nguồn tương ứng trong cùng commit. Thêm/sửa endpoint thì cập nhật `API.md`.
- Không chép nội dung giữa các file; trỏ link tới file nguồn.
- Văn xuôi viết tiếng Việt; tên trong code, bảng, cột, endpoint viết tiếng Anh.
- Chạy nhanh: `docker compose up -d --build` (chi tiết trong README). Kiểm tra Rust: `cargo build && cargo test` trong `services/user-services` và `services/admin-services`.
