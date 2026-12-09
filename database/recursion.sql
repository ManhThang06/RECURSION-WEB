-- =====================================================================
-- Recursion — Cuộc thi tổng hợp kiến thức sinh viên
-- MySQL 8.0+  |  InnoDB  |  utf8mb4
-- =====================================================================
CREATE DATABASE IF NOT EXISTS recursion 
  CHARACTER SET utf8mb4
  COLLATE utf8mb4_unicode_ci;

USE recursion;

-- ---------------------------------------------------------------------
-- 1. admins — tài khoản Ban tổ chức (đăng nhập ở trang riêng)
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS admins (
  id            BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
  username      VARCHAR(50)     NOT NULL,
  password_hash VARCHAR(255)    NOT NULL COMMENT 'bcrypt/argon2, băm ở tầng ứng dụng',
  full_name     VARCHAR(100)    NOT NULL,
  is_active     TINYINT(1)      NOT NULL DEFAULT 1,
  last_login_at DATETIME        NULL,
  created_at    DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at    DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (id),
  UNIQUE KEY uq_admins_username (username)
) ENGINE=InnoDB;

-- ---------------------------------------------------------------------
-- 2. teams — đội thi
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS teams (
  id         BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
  name       VARCHAR(100)    NOT NULL,
  created_by BIGINT UNSIGNED NULL COMMENT 'admin tạo đội',
  created_at DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (id),
  UNIQUE KEY uq_teams_name (name),
  CONSTRAINT fk_teams_created_by FOREIGN KEY (created_by)
    REFERENCES admins (id) ON DELETE SET NULL
) ENGINE=InnoDB;

-- ---------------------------------------------------------------------
-- 3. students — sinh viên, đăng nhập bằng mssv + mật khẩu
--    Mỗi sinh viên thuộc đúng 1 đội (team_id NOT NULL)
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS students (
  id            BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
  mssv          VARCHAR(20)     NOT NULL COMMENT 'Mã số sinh viên, dùng để đăng nhập',
  password_hash VARCHAR(255)    NOT NULL COMMENT 'bcrypt/argon2, băm ở tầng ứng dụng',
  full_name     VARCHAR(100)    NOT NULL,
  team_id       BIGINT UNSIGNED NOT NULL,
  is_active     TINYINT(1)      NOT NULL DEFAULT 1,
  last_login_at DATETIME        NULL,
  created_by    BIGINT UNSIGNED NULL COMMENT 'admin thêm sinh viên',
  created_at    DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at    DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (id),
  UNIQUE KEY uq_students_mssv (mssv),
  UNIQUE KEY uq_students_id_team (id, team_id),   -- để FK phức hợp tham chiếu
  KEY idx_students_team (team_id),
  CONSTRAINT fk_students_team FOREIGN KEY (team_id)
    REFERENCES teams (id) ON DELETE RESTRICT,
  CONSTRAINT fk_students_created_by FOREIGN KEY (created_by)
    REFERENCES admins (id) ON DELETE SET NULL
) ENGINE=InnoDB;

-- ---------------------------------------------------------------------
-- 4. rounds — vòng thi
--    quiz  : trắc nghiệm + tự luận (code tay)
--    relay : chung kết truyền tin
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS rounds (
  id               BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
  name             VARCHAR(100)    NOT NULL,
  round_type       ENUM('quiz','relay') NOT NULL,
  round_order      INT UNSIGNED    NOT NULL COMMENT 'Thứ tự vòng (1,2,3,...)',
  description      TEXT            NULL,
  duration_minutes INT UNSIGNED    NULL COMMENT 'Thời gian làm bài (quiz)',
  start_time       DATETIME        NULL,
  end_time         DATETIME        NULL,
  status           ENUM('draft','scheduled','running','finished') NOT NULL DEFAULT 'draft',
  created_by       BIGINT UNSIGNED NULL,
  created_at       DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at       DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (id),
  UNIQUE KEY uq_rounds_order (round_order),
  CONSTRAINT chk_rounds_time CHECK (end_time IS NULL OR start_time IS NULL OR end_time > start_time),
  CONSTRAINT fk_rounds_created_by FOREIGN KEY (created_by)
    REFERENCES admins (id) ON DELETE SET NULL
) ENGINE=InnoDB;

-- ---------------------------------------------------------------------
-- 5. team_rounds — đội nào tham gia vòng nào + kết quả vòng
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS team_rounds (
  team_id    BIGINT UNSIGNED NOT NULL,
  round_id   BIGINT UNSIGNED NOT NULL,
  status     ENUM('participating','qualified','eliminated') NOT NULL DEFAULT 'participating',
  final_rank INT UNSIGNED    NULL,
  created_at DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (team_id, round_id),
  KEY idx_team_rounds_round (round_id),
  CONSTRAINT fk_team_rounds_team  FOREIGN KEY (team_id)  REFERENCES teams (id)  ON DELETE CASCADE,
  CONSTRAINT fk_team_rounds_round FOREIGN KEY (round_id) REFERENCES rounds (id) ON DELETE CASCADE
) ENGINE=InnoDB;

