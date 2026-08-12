-- Seed Home Hero Banner
INSERT INTO settings (key, value, description, is_public) VALUES
('home_hero', '{
  "badge": "Zamonaviy Psixologik Ta''lim Hubi",
  "title": "Ruhiy Tarbiya va Shaxsiy Rivojlanish",
  "description": "Ilmiy va amaliy psixologiya, pedagogik metodlar hamda shaxsiy o''sish bo''yicha interaktiv darsliklar, video qo''llanmalar va testlar to''plami.",
  "stats": [
    {"label": "Materiallar", "value": "120+ dars", "icon": "BookOpen"},
    {"label": "Foydalanuvchilar", "value": "5,000+", "icon": "Users"},
    {"label": "Daraja", "value": "Professional", "icon": "Award"}
  ],
  "today_lesson_tag": "Kun Darsligi",
  "today_lesson_status": "Faol",
  "today_lesson_title": "Emotsional Intellektni Rivojlantirish",
  "today_lesson_quote": "O''z hissiyotlaringizni tushunish — ruhiy sog''lomlikning birinchi qadamidir."
}'::jsonb, 'Bosh sahifa Hero banner sozlamalari', TRUE)
ON CONFLICT (key) DO NOTHING;

-- Seed Home Video Lessons
INSERT INTO settings (key, value, description, is_public) VALUES
('home_videos', '[
  {
    "id": "v1",
    "title": "Stressni 5 Daqiqada Yengish Texnikasi (Nafas mashqlari)",
    "category": "Amaliy Psixologiya",
    "duration": "08:45",
    "views": 5420,
    "author": "Psixolog M. Axmedova",
    "bgGradient": "from-purple-900 via-indigo-900 to-slate-900"
  },
  {
    "id": "v2",
    "title": "Bolalarda Emotsional Barqarorlikni Shakllantirish",
    "category": "Pedagogika",
    "duration": "14:20",
    "views": 3890,
    "author": "Prof. S. Karimov",
    "bgGradient": "from-teal-900 via-slate-900 to-emerald-950"
  },
  {
    "id": "v3",
    "title": "Nizoli Muloqotda O''zini Tutish Qoidalari",
    "category": "Muloqot San''ati",
    "duration": "11:15",
    "views": 6100,
    "author": "Trener D. Rustamov",
    "bgGradient": "from-blue-900 via-slate-900 to-indigo-950"
  }
]'::jsonb, 'Bosh sahifa video darslari ro''yxati', TRUE)
ON CONFLICT (key) DO NOTHING;

-- Seed Home Quizzes
INSERT INTO settings (key, value, description, is_public) VALUES
('home_quizzes', '[
  {
    "id": "q1",
    "title": "Emotsional Intellekt va O''z-o''zini Anglash Testi",
    "category": "Psixodiagnostika",
    "questions_count": 15,
    "time_minutes": 10,
    "difficulty": "Boshlang''ich"
  },
  {
    "id": "q2",
    "title": "Pedagogik Konfliktlarga Tayyorgarlik Testi",
    "category": "Pedagogika",
    "questions_count": 20,
    "time_minutes": 15,
    "difficulty": "O''rta"
  },
  {
    "id": "q3",
    "title": "Stressga Chidamlilik va Depressiya Indeksi",
    "category": "Ruhiy Salomatlik",
    "questions_count": 25,
    "time_minutes": 20,
    "difficulty": "Murakkab"
  }
]'::jsonb, 'Bosh sahifa testlari ro''yxati', TRUE)
ON CONFLICT (key) DO NOTHING;

-- Seed Home Quotes
INSERT INTO settings (key, value, description, is_public) VALUES
('home_quotes', '[
  {
    "text": "O''zining his-tuyg''ularini anglay olgan inson boshqalarni tushunish va boshqarish qudratiga ega bo''ladi.",
    "author": "Daniele Goleman",
    "role": "Emotsional Intellekt Muallifi"
  },
  {
    "text": "Tarbiyaning eng katta siri — o''z-o''zini tarbiya qilish va shaxsiy namuna bo''lishdadir.",
    "author": "Lev Vigotskiy",
    "role": "Psixolog hamda Pedagog"
  },
  {
    "text": "Siz o''zgartira oladigan yagona narsa — o''z fikrlaringiz va ularga bo''lgan munosabatingizdir.",
    "author": "Viktor Frankl",
    "role": "Logoterapiya Asoschisi"
  },
  {
    "text": "Inson intellekti faqat bilimlar bilan emas, balki muammolarni hal qilish qobiliyati bilan o''lchanadi.",
    "author": "Jan Piazhe",
    "role": "Rivojlanish Psixologi"
  }
]'::jsonb, 'Bosh sahifa psixologik iqtiboslari', TRUE)
ON CONFLICT (key) DO NOTHING;

