# Tổng quan

## Mục tiêu

Recursion là hệ thống thi trực tuyến cho các cuộc thi kiến thức tổng hợp do CLB học thuật **ICON** tổ chức, dành cho sinh viên.

- Hai dạng câu hỏi: **trắc nghiệm** (hệ thống tự chấm) và **tự luận** (thí sinh gõ trực tiếp, giám khảo chấm tay).
- **Nhiều vòng thi**, **thi theo đội**, có **bảng xếp hạng**.
- **Nhiều mùa thi** (season). Mỗi mùa có **theme/concept riêng cho toàn bộ giao diện**, không chỉ đổi màu. Xem [seasons-themes.md](seasons-themes.md).
- **Tái sử dụng và mở rộng được**: mùa sau dùng lại lõi, chỉ thay nội dung, cấu hình và theme.
- Thi có giới hạn thời gian, chống gian lận ở mức hợp lý, công bố kết quả có kiểm soát.
- Có **trang giới thiệu** công khai (trang chủ `/`), trình bày theo theme của mùa hiện tại.

### Người dùng

| Vai trò | Mô tả |
|---------|-------|
| Thí sinh | Khoảng 100 người mỗi mùa. Không tự đăng ký, dùng tài khoản do BTC cấp. |
| Ban tổ chức (BTC) | Tạo tài khoản, đội, vòng, đề; công bố kết quả. |
| Giám khảo | Chấm bài tự luận. |

Chi tiết quyền: [roles-permissions.md](roles-permissions.md).

### Quy mô

Khoảng 100 thí sinh mỗi mùa, tải đồng thời thấp. Hạ tầng nhắm tới một VPS 2GB RAM.

## Hiện trạng (12/2026)

- Backend Rust có hai nhóm service (`user-services`, `admin-services`): auth, đội, vòng, câu hỏi, nộp bài, chấm tự luận, upload ảnh, vòng chung kết **truyền tin** (`relay`).
- Các vòng đầu là `quiz` (trắc nghiệm + tự luận viết code tay), vòng chung kết là `relay`.
- Frontend mới có skeleton (`frontend/`); chưa có mùa thi/theme ở backend, vai trò giám khảo, chống gian lận.
- Danh sách đầy đủ chỗ lệch: [open-decisions.md](open-decisions.md).
