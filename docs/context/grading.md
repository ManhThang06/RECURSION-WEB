# Chấm điểm và xếp hạng

## Mục tiêu

- **Trắc nghiệm**: tự chấm ngay khi nộp, kết quả **ẩn** với thí sinh đến khi BTC công bố (thủ công hoặc hẹn giờ).
- **Tự luận**: gõ trực tiếp trên hệ thống. **Nhiều giám khảo** có thể chấm cùng một bài; **điểm cuối = trung bình cộng** điểm các giám khảo. Cũng chỉ hiện sau khi công bố.
- **Xếp hạng**: có bảng xếp hạng qua nhiều vòng.

Các quy tắc chưa chốt (làm tròn, thiếu giám khảo, hòa điểm, cộng điểm giữa vòng...): [open-decisions.md](open-decisions.md).

## Hiện trạng

- Trắc nghiệm: **chọn một đáp án**; đúng thì `score = questions.points`, sai thì 0.
- Tự luận: **một giám khảo, một điểm** trên `submissions` (`score`, `feedback`, `graded_by`, `graded_at`), chấm qua `PATCH /api/v1/admin/submissions/{id}/grade`. Chấm lại thì ghi đè. Chưa chạy test case tự động. **Chưa hỗ trợ nhiều giám khảo và trung bình cộng.** Gợi ý: bảng `essay_grades (submission_id, grader_id, score, feedback, graded_at)` với `UNIQUE (submission_id, grader_id)`, `submissions.score` = AVG.
- Điểm tính **theo đội** (mỗi đội một bài mỗi câu).
- Truyền tin: `relay_sessions.score` do BTC nhập; `similarity_percent` (Levenshtein) để tham khảo.
- Xếp hạng: view `v_team_round_scores` (điểm quiz theo đội và vòng) và `v_leaderboard` (quiz + relay). Cả hai cộng mọi điểm, **kể cả chưa công bố**, mọi vòng ngang nhau.
- Thí sinh thấy điểm bài mình khi vòng `finished`; bảng xếp hạng luôn mở.
