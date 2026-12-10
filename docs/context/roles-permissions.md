# Vai trò và phân quyền

## Mục tiêu

| Vai trò | Được làm |
|---------|----------|
| **BTC** (`admin`) | Tạo/sửa mùa thi, vòng thi, đề (trắc nghiệm, tự luận, ảnh). Tạo tài khoản thí sinh hàng loạt và gửi email. Tạo đội, gán thí sinh. Phân công giám khảo. Xem toàn bộ bài làm, điểm, nhật ký gian lận. Công bố kết quả thủ công hoặc hẹn giờ. Xuất kết quả. |
| **Giám khảo** (`grader`) | Chỉ xem và chấm bài tự luận được phân công. Không sửa đề, không quản lý tài khoản. |
| **Thí sinh** (`student`) | Đăng nhập bằng tài khoản được cấp, đổi mật khẩu lần đầu, làm bài trong thời gian mở, xem kết quả **sau khi BTC công bố**, xem bảng xếp hạng khi được phép. |

Nguyên tắc:

- Không có tự đăng ký.
- Thí sinh không bao giờ nhận đáp án đúng trong lúc thi.
- Mỗi thí sinh chỉ có một phiên đăng nhập hoạt động ([anti-cheat.md](anti-cheat.md)).

## Hiện trạng

- Hai role, hai bảng, hai service, hai trang đăng nhập riêng:
  - BTC: bảng `admins`, đăng nhập `username` + mật khẩu tại `/api/v1/admin/auth/login`, cookie `recursion_admin_token`. Tài khoản BTC đầu tiên được seed từ biến môi trường khi khởi động.
  - Thí sinh: bảng `students`, đăng nhập **MSSV** (`mssv`, UNIQUE) + mật khẩu tại `/api/v1/auth/login`, cookie `recursion_student_token`. Mỗi thí sinh thuộc **đúng 1 đội**.
- JWT trong cookie `HttpOnly`, mật khẩu băm Argon2id. Tài khoản có cờ `is_active`.
- Thí sinh chỉ xem câu hỏi của vòng đang `running` và chỉ khi đội của họ được gán vào vòng (`team_rounds`).
- **Chưa có role giám khảo.** Mọi admin đều chấm được tự luận, lưu một `graded_by` duy nhất.
- **Chưa có** cờ bắt đổi mật khẩu lần đầu, gửi email, giới hạn một phiên.
- Frontend (skeleton) đã có khu `/grader` và trang `/change-password`, đọc cờ `must_change_password` nếu `/auth/me` trả về; gọi `POST .../auth/change-password` (backend chưa có). Khu `/grader` tạm cho `admin` vào vì backend chưa có role `grader`.
