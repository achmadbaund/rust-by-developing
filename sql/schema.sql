-- ============================================================
-- Merhaba OBS Database Schema Reference
-- ============================================================
-- This is a reference schema for the Merhaba OBS database.
-- The actual database is hosted on TiDB Cloud.
-- ============================================================

-- User Roles Table
CREATE TABLE IF NOT EXISTS `user_role` (
  `id` int NOT NULL AUTO_INCREMENT,
  `role` varchar(100) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Insert default roles
INSERT INTO `user_role` (`id`, `role`) VALUES
(1, 'Admin'),
(2, 'A-1'),
(3, 'A-2'),
(4, 'B-1'),
(5, 'B-2'),
(6, 'DENEME');

-- Lessons Table
CREATE TABLE IF NOT EXISTS `user_lesson` (
  `id` int NOT NULL AUTO_INCREMENT,
  `lesson` varchar(50) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Insert default lessons
INSERT INTO `user_lesson` (`id`, `lesson`) VALUES
(1, 'A-1'),
(2, 'A-2'),
(3, 'B-1'),
(4, 'B-2'),
(5, 'Mini sınıf');

-- Sub-Lessons Table
CREATE TABLE IF NOT EXISTS `user_sub_lesson` (
  `id` int NOT NULL AUTO_INCREMENT,
  `lesson_id` int NOT NULL,
  `title` varchar(255) NOT NULL,
  `description` text,
  PRIMARY KEY (`id`),
  FOREIGN KEY (`lesson_id`) REFERENCES `user_lesson`(`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Users Table
CREATE TABLE IF NOT EXISTS `user` (
  `id` int NOT NULL AUTO_INCREMENT,
  `fullname` varchar(255) NOT NULL,
  `email` varchar(255) NOT NULL UNIQUE,
  `password` varchar(255) NOT NULL,
  `no_siswa` varchar(20) DEFAULT NULL,
  `city` varchar(50) DEFAULT NULL,
  `phone_num` varchar(20) DEFAULT NULL,
  `start_date` datetime DEFAULT NULL,
  `end_date` datetime DEFAULT NULL,
  `role_id` int NOT NULL DEFAULT 2,
  `status` varchar(50) NOT NULL DEFAULT 'Active',
  `lesson_time` int DEFAULT NULL,
  `gender` varchar(20) DEFAULT NULL,
  `status_pembayaran` varchar(50) DEFAULT NULL,
  `kekurangan` int DEFAULT NULL,
  `image` varchar(255) DEFAULT NULL,
  `session_id` varchar(255) DEFAULT NULL,
  `last_login` datetime DEFAULT NULL,
  `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  FOREIGN KEY (`role_id`) REFERENCES `user_role`(`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Create index on email for faster lookups
CREATE INDEX idx_user_email ON `user`(`email`);
CREATE INDEX idx_user_no_siswa ON `user`(`no_siswa`);
CREATE INDEX idx_user_role_id ON `user`(`role_id`);

-- Listening/Audio Materials Table
CREATE TABLE IF NOT EXISTS `listening` (
  `id` int NOT NULL AUTO_INCREMENT,
  `user_sub_lesson_id` int DEFAULT NULL,
  `judul` varchar(255) NOT NULL,
  `sub_judul` varchar(255) DEFAULT NULL,
  `dialog` text,
  `kelimeler` text,
  `audio` varchar(255) NOT NULL,
  `created` datetime DEFAULT NULL,
  `updated` datetime DEFAULT NULL,
  PRIMARY KEY (`id`),
  FOREIGN KEY (`user_sub_lesson_id`) REFERENCES `user_sub_lesson`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Video Materials Table
CREATE TABLE IF NOT EXISTS `video` (
  `id` int NOT NULL AUTO_INCREMENT,
  `lesson_id` int NOT NULL,
  `topik` varchar(50) NOT NULL COMMENT 'Ders or Ek Videolar',
  `title` varchar(255) NOT NULL,
  `description` text,
  `link` varchar(500) NOT NULL,
  `is_active` int DEFAULT 1,
  PRIMARY KEY (`id`),
  FOREIGN KEY (`lesson_id`) REFERENCES `user_lesson`(`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Handbook Materials Table
CREATE TABLE IF NOT EXISTS `user_sub_handbook` (
  `id` int NOT NULL AUTO_INCREMENT,
  `lesson_id` int NOT NULL,
  `title` varchar(255) NOT NULL,
  `description` text,
  `link` varchar(500) NOT NULL,
  `gambar` varchar(255) DEFAULT NULL COMMENT 'Cover image filename',
  `is_active` int DEFAULT 1,
  PRIMARY KEY (`id`),
  FOREIGN KEY (`lesson_id`) REFERENCES `user_lesson`(`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ============================================================
-- Sample Data for Testing
-- ============================================================

-- Insert sample admin user (password: admin123)
-- Note: Password is bcrypt hashed, change this in production!
INSERT INTO `user` (`fullname`, `email`, `password`, `role_id`, `status`) VALUES
('Administrator', 'admin@merhaba.com', '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewY5GyYzpLaEmc0G', 1, 'Active');

-- Insert sample sub-lessons for A-1
INSERT INTO `user_sub_lesson` (`lesson_id`, `title`, `description`) VALUES
(1, 'Introduction & Greetings', 'Basic Turkish greetings and introductions'),
(1, 'Alphabet & Pronunciation', 'Turkish alphabet and basic pronunciation'),
(1, 'Numbers 1-100', 'Counting in Turkish'),
(1, 'Days & Months', 'Days of the week and months of the year');

-- Insert sample audio materials
INSERT INTO `listening` (`user_sub_lesson_id`, `judul`, `sub_judul`, `dialog`, `kelimeler`, `audio`, `created`, `updated`) VALUES
(1, 'Greetings', 'Merhaba', 'Merhaba! Nasılsınız?', 'Merhaba, Nasılsınız, İyiyim', 'greetings.mp3', NOW(), NOW()),
(2, 'Alphabet', 'Harfler', 'A B C Ç D E', 'A, B, C, Ç, D, E', 'alphabet.mp3', NOW(), NOW());

-- Insert sample video materials
INSERT INTO `video` (`lesson_id`, `topik`, `title`, `description`, `link`, `is_active`) VALUES
(1, 'Ders', 'Turkish Alphabet', 'Learn the Turkish alphabet', 'https://www.youtube.com/watch?v=example1', 1),
(1, 'Ders', 'Basic Greetings', 'Common Turkish greetings', 'https://www.youtube.com/watch?v=example2', 1),
(1, 'Ek Videolar', 'Practice Session', 'Practice pronunciation', 'https://www.youtube.com/watch?v=example3', 1);

-- Insert sample handbook materials
INSERT INTO `user_sub_handbook` (`lesson_id`, `title`, `description`, `link`, `gambar`, `is_active`) VALUES
(1, 'Turkish Grammar A1', 'Comprehensive grammar guide for beginners', 'https://drive.google.com/file/d/example1', 'grammar-a1-cover.jpg', 1),
(1, 'Vocabulary Book A1', 'Essential vocabulary for A1 level', 'https://drive.google.com/file/d/example2', 'vocab-a1-cover.jpg', 1);

-- ============================================================
-- Useful Queries
-- ============================================================

-- View all users with their roles
-- SELECT u.*, r.role FROM user u LEFT JOIN user_role r ON u.role_id = r.id;

-- View all students (non-admin)
-- SELECT * FROM user WHERE role_id != 1;

-- View active students by lesson
-- SELECT u.*, r.role FROM user u
-- LEFT JOIN user_role r ON u.role_id = r.id
-- WHERE u.status = 'Active' AND u.role_id IN (2, 3, 4, 5, 6)
-- ORDER BY u.role_id, u.fullname;

-- View audio materials with sub-lesson info
-- SELECT l.*, usl.title as sub_lesson_title, ul.lesson as lesson_name
-- FROM listening l
-- LEFT JOIN user_sub_lesson usl ON l.user_sub_lesson_id = usl.id
-- LEFT JOIN user_lesson ul ON usl.lesson_id = ul.id
-- ORDER BY l.id DESC;

-- View videos with lesson info
-- SELECT v.*, ul.lesson as lesson_name
-- FROM video v
-- LEFT JOIN user_lesson ul ON v.lesson_id = ul.id
-- ORDER BY v.id DESC;

-- View handbooks with lesson info
-- SELECT h.*, ul.lesson as lesson_name
-- FROM user_sub_handbook h
-- LEFT JOIN user_lesson ul ON h.lesson_id = ul.id
-- ORDER BY h.id DESC;

-- Count materials by type
-- SELECT
--   (SELECT COUNT(*) FROM listening) as audio_count,
--   (SELECT COUNT(*) FROM video) as video_count,
--   (SELECT COUNT(*) FROM user_sub_handbook) as handbook_count,
--   (SELECT COUNT(*) FROM user WHERE role_id != 1) as student_count;
