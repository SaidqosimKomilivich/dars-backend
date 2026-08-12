-- Seed social links settings
INSERT INTO settings (key, value, description, is_public) VALUES
('social_links', '{
  "telegram": "https://t.me",
  "youtube": "https://youtube.com"
}'::jsonb, 'Ijtimoiy tarmoqlar havolalari', TRUE)
ON CONFLICT (key) DO NOTHING;
