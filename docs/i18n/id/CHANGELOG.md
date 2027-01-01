# Catatan rilis

[PP](README.md) · [English](../../../CHANGELOG.md)

## 0.1.4

### ✨ Fitur baru

- **Cari arti kata tanpa internet.** PP menyertakan delapan kamus. Tambah atau hapus kamus lain di **Pengaturan → Kamus**. PP menerjemahkan makna yang ditemukan ke bahasa pilihan Anda langsung di Mac.
- **Lihat hasil dikte sambil berbicara.** Panel mengambang menampilkan transkrip dan, dalam mode terjemahan, pratinjau terjemahannya. Atur pintasan opsional **Sisipkan teks dan akhiri dikte** di Pengaturan.
- **Perbarui model terjemahan secara terpisah.** Jika pembaruan model tersedia, buka **Mengenai PP → Model** untuk mengunduhnya. PP memverifikasi tanda tangan informasi pembaruan dan berkas unduhan, lalu memakai model tersebut untuk terjemahan berikutnya.

### 🛠 Penyempurnaan

- Jendela Mengenai PP menampilkan ukuran unduhan di samping versi aplikasi yang tersedia.
- Menghapus PP melalui Pengaturan juga menghapus model dan kamus yang telah diunduh.

### 🩹 Perbaikan bug

- Saat dikte terjemahan diakhiri, PP menggunakan transkrip akhir meski pratinjaunya masih diperbarui.

## 0.1.3

### ✨ Fitur baru

- Sebelum mengunduh pembaruan, PP memeriksa apakah aplikasi yang terpasang dapat ditemukan dan folder instalasinya dapat ditulisi.

### 🛠 Penyempurnaan

- Jika pembaruan gagal, PP menjelaskan apakah masalah terjadi saat mencari aplikasi, menyiapkan pemasangan, memverifikasi pembaruan, atau mengganti aplikasi. Pesan itu juga memberi tahu apa yang bisa Anda coba selanjutnya.
- PP kini didistribusikan dengan sertifikat bertanda tangan sendiri yang tetap. Saat memperbarui salinan dengan tanda tangan ini, PP memeriksa bahwa pembaruan memakai sertifikat yang sama.

### 🩹 Perbaikan bug

- Saat macOS menjalankan PP dari lokasi sementara, PP memeriksa model terjemahan pada aplikasi yang terpasang. Jika modelnya sama dengan model pada versi baru, PP dapat menggunakan paket pembaruan yang lebih kecil.

Saat memperbarui versi dengan tanda tangan ad hoc, macOS mungkin meminta Anda memberi izin kembali.

## 0.1.2

### ✨ Fitur baru

- Di **Pengaturan → Umum**, Anda dapat mengatur pintasan global terpisah untuk menerjemahkan teks terpilih dan teks di papan klip. Keduanya opsional.
- PP dapat mengunduh pembaruan yang lebih kecil jika model terjemahan di Mac Anda sama dengan model rilis baru. Versi hingga 0.1.1 tetap mengunduh ZIP lengkap.

### 🛠 Penyempurnaan

- Pengaturan dibagi menjadi Umum, Terjemahan, Dikte, Izin, dan Pembaruan. Di halaman Terjemahan, Anda dapat menetapkan bahasa tujuan atau menggunakan aturan bahasa.
- Dokumentasi dan catatan rilis tersedia dalam semua 13 bahasa antarmuka.
- Rilis dapat ditandatangani dengan identitas Developer ID yang sama agar macOS lebih mudah mengenali pembaruan berikutnya. Saat beralih dari versi dengan tanda tangan ad hoc, Anda mungkin perlu memberi izin kembali.
- Tindakan yang sering dipakai tersedia langsung di menu kucing. Buka Pengaturan untuk mengubah preferensi.

### 🩹 Perbaikan bug

- Pembaruan dari dalam aplikasi mengganti PP di lokasi pemasangannya dan menghapus aplikasi lama setelah peralihan ke versi baru berhasil.
- F5 kini mengenali editor multibaris yang memungkinkan penggantian teks melalui isi kolom dan bagian yang dipilih. Jika teks tidak bisa langsung disisipkan, pilih **Salin teks yang belum disisipkan** di menu kucing.
- Saat macOS tidak melaporkan fokus, F5 mencari kolom teks melalui aplikasi aktif. Hasil dikte kini dapat disisipkan di area teks biasa WebKit.

## 0.1.1

### ✨ Fitur baru

