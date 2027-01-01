# Pengembangan dan verifikasi PP

[PP](README.md) · [English](../../testing.md)

## Kompilasi

Gunakan Mac dengan chip Apple dan macOS 27 atau lebih baru. Pasang SDK macOS 27 dengan Swift, Rust stabil untuk `aarch64-apple-darwin`, Clippy, rustfmt, serta Python 3.9 atau lebih baru. Kompilasi pertama mengunduh model penerjemahan sekitar 1,35 GB dan runtime arm64, lalu memeriksa SHA-256. Letakkan aplikasi di lokasi tetap sebelum memberikan izin.

```sh
git clone https://github.com/Sigma711/pp.git
cd pp
make build
open dist/PP.app
```

## Pengujian otomatis

`make test` memeriksa Rust, Swift, izin, pintasan, sumber daya bahasa, dan tata letak AppKit tanpa membuka jendela. `make smoke` juga mengompilasi aplikasi, memeriksa menu dalam semua bahasa, dan menerjemahkan tiga contoh pendek. `make verify` menambahkan pengujian dokumen lima bagian dengan dan tanpa konteks. Gunakan `make format` untuk merapikan kode.

## Pengemasan dan rilis

Setelah `make verify`, jalankan `./package.sh`, lalu jalankan `shasum -a 256 -c SHA256SUMS` dari `dist/release/`. Pengemasan memverifikasi tanda tangan dan menguji pembaruan lewat ZIP penuh serta ZIP delta yang memakai model yang sudah terpasang. Perbarui `CHANGELOG.md` dan tinjau catatan dengan `./scripts/release-notes.sh v0.1.3`, menggunakan tag rilis yang sebenarnya. Jalankan alur rilis secara manual di `main`. Masukkan tag dan hasil `git rev-parse HEAD` sebagai `verified_commit` setelah commit tersebut diperiksa di Mac dengan chip Apple. File yang sama diterbitkan ke GHCR dan GitHub Releases.

## Penandatanganan Developer ID

Atur variabel Actions `PP_APPLE_TEAM_ID` dan secret `PP_DEVELOPER_ID_P12_BASE64` serta `PP_DEVELOPER_ID_P12_PASSWORD`. Alur mengimpor identitas Developer ID Application ke keychain sementara di runner yang dihosting GitHub. Pertahankan ID tim saat memperbarui sertifikat. Rilis berhenti jika kredensial belum lengkap. Build lokal menggunakan tanda tangan ad hoc secara default. Untuk memakai identitas yang sudah terpasang, atur `PP_CODESIGN_IDENTITY` dan `PP_APPLE_TEAM_ID`. Pada peningkatan pertama dari build ad hoc, macOS dapat meminta izin kembali.

Jika ketiga nilai kosong, rilis menggunakan tanda tangan ad hoc. Konfigurasi sebagian menghentikan rilis.

## Verifikasi manual

Gunakan akun uji macOS untuk memeriksa izin, F5, peluncuran saat masuk, dan pembaruan. Ganti teks terpilih dalam editor multibaris dengan dikte, lalu periksa teks di sekitarnya dan papan klip. Jika posisi kursor berubah atau editor tidak bisa menerima teks langsung, salin hasil dari menu PP. Mikrofon harus tetap mati di kolom kata sandi. Periksa juga fitur Pencarian sistem di TextEdit dan Safari, tema terang dan gelap, dan pemakaian ZIP penuh bila model lokal tidak cocok.
