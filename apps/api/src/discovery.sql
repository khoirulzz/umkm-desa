-- Rank only eligible IDs before fetching images and other product details.
WITH candidates AS (
  SELECT p.id, p.store_id, p.created_at, sum(v.available_stock) = 0 AS sold_out
  FROM products p
  JOIN stores s ON s.id=p.store_id AND s.status='active'
  JOIN categories c ON c.id=p.category_id AND c.active=1
  JOIN product_variants v ON v.product_id=p.id AND v.active=1
  WHERE p.village_id=?1 AND p.status='published'
    AND (?2 IS NULL OR c.slug=?2) AND (?3 IS NULL OR s.slug=?3)
    AND (?4 IS NULL OR p.name LIKE ?4 ESCAPE '\' OR s.name LIKE ?4 ESCAPE '\' OR c.name LIKE ?4 ESCAPE '\')
  GROUP BY p.id
), ranked AS (
  SELECT id, created_at, sold_out,
    row_number() OVER (PARTITION BY sold_out, store_id ORDER BY created_at DESC, id DESC) AS turn
  FROM candidates
), batch AS (
  SELECT id, sold_out, turn FROM ranked
  WHERE ?6='' OR (-sold_out, -turn, created_at, id) <
    (SELECT -sold_out, -turn, ?5, ?6 FROM ranked WHERE id=?6)
  ORDER BY sold_out, turn, created_at DESC, id DESC LIMIT ?7
)
