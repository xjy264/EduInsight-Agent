CREATE DATABASE IF NOT EXISTS eduinsight DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
USE eduinsight;

DROP TABLE IF EXISTS learning_report;
DROP TABLE IF EXISTS student_exam_summary;
DROP TABLE IF EXISTS student_question_score;
DROP TABLE IF EXISTS exam_question;
DROP TABLE IF EXISTS exam;
DROP TABLE IF EXISTS student;

CREATE TABLE student (
  id BIGINT PRIMARY KEY AUTO_INCREMENT,
  name VARCHAR(64) NOT NULL,
  student_no VARCHAR(64) NOT NULL,
  grade VARCHAR(32) NOT NULL,
  class_name VARCHAR(64) NOT NULL,
  gender VARCHAR(16),
  remark VARCHAR(500),
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  UNIQUE KEY uk_student_no (student_no)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE exam (
  id BIGINT PRIMARY KEY AUTO_INCREMENT,
  exam_name VARCHAR(128) NOT NULL,
  subject VARCHAR(64) NOT NULL,
  grade VARCHAR(32) NOT NULL,
  class_name VARCHAR(64) NOT NULL,
  exam_date DATE,
  description VARCHAR(1000),
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE exam_question (
  id BIGINT PRIMARY KEY AUTO_INCREMENT,
  exam_id BIGINT NOT NULL,
  question_no VARCHAR(32) NOT NULL,
  question_text TEXT NOT NULL,
  full_score DECIMAL(8,2) NOT NULL DEFAULT 0,
  question_type VARCHAR(64),
  main_knowledge_point VARCHAR(128),
  secondary_knowledge_points JSON,
  ability_dimensions JSON,
  difficulty VARCHAR(32),
  ai_confidence DECIMAL(5,4),
  ai_reason VARCHAR(1000),
  teacher_confirmed TINYINT(1) NOT NULL DEFAULT 0,
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  UNIQUE KEY uk_exam_question_no (exam_id, question_no),
  KEY idx_exam_question_exam_id (exam_id),
  CONSTRAINT fk_exam_question_exam FOREIGN KEY (exam_id) REFERENCES exam(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE student_question_score (
  id BIGINT PRIMARY KEY AUTO_INCREMENT,
  student_id BIGINT NOT NULL,
  exam_id BIGINT NOT NULL,
  question_id BIGINT NOT NULL,
  score DECIMAL(8,2) NOT NULL,
  full_score DECIMAL(8,2) NOT NULL,
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  UNIQUE KEY uk_student_exam_question (student_id, exam_id, question_id),
  KEY idx_score_exam_id (exam_id),
  KEY idx_score_student_id (student_id),
  CONSTRAINT fk_score_student FOREIGN KEY (student_id) REFERENCES student(id) ON DELETE CASCADE,
  CONSTRAINT fk_score_exam FOREIGN KEY (exam_id) REFERENCES exam(id) ON DELETE CASCADE,
  CONSTRAINT fk_score_question FOREIGN KEY (question_id) REFERENCES exam_question(id) ON DELETE CASCADE,
  CONSTRAINT ck_score_range CHECK (score >= 0 AND score <= full_score)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE student_exam_summary (
  id BIGINT PRIMARY KEY AUTO_INCREMENT,
  student_id BIGINT NOT NULL,
  exam_id BIGINT NOT NULL,
  total_score DECIMAL(8,2) NOT NULL DEFAULT 0,
  full_score DECIMAL(8,2) NOT NULL DEFAULT 0,
  score_rate DECIMAL(8,4) NOT NULL DEFAULT 0,
  class_rank INT,
  remark VARCHAR(1000),
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  UNIQUE KEY uk_student_exam_summary (student_id, exam_id),
  CONSTRAINT fk_summary_student FOREIGN KEY (student_id) REFERENCES student(id) ON DELETE CASCADE,
  CONSTRAINT fk_summary_exam FOREIGN KEY (exam_id) REFERENCES exam(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE learning_report (
  id BIGINT PRIMARY KEY AUTO_INCREMENT,
  student_id BIGINT NOT NULL,
  exam_id BIGINT NOT NULL,
  report_type VARCHAR(32) NOT NULL,
  report_title VARCHAR(200) NOT NULL,
  report_content MEDIUMTEXT NOT NULL,
  report_data_json JSON,
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  KEY idx_report_student_id (student_id),
  KEY idx_report_exam_id (exam_id),
  CONSTRAINT fk_report_student FOREIGN KEY (student_id) REFERENCES student(id) ON DELETE CASCADE,
  CONSTRAINT fk_report_exam FOREIGN KEY (exam_id) REFERENCES exam(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