- **Terjemahkan teks terpilih.** Pilih teks, lalu gunakan menu kucing, pintasan pilihan Anda, atau **Layanan → Terjemahkan dengan PP** di aplikasi yang mendukungnya. Isi papan klip tetap tersimpan.
- **Buka beberapa terjemahan sekaligus.** Sematkan kartu berdampingan, seret ke posisi yang diinginkan, dan tutup semuanya dari menu kucing.
- **Pilih pasangan bahasa.** Mode otomatis menerjemahkan bahasa Tionghoa ke bahasa Inggris dan bahasa lain ke bahasa Tionghoa. Ubah aturan bawaan dan tambahkan pengecualian di Pengaturan.
- **Pilih tampilan.** Di Pengaturan, Anda dapat mengikuti tampilan Mac atau menerapkan mode terang atau gelap ke semua jendela PP.
- **13 bahasa antarmuka.** Portugis, Jerman, Rusia, Arab, Persia, Indonesia, Jepang, dan Korea telah ditambahkan. Antarmuka Arab dan Persia ditampilkan dari kanan ke kiri.
- **Kelola pembaruan.** Tentang PP menampilkan versi terpasang, catatan rilis, dan kemajuan pembaruan. Ubah jadwal pemeriksaan harian atau matikan pemeriksaan di Pengaturan. Unduhan otomatis tetap memerlukan konfirmasi sebelum dipasang.

### 🛠 Penyempurnaan

- Kucing di bar menu menampilkan kumis saat mode dikte aktif dan tersenyum selama perekaman.
- Perintah penerjemahan mudah dijangkau di menu. Pengaturan mencakup aturan bahasa, pintasan untuk teks terpilih, opsi masuk, dan pembaruan.
- Teks asli yang panjang tetap tampil di atas terjemahan. Buka pratinjau dua baris untuk membaca teks lengkapnya.

### 🩹 Perbaikan bug

- Ketika PP dibuka berulang kali, aplikasi tetap menggunakan satu instans utama.
- Ukuran tampilan definisi kamus tetap sama saat menunggu hasil terjemahan lokal.
- Cari Arti menyambung kembali jika aplikasi yang baru dibuka awalnya menolak notifikasi, dan menunggu kamus yang lambat dimuat. Teks terpilih yang panjang juga tidak lagi diterjemahkan sebagai satu kata.
- Hasil yang disematkan tetap terbuka saat Anda mencari arti lain atau mulai mendikte.

## 0.1.0

**Rilis publik pertama** · Chip Apple · macOS 27 atau lebih baru · Tanpa akun

[**Unduh PP untuk Mac ↓**](https://github.com/Sigma711/pp/releases/download/v0.1.0/PP-0.1.0-macOS-arm64.dmg) · [Panduan pemasangan](https://github.com/Sigma711/pp#install-in-three-steps)

Buka DMG, seret **PP** ke **Aplikasi**, lalu buka PP dari folder itu. Ikon kucing akan muncul di bar menu. Model terjemahan sudah disertakan. Versi ini memakai tanda tangan ad hoc dan belum dinotarisasi oleh Apple.

### ✨ Fitur baru

- **Terjemahkan saat diperlukan.** Gunakan Cari Arti atau terjemahkan teks yang telah disalin. Ada 102 pilihan bahasa dan aksara.
- **Sematkan hasil.** Terjemahan tetap terlihat saat Anda beralih aplikasi. Arahkan penunjuk ke teks panjang untuk menampilkan bilah gulir yang bisa diseret.
- **Dikte dengan F5.** Tekan sekali untuk memulai dan tekan lagi untuk menyisipkan teks. Anda dapat menerjemahkannya sebelum disisipkan.
- **Pilih bahasa antarmuka.** Tersedia bahasa Inggris, Tionghoa Sederhana, Tionghoa Tradisional, Spanyol, dan Prancis.
- **Perbarui dari menu kucing.** Periksa versi baru, baca catatan rilisnya, lalu pilih kapan akan mengunduh dan memulai ulang PP.

### 🛠 Penyempurnaan

- **Definisi lebih mudah dibaca.** Setiap arti bernomor dimulai di baris terpisah, dengan pelafalan di dekat terjemahan terkait.
- **Terjemahan teks panjang.** Setiap bagian dapat menggunakan penggalan singkat dari terjemahan sebelumnya. Matikan opsi ini untuk menerjemahkan setiap bagian secara terpisah.
- **Penyiapan lebih mudah.** Buka pengaturan Aksesibilitas dari menu. Jika izin diberikan dalam dua menit, PP akan menyambung kembali.
- **Memori lebih hemat saat tidak digunakan.** Proses penerjemahan berhenti setelah setiap bagian selesai.

### 🩹 Perbaikan bug

Masalah berikut diperbaiki selama pengembangan sebelum rilis publik pertama.

- Menutup hasil membatalkan pekerjaan yang tertunda agar terjemahan lama tidak membuka kartu kembali.
- Perubahan pilihan teks menghentikan penyisipan. Ambil kembali teks yang belum disisipkan dari menu.
- Kunci pemetaan papan ketik dilepas meski proses lain untuk sementara memegang deskriptor berkas duplikat.
- Membangun ulang di atas versi lama kini tidak meninggalkan berkas usang yang membuat tanda tangan tidak valid.
