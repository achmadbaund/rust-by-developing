-- SQL Query untuk mencari user merahasmg00
-- Jalankan di TiDB Cloud

-- Cari user dengan nama mirip
SELECT id, fullname, email, no_siswa, status
FROM user
WHERE fullname LIKE '%merahasmg%'
   OR fullname LIKE '%merhaba%'
   OR email LIKE '%merahasmg%'
ORDER BY id DESC;

-- Jika ketemu, reset password
UPDATE user
SET password = '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewY5GyYzpLaEmc0G'
WHERE fullname = 'NAMA_LENGKAP_USER';

-- Password baru: merhaba123