-- ---------------------------------------------------------------------
-- 6. questions — câu hỏi của vòng quiz
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS questions (
  id               BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
  round_id         BIGINT UNSIGNED NOT NULL,
  question_type    ENUM('multiple_choice','essay_code') NOT NULL,
  content          TEXT            NOT NULL COMMENT 'Đề bài (có thể là markdown)',
  points           DECIMAL(6,2)    NOT NULL DEFAULT 1.00,
  question_order   INT UNSIGNED    NOT NULL DEFAULT 1,
  reference_answer TEXT            NULL COMMENT 'Đáp án/barem tham khảo cho tự luận, chỉ BTC xem',
  created_by       BIGINT UNSIGNED NULL,
  created_at       DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at       DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (id),
  UNIQUE KEY uq_questions_id_round (id, round_id),   -- để FK phức hợp tham chiếu
  UNIQUE KEY uq_questions_round_order (round_id, question_order),
  CONSTRAINT chk_questions_points CHECK (points >= 0),
  CONSTRAINT fk_questions_round FOREIGN KEY (round_id)
    REFERENCES rounds (id) ON DELETE CASCADE,
  CONSTRAINT fk_questions_created_by FOREIGN KEY (created_by)
    REFERENCES admins (id) ON DELETE SET NULL
) ENGINE=InnoDB;

-- ---------------------------------------------------------------------
-- 7. question_options — đáp án của câu trắc nghiệm
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS question_options (
  id           BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
  question_id  BIGINT UNSIGNED NOT NULL,
  label        CHAR(1)         NOT NULL COMMENT 'A, B, C, D...',
  content      TEXT            NOT NULL,
  is_correct   TINYINT(1)      NOT NULL DEFAULT 0,
  PRIMARY KEY (id),
  UNIQUE KEY uq_options_id_question (id, question_id),  -- để FK phức hợp tham chiếu
  UNIQUE KEY uq_options_question_label (question_id, label),
  CONSTRAINT fk_options_question FOREIGN KEY (question_id)
    REFERENCES questions (id) ON DELETE CASCADE
) ENGINE=InnoDB;

-- ---------------------------------------------------------------------
-- 8. submissions — bài làm của đội cho từng câu
--    Trắc nghiệm: selected_option_id; tự luận: answer_text (code gõ tay)
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS submissions (
  id                 BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
  round_id           BIGINT UNSIGNED NOT NULL,
  question_id        BIGINT UNSIGNED NOT NULL,
  team_id            BIGINT UNSIGNED NOT NULL,
  student_id         BIGINT UNSIGNED NOT NULL COMMENT 'Sinh viên thực hiện nộp',
  selected_option_id BIGINT UNSIGNED NULL     COMMENT 'Dùng cho trắc nghiệm',
  answer_text        MEDIUMTEXT      NULL     COMMENT 'Dùng cho tự luận (code)',
  language           VARCHAR(30)     NULL     COMMENT 'Ngôn ngữ lập trình của bài tự luận',
  is_correct         TINYINT(1)      NULL     COMMENT 'Trắc nghiệm: tự chấm; tự luận: NULL đến khi chấm',
  score              DECIMAL(6,2)    NULL,
  graded_by          BIGINT UNSIGNED NULL     COMMENT 'Admin chấm tự luận',
  graded_at          DATETIME        NULL,
  feedback           TEXT            NULL,
  submitted_at       DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at         DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (id),
  UNIQUE KEY uq_submissions_team_question (team_id, question_id),
  KEY idx_submissions_round (round_id),
  KEY idx_submissions_student (student_id),
  KEY idx_submissions_question (question_id),
  KEY idx_submissions_option (selected_option_id, question_id),
  CONSTRAINT fk_submissions_question_round FOREIGN KEY (question_id, round_id)
    REFERENCES questions (id, round_id),
  CONSTRAINT fk_submissions_option FOREIGN KEY (selected_option_id, question_id)
    REFERENCES question_options (id, question_id),
  CONSTRAINT fk_submissions_team_round FOREIGN KEY (team_id, round_id)
    REFERENCES team_rounds (team_id, round_id),
  CONSTRAINT fk_submissions_student_team FOREIGN KEY (student_id, team_id)
    REFERENCES students (id, team_id),
  CONSTRAINT fk_submissions_graded_by FOREIGN KEY (graded_by)
    REFERENCES admins (id) ON DELETE SET NULL
) ENGINE=InnoDB;

-- ---------------------------------------------------------------------
-- 9. relay_messages — ngân hàng thông điệp gốc cho chung kết truyền tin
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS relay_messages (
  id         BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
  round_id   BIGINT UNSIGNED NOT NULL,
  title      VARCHAR(100)    NULL,
  content    TEXT            NOT NULL COMMENT 'Thông điệp gốc',
  created_by BIGINT UNSIGNED NULL,
  created_at DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (id),
  KEY idx_relay_messages_round (round_id),
  CONSTRAINT fk_relay_messages_round FOREIGN KEY (round_id)
    REFERENCES rounds (id) ON DELETE CASCADE,
  CONSTRAINT fk_relay_messages_created_by FOREIGN KEY (created_by)
    REFERENCES admins (id) ON DELETE SET NULL
) ENGINE=InnoDB;

