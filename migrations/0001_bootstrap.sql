-- 0001_bootstrap
-- Migração inicial benigna do EP-000 (bootstrap).
-- Não cria tabelas de negócio: cada Bounded Context adiciona suas próprias
-- migrations (ownership por módulo, DEC-001). Este arquivo existe para
-- validar que `sqlx::migrate!("../../migrations")` compila e roda no boot.
SELECT 1;
