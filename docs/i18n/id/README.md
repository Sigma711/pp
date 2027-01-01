# PP · v0.1.3

[English](../../../README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · [Español](../es/README.md) · [Français](../fr/README.md) · [Português](../pt/README.md) · [Deutsch](../de/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [فارسی](../fa/README.md) · **Bahasa** · [日本語](../ja/README.md) · [한국어](../ko/README.md)

Terjemahkan teks atau diktekan tulisan di aplikasi yang sedang Anda pakai. PP ada di bar menu Mac. Terjemahan dan pengenalan ucapan berjalan di perangkat, tanpa akun atau kunci API. Anda memerlukan Mac dengan chip Apple dan macOS 27 atau lebih baru. Aplikasi beserta model terjemahannya berukuran sekitar 1,4 GB.

[Unduh PP](https://github.com/Sigma711/pp/releases/latest) · [Catatan rilis](CHANGELOG.md)

## Instalasi

1. Unduh berkas `.dmg` dari halaman rilis.
2. Buka berkas dan seret **PP** ke folder **Aplikasi**. Keluarkan citra disk di Finder.
3. Buka PP dari **Aplikasi**. Ikon kucing akan muncul di bar menu.

PP didistribusikan dengan sertifikat bertanda tangan sendiri yang tidak dipercaya Apple. Apple belum menotarisasi aplikasi ini. Jika macOS memblokir aplikasi, periksa asal unduhan dan baca [panduan Apple](https://support.apple.com/102445) sebelum memberi izin.

## Menerjemahkan

- Pilih teks, lalu pilih **Terjemahkan teks yang dipilih** dari menu kucing. Jika diminta, izinkan akses di **Pengaturan → Izin → Izinkan akses aksesibilitas…**. Di aplikasi yang mendukung layanan macOS, Anda juga bisa mengeklik kanan teks, lalu memilih **Layanan → Terjemahkan dengan PP**.
- Untuk teks yang sudah disalin, pilih **Terjemahkan isi papan klip**. Atur atau hapus kedua pintasan secara terpisah di **Pengaturan → Umum → Pintasan papan ketik**. Saat pertama dipasang, keduanya belum ditetapkan.
- Di **Pengaturan → Terjemahan → Bahasa tujuan**, pilih bahasa tetap atau **Gunakan aturan bahasa**. Aturan bawaan menerjemahkan bahasa Tionghoa ke bahasa Inggris dan bahasa lain ke bahasa Tionghoa. Anda bisa mengubah bahasa tujuan bawaan atau menambah aturan untuk bahasa sumber tertentu.
- Sematkan kartu agar tetap terbuka saat menerjemahkan teks lain. Klik **×** untuk menutupnya atau gunakan **Tutup semua terjemahan** untuk menutup semua kartu.

Tekan kuat sebuah kata untuk mencarinya di macOS. Jika hanya kamus yang muncul, terjemahkan teks yang dipilih. PP membagi teks panjang menjadi beberapa bagian. Nonaktifkan **Gunakan konteks sebelumnya untuk teks panjang** jika bagian-bagiannya tidak berkaitan.

## Dikte dan pemecahan masalah

- Di **Pengaturan → Izin**, izinkan aksesibilitas, mikrofon dan pengenalan ucapan. Di **Dikte**, sesuaikan **Bahasa dikte** dengan bahasa yang akan dipakai. Klik kolom teks lalu tekan **F5** untuk mulai. Tekan sekali lagi untuk memasukkan hasilnya. Aktifkan **Terjemahkan dikte** untuk menerjemahkannya dahulu.
- Jika tombol membuka fitur dikte macOS, gunakan **Petakan tombol mikrofon ke F5…** di **Dikte**. PP memulihkan fungsi tombol saat ditutup.
- Jika teks gagal dimasukkan, pilih **Salin teks yang belum disisipkan**. Jika PP tidak dapat menerjemahkan pilihan, periksa izin aksesibilitas di Pengaturan Sistem, lalu buka kembali menu kucing. Anda juga bisa memakai layanan macOS atau menerjemahkan isi papan klip.

## Pembaruan dan penghapusan

- Lihat versi, catatan rilis, dan status di **Mengenai PP**. Atur jadwal dan unduhan otomatis di **Pengaturan → Pembaruan**. PP memeriksa setiap hari secara bawaan dan meminta konfirmasi sebelum memasang pembaruan dan membuka ulang aplikasi. Pembaruan mengganti aplikasi di lokasi semula dan menghapus salinan lama setelah prosesnya berhasil. Pengguna versi 0.1.1 atau lebih lama perlu mengunduh pembaruan lengkap sekali. Selanjutnya unduhan bisa lebih kecil jika model yang ada cocok.
- Aktifkan **Buka saat masuk** di **Pengaturan → Umum** agar PP terbuka saat Anda masuk ke Mac.
- Pilih **Pengaturan → Umum → Hapus PP → Pindahkan ke Tong Sampah dan hapus pengaturan** untuk membuang salinan yang sedang dipakai, menghapus pengaturan, mematikan fitur buka saat masuk, dan memulihkan tombol.

## Privasi

PP tidak menyimpan riwayat terjemahan dan hanya membaca papan klip saat Anda meminta isinya diterjemahkan. Hasil dikte yang belum dimasukkan disimpan sementara di memori. PP menghubungi GitHub untuk pembaruan. Fitur pencarian definisi macOS mungkin menghubungi Apple.

---

[Catatan rilis](CHANGELOG.md) · [Pengembangan dan verifikasi PP](testing.md) · [Berkontribusi pada PP](CONTRIBUTING.md) · [Melaporkan masalah keamanan](SECURITY.md) · [Pemberitahuan pihak ketiga](THIRD_PARTY.md) · [MIT](../../../LICENSE)
