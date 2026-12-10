# Mô hình dữ liệu

Schema thật nằm ở [`database/recursion.sql`](../../database/recursion.sql) (MySQL 8, InnoDB, `utf8mb4`). File này giải thích; khi lệch nhau thì file SQL đúng.

## Hiện trạng

| Bảng | Mô tả |
|------|-------|
| `admins` | Tài khoản BTC |
| `teams` | Đội thi |
| `students` | Thí sinh (đăng nhập bằng `mssv`), mỗi người thuộc 1 đội |
| `rounds` | Vòng thi: `round_type` = `quiz` hoặc `relay`, thứ tự, thời gian, trạng thái |
| `team_rounds` | Đội nào tham gia vòng nào, kết quả (`participating`/`qualified`/`eliminated`), hạng |
| `questions` | Câu hỏi vòng quiz: `multiple_choice` hoặc `essay_code`; `reference_answer` chỉ BTC xem |
| `question_options` | Đáp án câu trắc nghiệm, `is_correct` đánh dấu đáp án đúng |
| `submissions` | Bài làm của đội cho từng câu (kèm thí sinh nộp, điểm, người chấm) |
| `relay_messages` | Ngân hàng thông điệp gốc cho chung kết |
| `relay_sessions` | Một lượt truyền tin của một đội |
| `relay_steps` | Từng bước truyền tin: ai nhận gì, gửi gì |

View: `v_team_round_scores` (điểm quiz theo đội và vòng), `v_leaderboard` (bảng xếp hạng tổng).

### Ràng buộc toàn vẹn đáng chú ý

- Khóa ngoại phức hợp bảo đảm: thí sinh nộp bài **thuộc đúng đội** nộp; đáp án chọn **thuộc đúng câu hỏi**; câu hỏi **thuộc đúng vòng**; đội **được gán vào vòng** mới nộp bài / chơi truyền tin được.
- `UNIQUE (team_id, question_id)` trong `submissions`: mỗi đội một bài chính thức cho mỗi câu.
- Trong một phiên truyền tin, mỗi thí sinh một vị trí và mỗi vị trí một người.
- `UNIQUE (round_order)` trên `rounds`: toàn hệ thống chỉ một chuỗi vòng.

### Quy ước

- Thời gian lưu UTC (MySQL chạy `--default-time-zone=+00:00`); frontend chuyển sang `Asia/Ho_Chi_Minh` khi hiển thị.
- Mật khẩu lưu dạng băm trong `password_hash`.
- Chưa có migration: schema nạp một lần khi khởi tạo container MySQL. Đổi schema trên DB đang chạy phải làm tay hoặc `docker compose down -v`.

## Mục tiêu (thay đổi cần cho yêu cầu)

Chưa chốt thiết kế; các bảng/cột gợi ý nằm trong file của từng chủ đề:

- Mùa thi: `seasons`, `season_id` ([seasons-themes.md](seasons-themes.md)).
- Nhiều giám khảo: `essay_grades`, role giám khảo ([grading.md](grading.md), [roles-permissions.md](roles-permissions.md)).
- Đổi mật khẩu lần đầu, một phiên, log gian lận ([anti-cheat.md](anti-cheat.md)).
- Trạng thái công bố kết quả theo vòng (thủ công / hẹn giờ) ([exam-flow.md](exam-flow.md)).
