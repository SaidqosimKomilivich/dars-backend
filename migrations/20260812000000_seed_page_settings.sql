-- Seed About Page and Contact Page settings
INSERT INTO settings (key, value, description, is_public) VALUES
('about_page', '{
  "title": "\"Psixologik Tarbiya\" Elektron Ta''lim Platformasi",
  "description": "Ushbu platforma bo''lajak mutaxassislar va keng jamoatchilik uchun psixologik madaniyat, shaxs kamoloti va emotsional intellektni rivojlantirishga qaratilgan zamonaviy elektron darslikdir.",
  "features": [
    {
      "title": "Ilmiy va Metodik Asos",
      "description": "Barcha materiallar davlat ta''lim standartlari va zamonaviy psixologiya fanining ilg''or tadqiqotlari asosida tayyorlangan.",
      "icon": "GraduationCap"
    },
    {
      "title": "Public Bepul Kirish",
      "description": "Talabalar va qiziquvchilar uchun ro''yxatdan o''tmasdan barcha ma''ruzalar, rasmlar, video va PDF fayllardan erkin foydalanish imkoniyati.",
      "icon": "Users"
    },
    {
      "title": "Yuqori Xavfsizlik",
      "description": "Rust va PostgreSQL backend infratuzilmasi materiallarning tezkor va xavfsiz yuklanishini ta''minlaydi.",
      "icon": "Shield"
    }
  ],
  "objectives": [
    "Talabalarda psixologik va emotsional barqarorlikni shakllantirish.",
    "Nizo va krizis holatlarini ijobiy hal etish ko''nikmalarini rivojlantirish.",
    "Shaxslararo muloqot va ijtimoiylashuv qobiliyatini oshirish.",
    "O''z-o''zini anglash, baholash va shaxsiy o''sish motivatsiyasini mustahkamlash."
  ]
}'::jsonb, 'Biz haqimizda sahifasi kontenti', TRUE),
('contact_page', '{
  "address": "Toshkent shahri, Universitet ko''chasi 4-uy, Psixologiya kafedrasi",
  "email": "psixologiya.darslik@edu.uz",
  "phone": "+998 (71) 200-00-00",
  "work_hours": "Dushanba — Shanba, 09:00 dan 18:00 gacha"
}'::jsonb, 'Aloqa ma''lumotlari', TRUE)
ON CONFLICT (key) DO NOTHING;
