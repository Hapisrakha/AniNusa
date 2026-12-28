INSERT OR IGNORE INTO anime VALUES('demo','Judul Contoh','Data uji','anime','milik sendiri');
INSERT OR IGNORE INTO episodes VALUES('demo-1','demo',1,1);
INSERT OR IGNORE INTO mirrors VALUES('demo-1','https://example.com/demo/index.m3u8',0);
-- Server 1 sengaja gagal (menguji ganti server otomatis). Server 2: video uji publik hls.js (Big Buck Bunny).
INSERT OR IGNORE INTO mirrors VALUES('demo-1','https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8',1);
INSERT OR IGNORE INTO anime VALUES('demo-m','Manga Contoh','Data uji','manga','milik sendiri');
INSERT OR IGNORE INTO episodes VALUES('demo-m-1','demo-m',1,1);
INSERT OR IGNORE INTO pages VALUES('demo-m-1',1,'data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" width="720" height="1080"><rect width="100%" height="100%" fill="silver"/><text x="360" y="540" font-size="64" text-anchor="middle">Halaman 1</text></svg>');
INSERT OR IGNORE INTO pages VALUES('demo-m-1',2,'data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" width="720" height="1080"><rect width="100%" height="100%" fill="silver"/><text x="360" y="540" font-size="64" text-anchor="middle">Halaman 2</text></svg>');
INSERT OR IGNORE INTO pages VALUES('demo-m-1',3,'data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" width="720" height="1080"><rect width="100%" height="100%" fill="silver"/><text x="360" y="540" font-size="64" text-anchor="middle">Halaman 3</text></svg>');
-- Episode dan bab kedua, untuk menguji tombol Sebelumnya/Berikutnya.
INSERT OR IGNORE INTO episodes VALUES('demo-2','demo',2,1);
INSERT OR IGNORE INTO mirrors VALUES('demo-2','https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8',0);
INSERT OR IGNORE INTO episodes VALUES('demo-m-2','demo-m',2,1);
INSERT OR IGNORE INTO pages VALUES('demo-m-2',1,'data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" width="720" height="1080"><rect width="100%" height="100%" fill="gray"/><text x="360" y="540" font-size="64" text-anchor="middle">Bab 2 - 1</text></svg>');
INSERT OR IGNORE INTO pages VALUES('demo-m-2',2,'data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" width="720" height="1080"><rect width="100%" height="100%" fill="gray"/><text x="360" y="540" font-size="64" text-anchor="middle">Bab 2 - 2</text></svg>');
INSERT OR IGNORE INTO genres VALUES('demo','Aksi'),('demo','Petualangan'),('demo-m','Petualangan');
