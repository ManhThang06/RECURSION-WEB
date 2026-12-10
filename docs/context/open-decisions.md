# Việc chưa chốt và chỗ code lệch mục tiêu

Nguồn mục tiêu: phỏng vấn chủ dự án (10/12/2026). Nguồn hiện trạng: code trong repo cùng thời điểm. Khi chốt một mục, cập nhật phần **Mục tiêu** của file chủ đề tương ứng và xóa mục ở đây.

## 1. Code lệch mục tiêu (cần quyết định giữ hay sửa)

| # | Mục tiêu | Hiện trạng | File chủ đề |
|---|----------|-----------|-------------|
| 1 | Google Drive API lưu ảnh đề, bài làm, kết quả xuất | Ảnh lưu Docker volume, tài liệu cũ ghi "thay cho Google Drive" | [architecture.md](architecture.md) |
| 2 | Nhiều mùa, mỗi mùa một theme | Không có mùa; `round_order` UNIQUE toàn cục | [seasons-themes.md](seasons-themes.md) |
| 3 | Vai trò giám khảo riêng | Chỉ `admin` và `student` | [roles-permissions.md](roles-permissions.md) |
| 4 | Nhiều giám khảo, điểm = trung bình cộng | Một `graded_by`, một `score` mỗi bài | [grading.md](grading.md) |
| 5 | Công bố thủ công hoặc hẹn giờ | Điểm hiện khi vòng `finished`; leaderboard thí sinh luôn hiện điểm | [exam-flow.md](exam-flow.md) |
| 6 | Gửi email tài khoản | Không có | [exam-flow.md](exam-flow.md) |
| 7 | Bắt đổi mật khẩu lần đầu | Không có | [roles-permissions.md](roles-permissions.md) |
| 8 | Một phiên đăng nhập | JWT stateless, đăng nhập nhiều nơi được | [anti-cheat.md](anti-cheat.md) |
| 9 | Phát hiện chuyển tab/fullscreen, xáo trộn đề | Không có | [anti-cheat.md](anti-cheat.md) |
| 10 | Tự luận kiến thức tổng hợp | `question_type = 'essay_code'`, có cột `language`, mô tả "code tay" | [grading.md](grading.md) |
| 11 | (Không nhắc tới) | Vòng chung kết truyền tin `relay` có backend đầy đủ | [exam-flow.md](exam-flow.md) |
| 12 | Thi theo đội | Mỗi đội một bài mỗi câu | [grading.md](grading.md) |
| 13 | Microservice, chia sau | Hai binary chia theo role, service con là crate thư viện | [architecture.md](architecture.md) |

## 2. Giả định có từ tài liệu cũ (chưa xác nhận)

1. **Chấm theo đội**: mỗi câu đội nộp một bài (ghi lại thí sinh nộp). Nếu chấm **cá nhân**, đổi unique key thành `(student_id, question_id)`.
2. Trắc nghiệm **chọn một đáp án**. Nếu có câu nhiều đáp án, cần bảng `submission_options`.
3. Tự luận "code tay" = gõ code dạng văn bản, **không chạy tự động**. Nếu cần chạy test case, thêm bảng `test_cases`.
4. Cách tính điểm truyền tin (độ giống, thời gian, số lần sai) chưa chốt nên `relay_sessions.score` do BTC ghi.
5. Chưa giới hạn số thành viên mỗi đội; nếu có, kiểm tra ở tầng ứng dụng hoặc trigger.

## 3. Câu hỏi mở

**Thi và đội**
- Đội bao nhiêu người? Thi cá nhân rồi cộng điểm đội, hay làm chung?
- Thời gian tính theo khung chung của vòng hay mỗi thí sinh một đồng hồ từ lúc bấm bắt đầu?
- Có cho sửa bài trước khi hết giờ không? (Hiện cho ghi đè.)
- Trắc nghiệm có câu nhiều đáp án, điểm âm không?

**Chấm và xếp hạng**
- Trung bình khi thiếu giám khảo; làm tròn mấy chữ số (DB đang `DECIMAL(6,2)`); chênh lệch lớn có chấm lại/phúc khảo không?
- Giám khảo có thấy điểm của nhau không?
- Cộng điểm giữa các vòng, xử lý hòa, xếp hạng đội hay cá nhân, thí sinh xem bảng xếp hạng khi nào?

**Chống gian lận**
- Vi phạm thì làm gì: chỉ ghi log, cảnh báo hay tự nộp bài? Thí sinh có thấy số lần vi phạm? Có trừ điểm?
- Nộp theo đội nhưng xáo đề theo thí sinh thì xử lý thế nào?

**Mùa và theme**
- Tài khoản dùng lại qua mùa hay tạo mới? Có chạy song song hai mùa?
- Xem mùa trước: thí sinh thấy những gì (đề đã công bố, bảng xếp hạng, bài làm của mình)? Có công khai cho người chưa đăng nhập không? (Frontend hiện để trong khu thí sinh.)
- Trang quản trị có theo theme không? Theme do dev viết hay BTC cấu hình?

**Hạ tầng**
- Tài khoản Google nào cho Drive (service account / Shared Drive)?
- Dịch vụ gửi email (SMTP, Gmail API...)?
- Định dạng xuất kết quả (Excel, CSV, Google Sheets)?
- Có chuyển sang migration (`sqlx migrate`) thay vì một file SQL?
