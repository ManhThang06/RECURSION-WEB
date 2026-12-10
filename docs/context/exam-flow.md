# Luồng thi

## Mục tiêu

1. **Chuẩn bị mùa thi**: BTC tạo mùa thi, chọn theme, tạo các vòng và đề (trắc nghiệm, tự luận, có thể kèm ảnh).
2. **Cấp tài khoản**: BTC tạo tài khoản thí sinh (thường hàng loạt), hệ thống **gửi email** thông tin đăng nhập.
3. **Đăng nhập lần đầu**: thí sinh **bắt buộc đổi mật khẩu** trước khi làm gì khác.
4. **Lập đội**: BTC tạo đội, gán thí sinh, gán đội vào vòng.
5. **Làm bài**: vòng mở theo lịch, bài thi **có giới hạn thời gian** do server quản lý.
   - Câu hỏi và đáp án **xáo trộn** cho từng thí sinh.
   - Tự luận gõ trực tiếp trên hệ thống.
   - Theo dõi chuyển tab / thoát fullscreen ([anti-cheat.md](anti-cheat.md)).
6. **Chấm**: trắc nghiệm tự chấm khi nộp nhưng **ẩn kết quả**; tự luận do một hoặc nhiều giám khảo chấm ([grading.md](grading.md)).
7. **Công bố**: BTC công bố **thủ công** hoặc **hẹn giờ**. Chỉ sau đó thí sinh mới thấy điểm.
8. **Kết thúc vòng**: BTC đánh dấu đội đi tiếp/bị loại, cập nhật bảng xếp hạng, xuất kết quả (lên Google Drive).

## Hiện trạng

### Luồng vòng `quiz`

1. BTC tạo đội → thêm thí sinh (MSSV, họ tên, mật khẩu do BTC đặt) vào đội; có tạo hàng loạt (`/admin/students/bulk`). **Chưa gửi email, chưa bắt đổi mật khẩu.**
2. BTC tạo vòng (`rounds`), soạn câu hỏi, gán đội vào vòng (`team_rounds`).
3. Vòng có `status`: `draft` → `scheduled` → `running` → `finished`, kèm `start_time`, `end_time`, `duration_minutes`. Server chặn nộp ngoài khung giờ. Thời gian tính theo **khung chung của vòng**, chưa có đồng hồ riêng từng thí sinh. Đồng bộ đồng hồ qua `WS /ws/rounds/{round_id}/timer`.
4. Khi vòng `running`, thí sinh lấy đề và nộp bài: mỗi **đội** một bài cho mỗi câu (`UNIQUE (team_id, question_id)`), ghi lại thí sinh nộp; nộp lại thì ghi đè.
   - Trắc nghiệm: chấm ngay khi nộp.
   - Tự luận (code tay): lưu `answer_text` + `language`, BTC chấm thủ công.
5. Câu hỏi sắp theo `question_order`, đáp án theo `label`. **Chưa xáo trộn.**
6. Điểm chỉ trả cho thí sinh khi vòng `finished`. **Chưa có công bố thủ công/hẹn giờ.** Bảng xếp hạng `/api/v1/leaderboard` cho thí sinh xem điểm trực tiếp, có thể lộ điểm trước khi công bố.
7. Kết thúc vòng, BTC cập nhật `team_rounds.status` (`qualified`/`eliminated`) và `final_rank`.

### Vòng chung kết `relay` (truyền tin)

Không có trong yêu cầu phỏng vấn, nhưng đã có backend đầy đủ (xem [open-decisions.md](open-decisions.md)):

- Mỗi đội có một phiên truyền tin (`relay_sessions`) với một thông điệp gốc do BTC chuẩn bị (`relay_messages`).
- Thông điệp đi qua các thành viên theo thứ tự (`relay_steps`): mỗi người nhận, rồi gửi lại cho người kế tiếp. Realtime qua `WS /ws/relay/{session_id}`, có REST dự phòng.
- Hệ thống tính độ giống (Levenshtein) giữa thông điệp cuối và gốc để tham khảo; điểm do BTC chốt.

### Chưa có

Mùa thi, gửi email, đổi mật khẩu lần đầu, xáo trộn, log gian lận, công bố có hẹn giờ, xuất kết quả.
