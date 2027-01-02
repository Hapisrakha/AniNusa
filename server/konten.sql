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

-- Komik bebas Pepper&Carrot oleh David Revoy, CC BY 4.0 (peppercarrot.com).
INSERT OR IGNORE INTO anime VALUES('pepper','Pepper&Carrot','Komik fantasi oleh David Revoy (Prancis), lisensi CC BY 4.0. Terjemahan: Bonaventura Aditya Perdana. Sumber: peppercarrot.com','manga','CC BY 4.0');
INSERT OR IGNORE INTO episodes VALUES('pepper-18','pepper',18,1);
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<8)
INSERT OR IGNORE INTO pages SELECT 'pepper-18', i, 'https://www.peppercarrot.com/0_sources/ep18_The-Encounter/low-res/id_Pepper-and-Carrot_by-David-Revoy_E18P0'||i||'.jpg' FROM n;
INSERT OR IGNORE INTO genres VALUES('pepper','Petualangan'),('pepper','Komedi');
