-- V010__emergence_rating_dimensions.sql
-- 涌现评分四维度：impact / coherence / cost / urgency。
--
-- 需求（docs/需求说明书.md §3.3）：涌现评分必须完整覆盖四维度，任一缺失不得 decide。
-- 旧行仅写入了单一 rating，此处做保守均匀回填：把旧 rating 复制为四维，
-- 避免旧 rated 行在升级后既无法 decide（缺维）又无法重 rate（rated→rated 非法）的死锁。
--
-- 注意（CLAUDE.md §9）：SQLite schema、迁移文件名均为非稳定实现细节，不作为跨层契约。

ALTER TABLE emergences ADD COLUMN impact    INTEGER CHECK(impact    >= 0 AND impact    <= 10);
ALTER TABLE emergences ADD COLUMN coherence INTEGER CHECK(coherence >= 0 AND coherence <= 10);
ALTER TABLE emergences ADD COLUMN cost      INTEGER CHECK(cost      >= 0 AND cost      <= 10);
ALTER TABLE emergences ADD COLUMN urgency   INTEGER CHECK(urgency   >= 0 AND urgency   <= 10);

UPDATE emergences
SET impact = rating, coherence = rating, cost = rating, urgency = rating
WHERE rating IS NOT NULL AND impact IS NULL;
