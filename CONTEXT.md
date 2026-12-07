# Recursion — Context hệ thống

## 1. Tổng quan

**Recursion** là website phục vụ cuộc thi tổng hợp kiến thức dành cho sinh viên. Thí sinh thi theo **đội**. Cuộc thi gồm nhiều vòng:

| Vòng | Loại | Hình thức |
|------|------|-----------|
| Các vòng đầu | `quiz` | Trắc nghiệm + tự luận (viết code tay) |
| Vòng chung kết | `relay` | Trò chơi **truyền tin** |

## 2. Đối tượng sử dụng

### 2.1. Ban tổ chức (BTC / admin)
- Có **trang đăng nhập riêng**, tách biệt với trang của sinh viên (bảng `admins`).
- Tạo đội thi, thêm sinh viên vào đội và đặt mật khẩu ban đầu cho từng sinh viên.
- Tạo vòng thi, ngân hàng câu hỏi, chọn đội vào vòng, chấm tự luận, quản lý vòng chung kết.

### 2.2. Sinh viên (thí sinh)
- **Không có chức năng tự đăng ký.** Chỉ đăng nhập bằng tài khoản do BTC cấp.
- Đăng nhập bằng **MSSV + mật khẩu**.
- Mỗi sinh viên thuộc **đúng 1 đội** (`students.team_id NOT NULL`).
- Làm bài thi theo từng vòng; ở chung kết tham gia chuỗi truyền tin cùng đội.

## 3. Xác thực & bảo mật

- Mật khẩu **luôn được băm ở tầng ứng dụng** (khuyến nghị `bcrypt` hoặc `argon2id`) trước khi lưu vào cột `password_hash`. Tuyệt đối không lưu plaintext, không log mật khẩu.
- `mssv` là duy nhất (UNIQUE) và là định danh đăng nhập.
- Hai luồng đăng nhập riêng: `/admin/login` (bảng `admins`) và `/login` (bảng `students`), phát token/session với **role** khác nhau.
- Sinh viên chỉ được xem câu hỏi của vòng đang mở (`rounds.status = 'running'`) và chỉ khi đội của họ có trong `team_rounds` của vòng đó.
- Đáp án đúng (`question_options.is_correct`, `questions.reference_answer`) **không bao giờ** trả về phía sinh viên trong lúc thi.

## 4. Luồng chính

1. BTC tạo đội → thêm sinh viên (MSSV, họ tên, mật khẩu đã băm) vào đội.
2. BTC tạo vòng thi (`rounds`), soạn câu hỏi, gán đội vào vòng (`team_rounds`).
3. Khi vòng chuyển sang `running`, sinh viên đăng nhập và làm bài; mỗi câu một bản ghi `submissions`.
   - Trắc nghiệm: hệ thống tự chấm (`is_correct`, `score`).
   - Tự luận (code tay): lưu văn bản code vào `answer_text`, BTC chấm thủ công (`graded_by`, `graded_at`, `score`).
4. Kết thúc vòng, BTC cập nhật `team_rounds.status` (`qualified` / `eliminated`) và xếp hạng.
5. Chung kết (`relay`): mỗi đội có một phiên truyền tin (`relay_sessions`); thông điệp gốc đi qua các thành viên theo thứ tự (`relay_steps`), mỗi người nhận thông điệp, chuyển lại cho người kế tiếp. Điểm tính theo độ chính xác của thông điệp cuối so với thông điệp gốc và/hoặc thời gian.

## 5. Mô hình dữ liệu (file `recursion.sql`)

| Bảng | Mô tả |
|------|-------|
| `admins` | Tài khoản BTC |
| `teams` | Đội thi |
| `students` | Sinh viên (đăng nhập bằng `mssv`), mỗi người thuộc 1 đội |
| `rounds` | Vòng thi, có `round_type` = `quiz` hoặc `relay`, thứ tự, thời gian, trạng thái |
| `team_rounds` | Đội nào tham gia vòng nào, kết quả (`qualified`/`eliminated`), hạng |
| `questions` | Câu hỏi của vòng quiz: `multiple_choice` hoặc `essay_code` |
| `question_options` | Các đáp án của câu trắc nghiệm, cột `is_correct` đánh dấu đáp án đúng |
| `submissions` | Bài làm của đội cho từng câu (kèm sinh viên nộp) |
| `relay_messages` | Ngân hàng thông điệp gốc do BTC chuẩn bị cho chung kết |
| `relay_sessions` | Một lượt chơi truyền tin của một đội |
| `relay_steps` | Từng bước truyền tin: sinh viên nào, nhận gì, gửi gì |

View: `v_team_round_scores` (điểm quiz theo đội và vòng), `v_leaderboard` (bảng xếp hạng tổng).

### Ràng buộc toàn vẹn đáng chú ý
- Khóa ngoại phức hợp bảo đảm: sinh viên nộp bài **phải thuộc đúng đội** nộp; đáp án chọn **phải thuộc đúng câu hỏi**; câu hỏi **phải thuộc đúng vòng**; đội **phải được gán vào vòng** mới nộp bài / chơi truyền tin được.
- `UNIQUE (team_id, question_id)` trong `submissions`: mỗi đội chỉ có **một** bài nộp chính thức cho mỗi câu.
- Trong một phiên truyền tin, mỗi sinh viên chỉ đứng ở một vị trí và mỗi vị trí chỉ có một người.

## 6. Giả định (cần xác nhận với nhóm)

1. **Chấm điểm theo đội**: mỗi câu đội nộp một đáp án (sinh viên nào nộp thì được ghi lại trong `student_id`). Nếu cuộc thi chấm **cá nhân**, đổi unique key thành `(student_id, question_id)`.
2. Trắc nghiệm là **chọn một đáp án**. Nếu có câu chọn nhiều đáp án, cần bảng `submission_options`.
3. Tự luận "code tay" nghĩa là sinh viên gõ code dạng văn bản, **không chạy tự động** (BTC chấm tay). Nếu sau này cần chạy test case, thêm bảng `test_cases`.
4. Cách tính điểm truyền tin (độ giống thông điệp, thời gian, số lần sai) chưa chốt nên `relay_sessions.score` do BTC/ứng dụng ghi vào.
5. Chưa quy định giới hạn số thành viên mỗi đội; nếu có, kiểm tra ở tầng ứng dụng hoặc bằng trigger.
6. Chưa có dữ liệu mẫu cho `admins`, vì hash mật khẩu phải được sinh bằng thuật toán của ứng dụng. Hãy tạo tài khoản admin đầu tiên bằng script seed.

## 7. Công nghệ

- CSDL: **MySQL 8.0+**, engine InnoDB, charset `utf8mb4` (hỗ trợ tiếng Việt có dấu và code).
- Thời gian lưu dạng `DATETIME`/`TIMESTAMP`; nên thống nhất lưu UTC và chuyển múi giờ (Asia/Ho_Chi_Minh) ở tầng hiển thị.