-- Seed Home Latest Content Timeline
INSERT INTO settings (key, value, description, is_public) VALUES
('home_latest_timeline', '[
  {
    "id": "item-1",
    "title": "Stress va Xavotirni Boshqarish Metodologiyasi (PDF Qo''llanma)",
    "type": "pdf",
    "category": "Metodika",
    "date": "2026-07-31",
    "link": "/topics"
  },
  {
    "id": "item-2",
    "title": "Pedagogik Mahorat: O''quvchilarda Diqqatni Jamlash Texnikasi",
    "type": "lesson",
    "category": "Pedagogika",
    "date": "2026-07-30",
    "link": "/topics"
  },
  {
    "id": "item-3",
    "title": "Emotsional Intellektni Rivojlantirish Amaliyotlari",
    "type": "video",
    "category": "Psixologiya",
    "date": "2026-07-29",
    "link": "/topics"
  },
  {
    "id": "item-4",
    "title": "Oila Muhitida Sog''lom Muloqot Tamoyillari",
    "type": "article",
    "category": "Oila",
    "date": "2026-07-27",
    "link": "/topics"
  }
]'::jsonb, 'Bosh sahifa eng so''nggi materiallari', TRUE)
ON CONFLICT (key) DO NOTHING;

-- Seed Home Roadmap Steps
INSERT INTO settings (key, value, description, is_public) VALUES
('home_roadmap', '[
  {
    "num": "01",
    "title": "Tanishuv va Boshlash",
    "description": "Platformaning umumiy tuzilishi, psixologiya va pedagogika asoslari bilan tanishish.",
    "status": "Boshlang''ich",
    "color": "border-blue-500 text-blue-500 bg-blue-500/10"
  },
  {
    "num": "02",
    "title": "Nazariy Tushunchalar",
    "description": "Fan kategoriyalari bo''yicha ma''ruza va elektron kitoblar materiallarini o''rganish.",
    "status": "Nazariya",
    "color": "border-indigo-500 text-indigo-500 bg-indigo-500/10"
  },
  {
    "num": "03",
    "title": "Amaliy Mavzular",
    "description": "Hayotiy misollar (Case studies), psixologik mashqlar va tavsiyalar bilan ishlash.",
    "status": "Amaliyot",
    "color": "border-emerald-500 text-emerald-500 bg-emerald-500/10"
  },
  {
    "num": "04",
    "title": "Video Darslar",
    "description": "Ekspertlar va psixologlarning video ko''rsatmalari orqali bilimlarni mustahkamlash.",
    "status": "Vizual",
    "color": "border-red-500 text-red-500 bg-red-500/10"
  },
  {
    "num": "05",
    "title": "Test Sinovlari",
    "description": "Interaktiv savollar va topshiriqlar orqali o''zlashtirish darajasini tekshirish.",
    "status": "Imtihon",
    "color": "border-amber-500 text-amber-500 bg-amber-500/10"
  },
  {
    "num": "06",
    "title": "Yakunlash va Xulosa",
    "description": "Natijalarni tahlil qilish hamda amaliyotda qo''llashga tayyorlik darajasiga erishish.",
    "status": "Yakuniy",
    "color": "border-purple-500 text-purple-500 bg-purple-500/10"
  }
]'::jsonb, 'Bosh sahifa roadmap bosqichlari', TRUE)
ON CONFLICT (key) DO NOTHING;

-- Seed Home Stats
INSERT INTO settings (key, value, description, is_public) VALUES
('home_stats', '[
  { "label": "O''quv Fanlari", "value": "12+", "icon": "Library", "color": "text-indigo-500 bg-indigo-500/10" },
  { "label": "Amaliy Mavzular", "value": "150+", "icon": "BookOpen", "color": "text-emerald-500 bg-emerald-500/10" },
  { "label": "Video Darslar", "value": "45+", "icon": "Video", "color": "text-red-500 bg-red-500/10" },
  { "label": "Interaktiv Testlar", "value": "30+", "icon": "HelpCircle", "color": "text-amber-500 bg-amber-500/10" },
  { "label": "Ilmiy Maqolalar", "value": "80+", "icon": "FileText", "color": "text-blue-500 bg-blue-500/10" },
  { "label": "PDF Metodika", "value": "25+", "icon": "Award", "color": "text-purple-500 bg-purple-500/10" }
]'::jsonb, 'Bosh sahifa statistikalar resurslari', TRUE)
ON CONFLICT (key) DO NOTHING;
