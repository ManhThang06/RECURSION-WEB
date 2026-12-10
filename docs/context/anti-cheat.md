# Chống gian lận

## Mục tiêu

| Biện pháp | Mô tả |
|-----------|-------|
| Phát hiện chuyển tab | Frontend bắt `visibilitychange` / `blur`, gửi về server ghi log kèm thời điểm. |
| Phát hiện thoát fullscreen | Yêu cầu vào fullscreen khi bắt đầu thi; bắt `fullscreenchange`, ghi log khi thoát. |
| Một phiên đăng nhập | Mỗi tài khoản chỉ một phiên hoạt động; đăng nhập nơi khác thì phiên cũ bị vô hiệu. |
| Xáo trộn | Xáo thứ tự câu hỏi và đáp án cho từng thí sinh, cố định theo thí sinh + vòng để tải lại trang không đổi. |

**Đã loại bỏ**: giám sát bằng camera.

Nguyên tắc: sự kiện phía client chỉ để **ghi nhận và cảnh báo**; server lưu và là nơi quyết định. BTC xem log và tự xử lý.

## Hiện trạng

Đã có (bảo vệ phía server):

- Thời gian làm bài do server quyết định, chặn nộp ngoài khung giờ.
- Không gửi `is_correct`, `reference_answer`, `relay_messages.content` xuống thí sinh khi đang thi.

**Chưa có**:

- Một phiên: JWT stateless, không lưu phiên trong DB, đăng nhập được nhiều nơi. Gợi ý: lưu `session_id`/`token_version` và kiểm tra ở extractor `StudentUser`.
- Log gian lận: chưa có bảng, chưa có endpoint. Gợi ý: bảng `proctor_events (student_id, round_id, event_type, occurred_at, meta)`.
- Xáo trộn câu hỏi/đáp án.

Câu hỏi mở (xử lý khi vi phạm, nộp theo đội vs xáo theo thí sinh): [open-decisions.md](open-decisions.md).
