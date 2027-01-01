-- Katalog AniNusa. Hanya masukkan konten milik sendiri atau yang lisensinya mengizinkan.
-- Aman dijalankan berulang (INSERT OR IGNORE): untuk mengubah baris lama, ganti id-nya atau pakai UPDATE.
-- anime(id, judul, sinopsis, jenis: anime|manga|manhwa|manhua, keterangan lisensi)
INSERT OR IGNORE INTO anime VALUES('bbb','Big Buck Bunny','Film pendek animasi (c) Blender Foundation, CC BY 3.0.','anime','CC BY 3.0');
INSERT OR IGNORE INTO episodes VALUES('bbb-1','bbb',1,0);
-- Alamat video di bawah adalah server uji publik; ganti dengan milik sendiri sebelum dipakai ramai.
INSERT OR IGNORE INTO mirrors VALUES('bbb-1','https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8',0);
INSERT OR IGNORE INTO genres VALUES('bbb','Komedi');

-- Big Buck Bunny berlisensi CC BY: boleh diunduh.
UPDATE episodes SET downloadable=1 WHERE id='bbb-1';