-- ---------------------------------------------------------------------
-- 10. relay_sessions — một lượt chơi truyền tin của một đội
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS relay_sessions (
  id                 BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
  round_id           BIGINT UNSIGNED NOT NULL,
  team_id            BIGINT UNSIGNED NOT NULL,
  message_id         BIGINT UNSIGNED NOT NULL COMMENT 'Thông điệp gốc',
  status             ENUM('waiting','running','finished','aborted') NOT NULL DEFAULT 'waiting',
  final_message      TEXT            NULL COMMENT 'Thông điệp nhận được ở cuối chuỗi',
  similarity_percent DECIMAL(5,2)    NULL COMMENT 'Độ giống giữa thông điệp gốc và cuối',
  score              DECIMAL(6,2)    NULL,
  started_at         DATETIME        NULL,
  ended_at           DATETIME        NULL,
  created_at         DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at         DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (id),
  UNIQUE KEY uq_relay_sessions_round_team (round_id, team_id),
  UNIQUE KEY uq_relay_sessions_id_team (id, team_id),   -- để FK phức hợp tham chiếu
  KEY idx_relay_sessions_message (message_id),
  CONSTRAINT chk_relay_similarity CHECK (similarity_percent IS NULL OR similarity_percent BETWEEN 0 AND 100),
  CONSTRAINT fk_relay_sessions_team_round FOREIGN KEY (team_id, round_id)
    REFERENCES team_rounds (team_id, round_id),
  CONSTRAINT fk_relay_sessions_message FOREIGN KEY (message_id)
    REFERENCES relay_messages (id)
) ENGINE=InnoDB;

-- ---------------------------------------------------------------------
-- 11. relay_steps — từng bước trong chuỗi truyền tin
--     step_order = 1 là người nhận thông điệp gốc
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS relay_steps (
  id                 BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
  session_id         BIGINT UNSIGNED NOT NULL,
  team_id            BIGINT UNSIGNED NOT NULL,
  student_id         BIGINT UNSIGNED NOT NULL,
  step_order         INT UNSIGNED    NOT NULL,
  received_message   TEXT            NULL,
  sent_message       TEXT            NULL,
  similarity_percent DECIMAL(5,2)    NULL COMMENT 'Độ giống so với thông điệp gốc',
  received_at        DATETIME        NULL,
  sent_at            DATETIME        NULL,
  PRIMARY KEY (id),
  UNIQUE KEY uq_relay_steps_session_order (session_id, step_order),
  UNIQUE KEY uq_relay_steps_session_student (session_id, student_id),
  KEY idx_relay_steps_student (student_id),
  CONSTRAINT chk_relay_step_order CHECK (step_order >= 1),
  CONSTRAINT chk_relay_step_similarity CHECK (similarity_percent IS NULL OR similarity_percent BETWEEN 0 AND 100),
  CONSTRAINT fk_relay_steps_session_team FOREIGN KEY (session_id, team_id)
    REFERENCES relay_sessions (id, team_id) ON DELETE CASCADE,
  CONSTRAINT fk_relay_steps_student_team FOREIGN KEY (student_id, team_id)
    REFERENCES students (id, team_id)
) ENGINE=InnoDB;

-- =====================================================================
-- VIEWS
-- =====================================================================

-- Điểm quiz của từng đội theo từng vòng
CREATE OR REPLACE VIEW v_team_round_scores AS
SELECT
  s.team_id,
  s.round_id,
  COUNT(*)                          AS answered_count,
  SUM(s.is_correct = 1)             AS correct_count,
  COALESCE(SUM(s.score), 0)         AS total_score,
  SUM(s.score IS NULL)              AS ungraded_count
FROM submissions s
GROUP BY s.team_id, s.round_id;

-- Bảng xếp hạng tổng (quiz + truyền tin)
CREATE OR REPLACE VIEW v_leaderboard AS
SELECT
  t.id                                                   AS team_id,
  t.name                                                 AS team_name,
  COALESCE(q.quiz_score, 0)                              AS quiz_score,
  COALESCE(r.relay_score, 0)                             AS relay_score,
  COALESCE(q.quiz_score, 0) + COALESCE(r.relay_score, 0) AS total_score
FROM teams t
LEFT JOIN (
  SELECT team_id, SUM(score) AS quiz_score
  FROM submissions
  GROUP BY team_id
) q ON q.team_id = t.id
LEFT JOIN (
  SELECT team_id, SUM(score) AS relay_score
  FROM relay_sessions
  GROUP BY team_id
) r ON r.team_id = t.id
ORDER BY total_score DESC;
